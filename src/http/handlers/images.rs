use laravel::prelude::*;
use serde_json::{Value, json};

use crate::trees::{self, Bg, Look, PALETTES, SIZES, SPECIES, STAGES, Species, Stage};

/// Every image endpoint reads the same parameters; each uses the ones that apply to it.
#[laravel::query]
pub struct TreeQuery {
    #[default]
    pub species: String,
    #[default = 1]
    pub seed: u64,
    #[default]
    pub palette: String,
    #[default = 32]
    pub size: u32,
    #[default]
    pub stage: String,
    #[default = 8]
    pub scale: u32,
    #[default = 1]
    pub outline: u8,
    #[default = 1]
    pub shadow: u8,
    #[default = 1]
    pub dither: u8,
    #[default = 0]
    pub bloom: u32,
    #[default]
    pub bg: String,
    #[default = 6]
    pub cols: u32,
    #[default = 3]
    pub rows: u32,
    #[default = 160]
    pub w: u32,
    #[default = 68]
    pub h: u32,
}

impl TreeQuery {
    pub fn look(&self) -> Look {
        Look {
            species: Species::parse_list(&self.species)[0],
            seed: self.seed,
            size: Look::clamp_size(self.size),
            stage: Stage::parse(&self.stage),
            outline: self.outline != 0,
            shadow: self.shadow != 0,
            dither: self.dither != 0,
            bloom: self.bloom.min(100),
        }
    }

    pub fn scale(&self, cells: u32) -> u32 {
        self.scale.clamp(1, 32).min((4096 / cells.max(1)).max(1))
    }
}

/// The same URL always gives the same bytes, so browsers and CDNs may keep them.
fn cached<T: IntoResponse>(body: T, content_type: &'static str) -> Response {
    body.with_headers([
        ("content-type", content_type),
        ("cache-control", "public, max-age=86400, stale-while-revalidate=604800"),
    ])
    .into_response()
}

pub async fn tree_png(Query(q): Query<TreeQuery>) -> Response {
    let look = q.look();
    let scale = q.scale(look.size);
    cached(
        trees::tree_png(&look, trees::palette(&q.palette), scale, Bg::parse(&q.bg)),
        "image/png",
    )
}

pub async fn tree_svg(Query(q): Query<TreeQuery>) -> Response {
    let look = q.look();
    let scale = q.scale(look.size);
    cached(
        trees::tree_svg(&look, trees::palette(&q.palette), scale),
        "image/svg+xml",
    )
}

pub async fn tree_json(Query(q): Query<TreeQuery>) -> Response {
    cached(
        trees::tree_json(&q.look(), trees::palette(&q.palette)),
        "application/json",
    )
}

pub async fn sheet(Query(q): Query<TreeQuery>) -> Response {
    let species = Species::parse_list(&q.species);
    let look = q.look();
    let cols = if species.len() > 1 {
        species.len() as u32
    } else {
        q.cols.clamp(1, 20)
    };
    let scale = q.scale((look.size + 2) * cols);
    cached(
        trees::sheet(
            &species,
            &look,
            trees::palette(&q.palette),
            cols,
            q.rows,
            scale,
            Bg::parse(&q.bg),
        ),
        "image/png",
    )
}

pub async fn forest(Query(q): Query<TreeQuery>) -> Response {
    let species = if q.species.is_empty() {
        SPECIES.to_vec()
    } else {
        Species::parse_list(&q.species)
    };
    let (w, h) = (q.w.clamp(48, 400), q.h.clamp(32, 240));
    let scale = q.scale(w.max(h));
    cached(
        trees::forest(&species, &q.look(), trees::palette(&q.palette), w, h, scale, false),
        "image/png",
    )
}

/// Species, palettes and sizes as data, for the page and for other tools.
pub fn catalog_value() -> Value {
    json!({
        "species": SPECIES.iter().map(|s| json!({ "id": s.id(), "label": s.label() })).collect::<Vec<_>>(),
        "palettes": PALETTES.iter().map(|p| {
            let sky: Vec<String> = p.sky.iter().map(|c| format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])).collect();
            json!({
            "id": p.id,
            "label": p.label,
            "leaf": (5..=8).map(|s| p.hex(s)).collect::<Vec<_>>(),
            "trunk": (2..=4).map(|s| p.hex(s)).collect::<Vec<_>>(),
            "accent": p.hex(9),
            "sky": sky,
            })
        }).collect::<Vec<_>>(),
        "sizes": SIZES,
        "stages": STAGES.iter().map(|s| s.id()).collect::<Vec<_>>(),
    })
}

pub async fn catalog() -> Response {
    Json(catalog_value())
        .with_header("cache-control", "public, max-age=3600")
        .into_response()
}
