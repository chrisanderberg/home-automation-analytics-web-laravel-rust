use crate::models::{Condition, Control, EvaluationVariant, StrategyModel};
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
        db::transaction(async |_| {
            let missing = || Json(json!({"error":"definition_not_found"})).with_status(404);
            let Some(control) = Control::find(control_id).await? else {
                return Ok(missing());
            };
            let result = match input.kind {
                Kind::Model => control
                    .models()
                    .filter(StrategyModel::name_key.eq(&key))
                    .first()
                    .await?
                    .map(|v| entry(v.id, v.name, v.archived)),
                Kind::Condition => control
                    .conditions()
                    .filter(Condition::name_key.eq(&key))
                    .first()
                    .await?
                    .map(|v| entry(v.id, v.name, v.archived)),
                Kind::EvaluationVariant => control
                    .variants()
                    .filter(EvaluationVariant::name_key.eq(&key))
                    .first()
                    .await?
                    .map(|v| entry(v.id, v.name, v.archived)),
            };
            let Some(mut definition) = result else {
                return Ok(missing());
            };
            definition["control_archived"] = json!(control.archived);
            Ok(Json(definition).into_response())
        })
        .await
    }
}

pub mod experiments {
    use super::*;

    pub async fn show(request: Request) -> laravel::Result<Response> {
        let Some(input) = lookup::<Lookup>(request, |_| true).await else {
            return Ok(invalid());
        };
        let key = Control::matching_key(&input.name);
        db::transaction(async |_| {
            let Some(control) = Control::first_where(Control::name_key.eq(&key)).await? else {
                return Ok(Json(json!({"error":"control_not_found"})).with_status(404));
            };
            let models = control.models().order_by(StrategyModel::name.asc()).get().await?;
            let conditions = control.conditions().order_by(Condition::name.asc()).get().await?;
            let variants = control.variants().order_by(EvaluationVariant::name.asc()).get().await?;
            Ok(Json(json!({
                "control":identity(control),
                "models":models.into_iter().map(|v| entry(v.id,v.name,v.archived)).collect::<Vec<_>>(),
                "conditions":conditions.into_iter().map(|v| entry(v.id,v.name,v.archived)).collect::<Vec<_>>(),
                "variants":variants.into_iter().map(|v| entry(v.id,v.name,v.archived)).collect::<Vec<_>>(),
            }))
            .into_response())
        })
        .await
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
