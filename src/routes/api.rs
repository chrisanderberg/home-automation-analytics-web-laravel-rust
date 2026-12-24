use crate::http::handlers::discovery;
use crate::http::middleware::authenticate_discovery;
use laravel::prelude::*;
use serde_json::json;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.prefix("/v1").middleware(authenticate_discovery).group(|route| {
        route.get("/controls", discovery::index);
        route.post("/controls/lookup", discovery::show);
        route.post("/definitions/lookup", discovery::definitions::show);
        route.post("/experiments/lookup", discovery::experiments::show);
    });
}
