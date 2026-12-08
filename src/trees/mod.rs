//! Procedural pixel trees: a seeded generator that paints onto a small grid of palette slots.
//! The same parameters always give the same tree, so every URL is a stable, cacheable image.

mod canvas;
mod palette;
mod render;
mod species;

pub use palette::{PALETTES, Palette, palette};
pub use render::{Bg, forest, sheet, tree_json, tree_png, tree_svg};
pub use species::{SPECIES, Species};

/// 128 to 256 are for giant trees seen from far away: a mouse-scale world needs a full-grown tree to fill the screen.
pub const SIZES: [u32; 9] = [16, 24, 32, 48, 64, 96, 128, 192, 256];

/// Where a tree is in its life: a sapling to be cut, a full-grown tree, the stump it leaves, or the felled log.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Stage {
    #[default]
    Grown,
    Sapling,
    Stump,
    Log,
}

pub const STAGES: [Stage; 4] = [Stage::Grown, Stage::Sapling, Stage::Stump, Stage::Log];

impl Stage {
    pub fn id(self) -> &'static str {
        match self {
            Stage::Grown => "grown",
            Stage::Sapling => "sapling",
            Stage::Stump => "stump",
            Stage::Log => "log",
        }
    }

    /// Unknown names are the full-grown tree.
    pub fn parse(id: &str) -> Stage {
        STAGES.iter().copied().find(|s| s.id() == id.trim()).unwrap_or_default()
    }
}

/// SplitMix64: tiny, fast, and identical on every platform.
#[derive(Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng(seed ^ 0x9E37_79B9_7F4A_7C15);
        rng.next_u64();
        rng
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    pub fn f(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.f()
    }

    pub fn chance(&mut self, p: f32) -> bool {
        self.f() < p
    }

    pub fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[(self.next_u64() % items.len() as u64) as usize]
    }
}

/// Position hash in 0..1, used for stable per-pixel noise.
pub fn hash(x: i32, y: i32, salt: u64) -> f32 {
    let mut h = (x as i64 as u64).wrapping_mul(0x9E37_79B1_85EB_CA87)
        ^ (y as i64 as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
        ^ salt.wrapping_mul(0x1656_67B1_9E37_79F9);
    h ^= h >> 29;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 32;
    (h & 0xFFFF) as f32 / 65536.0
}

/// Everything that decides how one tree looks.
#[derive(Clone, Debug)]
pub struct Look {
    pub species: Species,
    pub seed: u64,
    pub size: u32,
    pub stage: Stage,
    pub outline: bool,
    pub shadow: bool,
    pub dither: bool,
    /// 0..=100: how many flowers or fruit dot the canopy.
    pub bloom: u32,
}

impl Look {
    pub fn clamp_size(size: u32) -> u32 {
        SIZES.iter().copied().min_by_key(|s| s.abs_diff(size)).unwrap_or(32)
    }
}
