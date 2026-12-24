use laravel::prelude::*;

use crate::http::handlers::{conditions, controls, models, variants, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", controls::index);
    route.post("/controls", controls::store);
    route.get("/controls/{control}", controls::show);
    route.post("/controls/{control}/models", models::store);
    route.post("/controls/{control}/conditions", conditions::store);
    route.post("/controls/{control}/variants", variants::store);
    route.get("/comparison", welcome::show);

    route.fallback(async || laravel::abort(404));
}
