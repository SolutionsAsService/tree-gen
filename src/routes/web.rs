use laravel::prelude::*;

use crate::http::handlers::pages;

pub fn routes(route: &mut Router) {
    route.get("/", pages::studio);
    route.get("/atlas", pages::atlas);
    route.get("/api-docs", pages::docs);

    route.fallback(async || laravel::abort(404));
}
