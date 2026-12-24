use laravel::prelude::*;

use crate::http::handlers::{conditions, controls, models, variants, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", controls::index);
    route.post("/controls", controls::store);
    route.get("/controls/{control}", controls::show);
    route.put("/controls/{control}", controls::update);
    route.post("/controls/{control}/models", models::store);
    route.post("/controls/{control}/conditions", conditions::store);
    route.post("/controls/{control}/variants", variants::store);
    route.scope_bindings().group(|route| {
        route.put("/controls/{control}/models/{strategy_model}", models::update);
        route.put("/controls/{control}/conditions/{condition}", conditions::update);
        route.put("/controls/{control}/variants/{evaluation_variant}", variants::update);
    });
    route.get("/comparison", welcome::show);

    route.fallback(async || laravel::abort(404));
}
