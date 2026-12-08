use app::trees::{self, Bg, Look, PALETTES, SIZES, SPECIES, STAGES, Stage};

fn look(species: trees::Species, seed: u64, size: u32) -> Look {
    Look {
        species,
        seed,
        size,
        stage: Stage::Grown,
        outline: true,
        shadow: true,
        dither: true,
        bloom: 20,
    }
}

#[test]
fn the_same_seed_draws_the_same_tree() {
    for sp in SPECIES {
        let a = trees::tree_json(&look(sp, 7, 32), &PALETTES[0]);
        let b = trees::tree_json(&look(sp, 7, 32), &PALETTES[0]);
        assert_eq!(a, b, "{} is not deterministic", sp.id());
    }
}

#[test]
fn different_seeds_draw_different_trees() {
    for sp in SPECIES {
        let a = trees::tree_json(&look(sp, 1, 48), &PALETTES[0]);
        let b = trees::tree_json(&look(sp, 2, 48), &PALETTES[0]);
        assert_ne!(a, b, "{} ignores its seed", sp.id());
    }
}

#[test]
fn every_species_paints_something_at_every_size() {
    for sp in SPECIES {
        for size in SIZES {
            let v: serde_json::Value =
                serde_json::from_str(&trees::tree_json(&look(sp, 3, size), &PALETTES[0])).unwrap();
            let rows = v["rows"].as_array().unwrap();
            assert_eq!(rows.len(), size as usize);
            let painted = rows
                .iter()
                .flat_map(|r| r.as_str().unwrap().chars())
                .filter(|c| *c != '0')
                .count();
            assert!(painted > size as usize, "{} at {size} is nearly empty", sp.id());
        }
    }
}

#[test]
fn outputs_are_valid_images() {
    let l = look(SPECIES[2], 12, 32);
    let png = trees::tree_png(&l, &PALETTES[2], 4, Bg::Sky);
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
    let svg = trees::tree_svg(&l, &PALETTES[2], 4);
    assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    let sheet = trees::sheet(&SPECIES, &l, &PALETTES[0], 9, 2, 2, Bg::None);
    assert_eq!(&sheet[..4], b"\x89PNG");
    let forest = trees::forest(&SPECIES, &l, &PALETTES[4], 160, 68, 2, false);
    assert_eq!(&forest[..4], b"\x89PNG");
}

fn top_row(look: &Look) -> usize {
    let v: serde_json::Value = serde_json::from_str(&trees::tree_json(look, &PALETTES[0])).unwrap();
    v["rows"].as_array().unwrap().iter().position(|r| r.as_str().unwrap().chars().any(|c| c != '0')).unwrap()
}

#[test]
fn every_stage_paints_something() {
    for stage in STAGES {
        let mut l = look(trees::Species::Oak, 3, 96);
        l.stage = stage;
        assert!(top_row(&l) < 96, "{} painted nothing", stage.id());
    }
}

#[test]
fn a_stump_and_a_sapling_stand_lower_than_the_full_grown_tree() {
    let mut tree = look(trees::Species::Oak, 3, 128);
    let grown = top_row(&tree);
    tree.stage = Stage::Stump;
    assert!(top_row(&tree) > grown + 30);
    tree.stage = Stage::Sapling;
    assert!(top_row(&tree) > grown + 10);
}

#[test]
fn giant_sizes_draw_a_taller_oak_than_the_small_recipe() {
    let giant = top_row(&look(trees::Species::Oak, 3, 256));
    assert!(giant < 30, "a 256 px oak should reach the top of its canvas, top row {giant}");
}

#[test]
fn unknown_stage_names_fall_back_to_grown() {
    assert_eq!(Stage::parse("nonsense"), Stage::Grown);
    assert_eq!(Stage::parse("stump"), Stage::Stump);
}
