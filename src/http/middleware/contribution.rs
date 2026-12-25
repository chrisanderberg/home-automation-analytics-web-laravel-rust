use crate::actions::evidence;
use laravel::http::{Next, middleware};
use laravel::{prelude::*, str::Uuid};
use serde_json::json;

#[derive(Clone, Copy)]
pub struct ContributionKey(pub Uuid);

#[middleware]
pub async fn check_contribution(mut request: Request, next: Next) -> Response {
    let mut headers = request.headers().get_all("idempotency-key").iter();
    let Some(header) = headers.next() else {
        return Json(json!({"error":"missing_idempotency_key"})).with_status(400);
    };
    let Some(key) = header
        .to_str()
        .ok()
        .filter(|s| s.len() == 36)
        .and_then(|s| s.parse::<Uuid>().ok())
        .filter(|id| id.get_version_num() == 4 && id.as_bytes()[8] >> 6 == 2 && headers.next().is_none())
    else {
        return Json(json!({"error":"invalid_idempotency_key"})).with_status(400);
    };
    // Request extraction loads JSON before the handler runs.
    match evidence::accepted(key).await {
        Ok(true) => return Json(json!({"error":"duplicate_contribution"})).with_status(409),
        Err(_) => return Json(json!({"error":"internal_error"})).with_status(500),
        Ok(false) => {}
    }
    request.extensions_mut().insert(ContributionKey(key));
    next.run(request).await
}
