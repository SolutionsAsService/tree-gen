use super::palette::{LEAF, OUTLINE, TRUNK};
use super::{Rng, hash};

pub struct Canvas {
    pub n: i32,
    pub px: Vec<u8>,
    pub dither: bool,
    pub salt: u64,
}

const BAYER: [[f32; 4]; 4] = [
    [0.0, 8.0, 2.0, 10.0],
    [12.0, 4.0, 14.0, 6.0],
    [3.0, 11.0, 1.0, 9.0],
    [15.0, 7.0, 13.0, 5.0],
];

impl Canvas {
    pub fn new(n: u32, dither: bool, salt: u64) -> Self {
        Canvas {
            n: n as i32,
            px: vec![0; (n * n) as usize],
            dither,
            salt,
        }
    }

    pub fn get(&self, x: i32, y: i32) -> u8 {
        if x < 0 || y < 0 || x >= self.n || y >= self.n {
            0
        } else {
            self.px[(y * self.n + x) as usize]
        }
    }

    pub fn set(&mut self, x: i32, y: i32, slot: u8) {
        if x >= 0 && y >= 0 && x < self.n && y < self.n {
            self.px[(y * self.n + x) as usize] = slot;
        }
    }

    /// Bresenham line.
    pub fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, slot: u8) {
        let (dx, dy) = ((x1 - x0).abs(), -(y1 - y0).abs());
        let (sx, sy) = (if x0 < x1 { 1 } else { -1 }, if y0 < y1 { 1 } else { -1 });
        let (mut x, mut y, mut err) = (x0, y0, dx + dy);
        loop {
            self.set(x, y, slot);
            if x == x1 && y == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x += sx;
            }
            if e2 <= dx {
                err += dx;
                y += sy;
            }
        }
    }

    /// A lit, dithered leaf blob. Light comes from the upper left.
    pub fn blob(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, ramp: u8) {
        let rx = rx.max(1.0);
        let ry = ry.max(1.0);
        let salt = self.salt ^ ((cx * 31.0) as u64).wrapping_mul(7919) ^ ((cy * 17.0) as u64);
        for y in (cy - ry - 1.0).floor() as i32..=(cy + ry + 1.0).ceil() as i32 {
            for x in (cx - rx - 1.0).floor() as i32..=(cx + rx + 1.0).ceil() as i32 {
                let dx = (x as f32 + 0.5 - cx) / rx;
                let dy = (y as f32 + 0.5 - cy) / ry;
                let d2 = dx * dx + dy * dy;
                let edge = 1.0 + (hash(x, y, salt) - 0.5) * 0.22;
                if d2 > edge * edge {
                    continue;
                }
                let nz = (1.0 - d2.min(1.0)).sqrt();
                let mut lit = -0.5 * dx - 0.7 * dy + 0.55 * nz - 0.12;
                lit += if self.dither {
                    (BAYER[(y & 3) as usize][(x & 3) as usize] / 16.0 - 0.5) * 0.3
                } else {
                    (hash(x, y, salt ^ 5) - 0.5) * 0.05
                };
                let mut tone = if lit > 0.55 {
                    3
                } else if lit > 0.25 {
                    2
                } else if lit > -0.1 {
                    1
                } else {
                    0
                };
                if tone < 3 && hash(x, y, salt ^ 9) < 0.035 {
                    tone += 1;
                }
                self.set(x, y, ramp + tone);
            }
        }
    }

    /// Tapered trunk scanned row by row: light on the left, dark on the right.
    #[allow(clippy::too_many_arguments)]
    pub fn trunk(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, bow: f32, w0: f32, w1: f32, ramp: u8, rings: bool) {
        let rows = (y0 - y1).max(1.0);
        for y in y1.round() as i32..=y0.round() as i32 {
            let t = ((y0 - y as f32) / rows).clamp(0.0, 1.0);
            let centre = x0 + (x1 - x0) * t + bow * 4.0 * t * (1.0 - t);
            let w = (w0 + (w1 - w0) * t).max(1.0);
            let (left, right) = (centre - w / 2.0, centre + w / 2.0);
            let a = left.round() as i32;
            let b = (right.round() as i32).max(a + 1);
            for x in a..b {
                let u = (x as f32 + 0.5 - left) / w;
                let mut slot = if w < 2.5 {
                    ramp + 1
                } else if u < 0.3 {
                    ramp + 2
                } else if u > 0.68 {
                    ramp
                } else {
                    ramp + 1
                };
                if rings && y % 3 == 0 && u > 0.3 {
                    slot = ramp;
                }
                self.set(x, y, slot);
            }
        }
    }

    pub fn ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, slot: u8) {
        for y in (cy - ry).floor() as i32..=(cy + ry).ceil() as i32 {
            for x in (cx - rx).floor() as i32..=(cx + rx).ceil() as i32 {
                let (dx, dy) = ((x as f32 + 0.5 - cx) / rx.max(0.5), (y as f32 + 0.5 - cy) / ry.max(0.5));
                if dx * dx + dy * dy <= 1.0 {
                    self.set(x, y, slot);
                }
            }
        }
    }

    /// Bark on a big trunk: dark grooves in vertical runs and a few light flecks, so a tall trunk is not one flat ramp.
    pub fn bark(&mut self, salt: u64) {
        if self.n < 48 {
            return;
        }
        let run = 3 + self.n / 40;
        for y in 0..self.n {
            for x in 0..self.n {
                let s = self.get(x, y);
                if !(TRUNK..=TRUNK + 2).contains(&s) {
                    continue;
                }
                let groove = hash(x / 2, y / run, salt) < 0.3;
                if groove && s > TRUNK {
                    self.set(x, y, s - 1);
                } else if !groove && s < TRUNK + 2 && hash(x, y, salt ^ 3) < 0.035 {
                    self.set(x, y, s + 1);
                }
            }
        }
    }

    /// One-pixel outline around everything painted.
    pub fn outline(&mut self) {
        let src = self.px.clone();
        let n = self.n;
        for y in 0..n {
            for x in 0..n {
                if src[(y * n + x) as usize] != 0 {
                    continue;
                }
                let near = |dx: i32, dy: i32| {
                    let (nx, ny) = (x + dx, y + dy);
                    nx >= 0 && ny >= 0 && nx < n && ny < n && src[(ny * n + nx) as usize] != 0
                };
                if near(1, 0) || near(-1, 0) || near(0, 1) || near(0, -1) {
                    self.set(x, y, OUTLINE);
                }
            }
        }
    }

    /// Flowers and fruit scattered on canopy pixels that have leaf on every side.
    pub fn bloom(&mut self, percent: u32, accent: u8, rng: &mut Rng) {
        if percent == 0 {
            return;
        }
        let p = percent as f32 / 100.0 * 0.16;
        let src = self.px.clone();
        let n = self.n;
        let is_leaf = |s: u8| (LEAF..=LEAF + 3).contains(&s);
        for y in 1..n - 1 {
            for x in 1..n - 1 {
                let s = src[(y * n + x) as usize];
                let inner = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .iter()
                    .all(|(dx, dy)| is_leaf(src[((y + dy) * n + x + dx) as usize]));
                if inner && is_leaf(s) && s > LEAF && rng.chance(p) {
                    self.set(x, y, accent);
                }
            }
        }
    }
}
