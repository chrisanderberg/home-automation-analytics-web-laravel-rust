pub mod handlers;
pub mod middleware;

use laravel::prelude::*;
use serde_json::json;

fn duplicate_contribution() -> Response {
    Json(json!({"error":"duplicate_contribution"})).with_status(409)
}

fn internal_error() -> Response {
    Json(json!({"error":"internal_error"})).with_status(500)
}

fn invalid_payload() -> Response {
    Json(json!({"error":"invalid_payload"})).with_status(422)
}
