use crate::models::Control;
use laravel::prelude::*;
use serde_json::{Value, json};

pub async fn index() -> laravel::Result<Json<Vec<Value>>> {
    let controls = Control::query().order_by(Control::name.asc()).get().await?;
    Ok(Json(controls.into_iter().map(identity).collect()))
}

#[laravel::input]
#[validate(anyone)]
struct Lookup {
    #[validate(required, max_length(100))]
    name: String,
}

pub async fn show(mut request: Request) -> laravel::Result<Response> {
    let invalid = || Json(json!({"error":"invalid_lookup"})).with_status(400);
    let content_type = request
        .header("content-type")
        .unwrap_or_default()
        .split(';')
        .next()
        .unwrap_or_default();
    if !content_type.trim().eq_ignore_ascii_case("application/json") {
        return Ok(invalid());
    }
    if !request.content().is_some_and(|bytes| is_lookup_object(bytes)) {
        return Ok(invalid());
    }
    request.transform_input(|input| {
        if let Some(Value::String(name)) = input.get_mut("name") {
            *name = Control::display_name(name);
        }
    });
    let Ok(lookup) = request.validate::<Lookup>().await else {
        return Ok(invalid());
    };
    let key = Control::matching_key(&lookup.name);
    Ok(match Control::first_where(Control::name_key.eq(key)).await? {
        Some(control) => Json(identity(control)).into_response(),
        None => Json(json!({"error":"control_not_found"})).with_status(404),
    })
}

fn identity(control: Control) -> Value {
    json!({"id":control.id, "name":control.name, "archived":control.archived})
}

// Laravel's input map loses duplicate keys. Check the original shape before binding fields.
fn is_lookup_object(bytes: &[u8]) -> bool {
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Shape {
        #[serde(rename = "name")]
        _name: serde::de::IgnoredAny,
    }

    bytes.iter().find(|byte| !byte.is_ascii_whitespace()) == Some(&b'{')
        && serde_json::from_slice::<Shape>(bytes).is_ok()
}
