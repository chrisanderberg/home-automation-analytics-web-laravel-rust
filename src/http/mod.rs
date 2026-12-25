pub mod handlers;
pub mod middleware;

use laravel::prelude::*;
use serde_json::json;

fn duplicate_contribution() -> Response {
    Json(json!({"error":"duplicate_contribution"})).with_status(409)
}

fn contribution_error(error: laravel::Error) -> Response {
    use laravel::db::{DatabaseError, ErrorKind};

    if let Some(DatabaseError::Database(server)) = error.downcast_ref::<DatabaseError>()
        && matches!(server.kind, ErrorKind::Busy | ErrorKind::Locked)
    {
        return Json(json!({"error":"temporarily_unavailable"}))
            .with_status(503)
            .with_header("retry-after", "5");
    }
    internal_error()
}

fn internal_error() -> Response {
    Json(json!({"error":"internal_error"})).with_status(500)
}

fn invalid_payload() -> Response {
    Json(json!({"error":"invalid_payload"})).with_status(422)
}
