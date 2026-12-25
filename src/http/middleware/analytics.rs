use laravel::http::{Next, middleware};
use laravel::prelude::*;
use serde_json::json;
use subtle::ConstantTimeEq;

use crate::config::Analytics;

#[middleware]
pub async fn authenticate_analytics(request: Request, next: Next) -> Response {
    let config = laravel::config();
    let token = config.section::<Analytics>().token.as_deref();
    let Some(expected) = token.filter(|value| value.chars().count() >= 32) else {
        return Json(json!({"error":"discovery_unavailable"})).with_status(503);
    };
    if request.headers().get_all("authorization").iter().count() != 1
        || !request
            .bearer_token()
            .is_some_and(|value| !value.contains([',', ' ']) && bool::from(value.as_bytes().ct_eq(expected.as_bytes())))
    {
        return Json(json!({"error":"unauthorized"}))
            .with_status(401)
            .with_header("www-authenticate", "Bearer");
    }
    next.run(request).await.with_header("cache-control", "no-store")
}

#[middleware]
pub async fn load_lookup(mut request: Request, next: Next) -> Response {
    if request.load_input().await.is_err() {
        return Json(json!({"error":"invalid_lookup"})).with_status(400);
    }
    next.run(request).await
}
