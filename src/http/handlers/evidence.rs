use crate::actions::evidence::{self, Acceptance, Contribution};
use crate::http::middleware::ContributionKey;
use laravel::http::NoContent;
use laravel::prelude::*;
use serde_json::json;

pub async fn store(request: Request) -> Response {
    let Ok(input) = serde_json::from_slice::<Contribution>(request.content().map_or(&[][..], |bytes| bytes.as_ref()))
    else {
        return Json(json!({"error":"invalid_payload"})).with_status(422);
    };
    let key = request
        .extension::<ContributionKey>()
        .expect("contribution middleware")
        .0;
    match evidence::accept(key, input).await {
        Ok(Acceptance::InvalidPayload) => Json(json!({"error":"invalid_payload"})).with_status(422),
        Ok(Acceptance::InvalidCombination) => Json(json!({"error":"invalid_combination"})).with_status(422),
        Ok(Acceptance::Duplicate) => Json(json!({"error":"duplicate_contribution"})).with_status(409),
        Ok(Acceptance::Overflow) => Json(json!({"error":"aggregate_overflow"})).with_status(422),
        Ok(Acceptance::Accepted) => NoContent.into_response(),
        Err(_) => Json(json!({"error":"internal_error"})).with_status(500),
    }
}
