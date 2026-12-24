use crate::models::Control;
use laravel::prelude::*;
use laravel::{db, str::Uuid, validation::ValidatesRequest};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

pub async fn index() -> laravel::Result<Json<Vec<Value>>> {
    let controls = Control::query().order_by(Control::name.asc()).get().await?;
    Ok(Json(controls.into_iter().map(identity).collect()))
}

#[laravel::input]
#[validate(anyone)]
#[serde(deny_unknown_fields)]
struct Lookup {
    #[validate(required, max_length(100))]
    name: String,
}

pub async fn show(request: Request) -> laravel::Result<Response> {
    let Some(input) = lookup::<Lookup>(request, |_| true).await else {
        return Ok(invalid());
    };
    let key = Control::matching_key(&input.name);
    Ok(match Control::first_where(Control::name_key.eq(key)).await? {
        Some(control) => Json(identity(control)).into_response(),
        None => Json(json!({"error":"control_not_found"})).with_status(404),
    })
}

pub mod definitions {
    use super::*;
    use laravel::db::col;

    #[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize, Enum)]
    #[serde(rename_all = "snake_case")]
    enum Kind {
        Model,
        Condition,
        EvaluationVariant,
    }

    #[laravel::input]
    #[validate(anyone)]
    #[serde(deny_unknown_fields)]
    struct DefinitionLookup {
        #[validate(uuid)]
        control_id: String,
        kind: Kind,
        #[validate(required, max_length(100))]
        name: String,
    }

    pub async fn show(request: Request) -> laravel::Result<Response> {
        let Some(input) = lookup::<DefinitionLookup>(request, |body| body.control_id.len() == 36).await else {
            return Ok(invalid());
        };
        let Ok(control_id) = input.control_id.parse::<Uuid>() else {
            return Ok(invalid());
        };
        let key = Control::matching_key(&input.name);
        let table = match input.kind {
            Kind::Model => "strategy_models as d",
            Kind::Condition => "conditions as d",
            Kind::EvaluationVariant => "evaluation_variants as d",
        };
        let definition: Option<Definition> = db::table(table)
            .join("controls as c", col("c.id").eq(col("d.control_id")))
            .select(["d.id", "d.name", "d.archived", "c.archived as control_archived"])
            .filter(col("c.id").eq(control_id) & col("d.name_key").eq(key))
            .first()
            .await?;
        Ok(match definition {
            Some(definition) => Json(definition).into_response(),
            None => Json(json!({"error":"definition_not_found"})).with_status(404),
        })
    }

    #[derive(db::FromRow, serde::Serialize)]
    struct Definition {
        id: Uuid,
        name: String,
        archived: bool,
        control_archived: bool,
    }
}

pub mod experiments {
    use super::*;

    pub async fn show(request: Request) -> laravel::Result<Response> {
        let Some(input) = lookup::<Lookup>(request, |_| true).await else {
            return Ok(invalid());
        };
        let key = Control::matching_key(&input.name);
        // One SQLite snapshot without reserving the writer or multiplying sibling rows.
        let rows = db::query!(
            "WITH parent AS (SELECT id, name, archived FROM controls WHERE name_key = {key})
             SELECT 'control' AS kind, id, name, archived FROM parent
             UNION ALL
             SELECT 'models', id, name, archived FROM strategy_models WHERE control_id IN (SELECT id FROM parent)
             UNION ALL
             SELECT 'conditions', id, name, archived FROM conditions WHERE control_id IN (SELECT id FROM parent)
             UNION ALL
             SELECT 'variants', id, name, archived FROM evaluation_variants WHERE control_id IN (SELECT id FROM parent)
             ORDER BY name"
        )
        .select_as::<Member>()
        .await?;
        let mut control = None;
        let mut models = Vec::new();
        let mut conditions = Vec::new();
        let mut variants = Vec::new();
        for row in rows {
            let value = entry(row.id, row.name, row.archived);
            match row.kind {
                Group::Control => control = Some(value),
                Group::Models => models.push(value),
                Group::Conditions => conditions.push(value),
                Group::Variants => variants.push(value),
            }
        }
        let Some(control) = control else {
            return Ok(Json(json!({"error":"control_not_found"})).with_status(404));
        };
        Ok(Json(json!({
            "control": control, "models": models, "conditions": conditions, "variants": variants,
        }))
        .into_response())
    }

    #[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize, Enum)]
    #[serde(rename_all = "snake_case")]
    enum Group {
        Control,
        Models,
        Conditions,
        Variants,
    }

    #[derive(db::FromRow)]
    struct Member {
        kind: Group,
        id: Uuid,
        name: String,
        archived: bool,
    }
}

fn identity(control: Control) -> Value {
    entry(control.id, control.name, control.archived)
}

fn entry(id: Uuid, name: String, archived: bool) -> Value {
    json!({"id":id,"name":name,"archived":archived})
}

fn invalid() -> Response {
    Json(json!({"error":"invalid_lookup"})).with_status(400)
}

async fn lookup<T: DeserializeOwned + ValidatesRequest + Send>(
    mut request: Request,
    valid_shape: impl FnOnce(&T) -> bool,
) -> Option<T> {
    let content_type = request
        .header("content-type")
        .unwrap_or_default()
        .split(';')
        .next()
        .unwrap_or_default();
    if !content_type.trim().eq_ignore_ascii_case("application/json") {
        return None;
    }
    // Laravel's input map loses duplicate keys. Check the original object before binding.
    let bytes = request.content()?;
    if bytes.iter().find(|byte| !byte.is_ascii_whitespace()) != Some(&b'{')
        || !valid_shape(&serde_json::from_slice::<T>(bytes).ok()?)
    {
        return None;
    }
    request.transform_input(|input| {
        if let Some(Value::String(name)) = input.get_mut("name") {
            *name = Control::display_name(name);
        }
    });
    request.validate::<T>().await.ok()
}
