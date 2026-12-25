use crate::http::handlers::{discovery, evidence, evidence_exports};
use crate::http::middleware::{authenticate_analytics, check_contribution, load_lookup};
use laravel::http::middleware::LimitBody;
use laravel::prelude::*;
use serde_json::json;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.prefix("/v1").middleware(authenticate_analytics).group(|route| {
        route.get("/controls/{control_id}/evidence.csv", evidence_exports::api::show);
        // A route length check would reject oversized retries before checking the key.
        route
            .post("/evidence", evidence::store)
            .middleware(LimitBody::none())
            .middleware(check_contribution);
        route.middleware(load_lookup).group(|route| {
            route.get("/controls", discovery::index);
            route.post("/controls/lookup", discovery::show);
            route.post("/definitions/lookup", discovery::definitions::show);
            route.post("/experiments/lookup", discovery::experiments::show);
        });
    });
}
