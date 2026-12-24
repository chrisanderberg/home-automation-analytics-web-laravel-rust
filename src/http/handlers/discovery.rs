use crate::models::Control;
use laravel::prelude::*;
use serde_json::{Value, json};

fn identity(control: Control) -> Value {
    json!({"id":control.id, "name":control.name, "archived":control.archived})
}

pub async fn index() -> laravel::Result<Json<Vec<Value>>> {
    let controls = Control::query().order_by(Control::name.asc()).get().await?;
    Ok(Json(controls.into_iter().map(identity).collect()))
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Lookup {
    name: String,
}

pub async fn show(request: Request) -> laravel::Result<Response> {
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
    // Decode the original object so duplicate fields cannot silently select a different control.
    let Some(lookup) = request.content().and_then(|bytes| {
        if bytes.iter().find(|byte| !byte.is_ascii_whitespace()) != Some(&b'{') {
            return None;
        }
        serde_json::from_slice::<Lookup>(bytes).ok()
    }) else {
        return Ok(invalid());
    };
    let name = Control::display_name(&lookup.name);
    if name.is_empty() || name.chars().count() > 100 {
        return Ok(invalid());
    }
    let key = Control::matching_key(&name);
    Ok(match Control::first_where(Control::name_key.eq(key)).await? {
        Some(control) => Json(identity(control)).into_response(),
        None => Json(json!({"error":"control_not_found"})).with_status(404),
    })
}
