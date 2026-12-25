use laravel::prelude::*;

use crate::http::handlers::{
    archives, comparisons, conditions, controls, evidence, evidence_exports, models, rankings, variants, welcome,
};

pub fn routes(route: &mut Router) {
    route.get("/", controls::index);
    route.post("/controls", controls::store);
    route.get("/controls/{control}", controls::show);
    route.get("/controls/{control}/evidence", evidence::index);
    route.get("/controls/{control}/evidence.csv", evidence_exports::show);
    route.get("/controls/{control}/rankings", rankings::index);
    route.get("/controls/{control}/compare", comparisons::index);
    route.delete("/controls/{control}/evidence", evidence::destroy);
    route.put("/controls/{control}", controls::update);
    route.delete("/controls/{control}", controls::destroy);
    route.put("/controls/{control}/archive", archives::update);
    route.delete("/controls/{control}/archive", archives::destroy);
    route.post("/controls/{control}/models", models::store);
    route.post("/controls/{control}/conditions", conditions::store);
    route.post("/controls/{control}/variants", variants::store);

    route.scope_bindings().group(|route| {
        route.put("/controls/{control}/models/{strategy_model}", models::update);
        route.delete("/controls/{control}/models/{strategy_model}", models::destroy);
        route.put("/controls/{control}/conditions/{condition}", conditions::update);
        route.delete("/controls/{control}/conditions/{condition}", conditions::destroy);
        route.put("/controls/{control}/variants/{evaluation_variant}", variants::update);
        route.delete("/controls/{control}/variants/{evaluation_variant}", variants::destroy);
        route.put(
            "/controls/{control}/models/{strategy_model}/archive",
            archives::models::update,
        );
        route.delete(
            "/controls/{control}/models/{strategy_model}/archive",
            archives::models::destroy,
        );
        route.put(
            "/controls/{control}/conditions/{condition}/archive",
            archives::conditions::update,
        );
        route.delete(
            "/controls/{control}/conditions/{condition}/archive",
            archives::conditions::destroy,
        );
        route.put(
            "/controls/{control}/variants/{evaluation_variant}/archive",
            archives::variants::update,
        );
        route.delete(
            "/controls/{control}/variants/{evaluation_variant}/archive",
            archives::variants::destroy,
        );
    });

    route.get("/comparison", welcome::show);

    route.fallback(async || laravel::abort(404));
}
