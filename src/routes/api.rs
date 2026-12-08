use laravel::prelude::*;

use crate::http::handlers::images;

pub fn routes(route: &mut Router) {
    route.get("/tree.png", images::tree_png);
    route.get("/tree.svg", images::tree_svg);
    route.get("/tree.json", images::tree_json);
    route.get("/sheet.png", images::sheet);
    route.get("/forest.png", images::forest);
    route.get("/catalog", images::catalog);
}
