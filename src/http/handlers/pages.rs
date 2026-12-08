use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use super::images::{TreeQuery, catalog_value};

pub async fn studio(Query(q): Query<TreeQuery>) -> Page {
    let look = q.look();
    inertia::render(
        "Studio",
        props! {
            catalog => catalog_value(),
            initial => serde_json::json!({
                "species": look.species.id(),
                "seed": look.seed,
                "palette": crate::trees::palette(&q.palette).id,
                "size": look.size,
                "outline": look.outline,
                "shadow": look.shadow,
                "dither": look.dither,
                "bloom": look.bloom,
                "bg": q.bg,
            }),
        },
    )
}

pub async fn atlas() -> Page {
    inertia::render("Atlas", props! { catalog => catalog_value() })
}

pub async fn docs() -> Page {
    inertia::render("Docs", props! { catalog => catalog_value() })
}
