use laravel::http::{Next, middleware};
use laravel::prelude::*;
use serde_json::json;

#[middleware]
pub async fn load_lookup(mut request: Request, next: Next) -> Response {
    if request.load_input().await.is_err() {
        return Json(json!({"error":"invalid_lookup"})).with_status(400);
    }
    next.run(request).await
}
