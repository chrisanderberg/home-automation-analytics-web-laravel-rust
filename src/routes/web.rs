use laravel::prelude::*;

use crate::http::handlers::{controls, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", controls::index);
    route.post("/controls", controls::store);
    route.get("/controls/{control}", controls::show);
    route.get("/comparison", welcome::show);

    route.fallback(async || laravel::abort(404));
}
