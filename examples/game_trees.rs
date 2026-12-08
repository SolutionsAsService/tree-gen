//! Writes the tree sprites the Brine & Brie game loads: giant full-grown trees, saplings, stumps and felled logs.
//! `cargo run --example game_trees -- <out-dir> [palette]`
use app::trees::{Bg, Look, Species, Stage, palette, tree_png};

fn main() {
    let mut args = std::env::args().skip(1);
    let out = args.next().unwrap_or_else(|| "game_trees".into());
    let pal = palette(&args.next().unwrap_or_else(|| "meadow".into()));
    std::fs::create_dir_all(&out).expect("create the output directory");
    let look = |species, seed, size: u32, stage| Look { species, seed, size, stage, outline: true, shadow: true, dither: size < 192, bloom: 0 };
    let mut jobs = Vec::new();
    for (i, seed) in [3u64, 8, 14].into_iter().enumerate() {
        jobs.push((format!("oak_giant_{i}"), look(Species::Oak, seed, 256, Stage::Grown)));
    }
    for (i, seed) in [5u64, 9].into_iter().enumerate() {
        jobs.push((format!("pine_giant_{i}"), look(Species::Pine, seed, 256, Stage::Grown)));
    }
    for (i, seed) in [4u64, 11].into_iter().enumerate() {
        jobs.push((format!("birch_giant_{i}"), look(Species::Birch, seed, 192, Stage::Grown)));
    }
    for (i, (sp, seed)) in [(Species::Oak, 2u64), (Species::Birch, 6), (Species::Oak, 12)].into_iter().enumerate() {
        jobs.push((format!("sapling_{i}"), look(sp, seed, 64, Stage::Sapling)));
        jobs.push((format!("stump_{i}"), look(sp, seed, 64, Stage::Stump)));
        jobs.push((format!("log_{i}"), look(sp, seed, 96, Stage::Log)));
    }
    for (name, look) in jobs {
        std::fs::write(format!("{out}/{name}.png"), tree_png(&look, pal, 1, Bg::None)).expect("write a sprite");
    }
}
