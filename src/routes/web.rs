use laravel::prelude::*;

use crate::http::handlers::{archives, conditions, controls, models, variants, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", controls::index);
    route.post("/controls", controls::store);
    route.get("/controls/{control}", controls::show);
    route.put("/controls/{control}/archive", archives::update);
    route.delete("/controls/{control}/archive", archives::destroy);
    route.post("/controls/{control}/models", models::store);
    route.post("/controls/{control}/conditions", conditions::store);
    route.post("/controls/{control}/variants", variants::store);
    route
        .put(
            "/controls/{control}/models/{strategy_model}/archive",
            archives::models::update,
        )
        .scope_bindings();
    route
        .delete(
            "/controls/{control}/models/{strategy_model}/archive",
            archives::models::destroy,
        )
        .scope_bindings();
    route
        .put(
            "/controls/{control}/conditions/{condition}/archive",
            archives::conditions::update,
        )
        .scope_bindings();
    route
        .delete(
            "/controls/{control}/conditions/{condition}/archive",
            archives::conditions::destroy,
        )
        .scope_bindings();
    route
        .put(
            "/controls/{control}/variants/{evaluation_variant}/archive",
            archives::variants::update,
        )
        .scope_bindings();
    route
        .delete(
            "/controls/{control}/variants/{evaluation_variant}/archive",
            archives::variants::destroy,
        )
        .scope_bindings();
    route.get("/comparison", welcome::show);

    route.fallback(async || laravel::abort(404));
}
