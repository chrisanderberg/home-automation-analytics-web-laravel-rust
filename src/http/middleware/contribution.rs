use crate::actions::evidence;
use crate::http::{contribution_error, duplicate_contribution, internal_error, invalid_payload};
use http_body_util::{BodyExt, LengthLimitError, Limited};
use laravel::http::{Next, middleware};
use laravel::{prelude::*, str::Uuid};
use serde_json::json;

#[derive(Clone, Copy)]
pub struct ContributionKey(pub Uuid);

#[middleware]
pub async fn check_contribution(request: Request, next: Next) -> Response {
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
    match evidence::is_accepted(key).await {
        Ok(true) => return duplicate_contribution(),
        Err(error) => return contribution_error(error),
        Ok(false) => {}
    }
    let mut request = match load_contribution(request).await {
        Ok(request) => request,
        Err(response) => return response,
    };
    request.extensions_mut().insert(ContributionKey(key));
    next.run(request).await
}

async fn load_contribution(request: Request) -> Result<Request, Response> {
    let media = request.header("content-type").and_then(|value| value.split(';').next());
    if !media.is_some_and(|value| value.trim().eq_ignore_ascii_case("application/json"))
        || request.headers().get_all("content-type").iter().count() != 1
    {
        return Err(Json(json!({"error":"unsupported_media_type"})).with_status(415));
    }
    let mut http = request.into_http();
    let body = std::mem::take(http.body_mut());
    let bytes = match Limited::new(body, 4096).collect().await {
        Ok(body) => body.to_bytes(),
        Err(error) if error.is::<LengthLimitError>() => {
            return Err(Json(json!({"error":"payload_too_large"})).with_status(413));
        }
        Err(_) => return Err(internal_error()),
    };
    if bytes.is_empty() {
        return Err(malformed_json());
    }
    *http.body_mut() = bytes.clone().into();
    let mut request = Request::from_http(http);
    if request.load_input().await.is_err() {
        // IgnoredAny checks syntax iteratively even beyond the framework's nesting limit.
        if let Ok(json) = std::str::from_utf8(&bytes)
            && serde_json::from_str::<serde::de::IgnoredAny>(json).is_ok()
        {
            return Err(invalid_payload());
        }
        return Err(malformed_json());
    }
    Ok(request)
}

fn malformed_json() -> Response {
    Json(json!({"error":"malformed_json"})).with_status(400)
}
