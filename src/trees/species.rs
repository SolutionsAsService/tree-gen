use std::f32::consts::PI;

use super::canvas::Canvas;
use super::palette::{ACCENT, LEAF, PALE, TRUNK};
use super::{Look, Rng};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Species {
    Oak,
    Pine,
    Palm,
    Birch,
    Willow,
    Acacia,
    Dead,
    Bush,
    Cactus,
}

pub const SPECIES: [Species; 9] = [
    Species::Oak,
    Species::Pine,
    Species::Palm,
    Species::Birch,
    Species::Willow,
    Species::Acacia,
    Species::Dead,
    Species::Bush,
    Species::Cactus,
];

impl Species {
    pub fn id(self) -> &'static str {
        match self {
            Species::Oak => "oak",
            Species::Pine => "pine",
            Species::Palm => "palm",
            Species::Birch => "birch",
            Species::Willow => "willow",
            Species::Acacia => "acacia",
            Species::Dead => "dead",
            Species::Bush => "bush",
            Species::Cactus => "cactus",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Species::Oak => "Oak",
            Species::Pine => "Pine",
            Species::Palm => "Palm",
            Species::Birch => "Birch",
            Species::Willow => "Willow",
            Species::Acacia => "Acacia",
            Species::Dead => "Snag",
            Species::Bush => "Bush",
            Species::Cactus => "Saguaro",
        }
    }

    pub fn parse(id: &str) -> Option<Species> {
        SPECIES.iter().copied().find(|s| s.id() == id.trim())
    }

    /// Comma list or `all`; unknown names are dropped, and an empty result is `oak`.
    pub fn parse_list(list: &str) -> Vec<Species> {
        if list.trim() == "all" {
            return SPECIES.to_vec();
        }
        let found: Vec<_> = list.split(',').filter_map(Species::parse).collect();
        if found.is_empty() { vec![Species::Oak] } else { found }
    }
}

/// Paint one tree onto a fresh canvas.
pub fn paint(look: &Look, snowy: bool) -> Canvas {
    let mut rng = Rng::new(look.seed.wrapping_mul(0x2545_F491_4F6C_DD1D) ^ look.species as u64);
    let mut c = Canvas::new(look.size, look.dither, look.seed ^ 0xA5A5);
    let n = look.size as f32;
    let gy = (n * 0.92).floor();
    let cx = n / 2.0 + rng.range(-0.04, 0.04) * n;
    match look.species {
        Species::Oak => oak(&mut c, &mut rng, n, gy, cx),
        Species::Pine => pine(&mut c, &mut rng, n, gy, cx, snowy),
        Species::Palm => palm(&mut c, &mut rng, n, gy, cx),
        Species::Birch => birch(&mut c, &mut rng, n, gy, cx),
        Species::Willow => willow(&mut c, &mut rng, n, gy, cx),
        Species::Acacia => acacia(&mut c, &mut rng, n, gy, cx),
        Species::Dead => dead(&mut c, &mut rng, n, gy, cx),
        Species::Bush => bush(&mut c, &mut rng, n, gy, cx),
        Species::Cactus => cactus(&mut c, &mut rng, n, gy, cx),
    }
    if !matches!(
        look.species,
        Species::Dead | Species::Pine | Species::Palm | Species::Cactus
    ) {
        c.bloom(look.bloom, ACCENT, &mut rng);
    }
    if look.outline {
        c.outline();
    }
    c
}

#[allow(clippy::too_many_arguments)]
fn canopy(c: &mut Canvas, rng: &mut Rng, cx: f32, cy: f32, sx: f32, sy: f32, count: usize, r0: f32, r1: f32) {
    let mut blobs: Vec<(f32, f32, f32)> = (0..count)
        .map(|_| {
            let a = rng.range(0.0, 2.0 * PI);
            let d = rng.f().sqrt();
            (cx + a.cos() * d * sx, cy + a.sin() * d * sy, rng.range(r0, r1))
        })
        .collect();
    blobs.sort_by(|a, b| b.1.total_cmp(&a.1));
    for (x, y, r) in blobs {
        c.blob(x, y, r, r * 0.9, LEAF);
    }
}

fn oak(c: &mut Canvas, rng: &mut Rng, n: f32, gy: f32, cx: f32) {
    let h = n * rng.range(0.32, 0.42);
    let w = (n * rng.range(0.11, 0.16)).max(2.0);
    let bow = rng.range(-0.03, 0.03) * n;
    c.trunk(
        cx,
        gy,
        cx + rng.range(-0.04, 0.04) * n,
        gy - h,
        bow,
        w * 1.3,
        w,
        TRUNK,
        false,
    );
    let crown = gy - h - n * 0.14;
    canopy(
        c,
        rng,
        cx,
        crown,
        n * 0.2,
        n * 0.12,
        6 + (n / 9.0) as usize,
        n * 0.14,
        n * 0.22,
    );
    c.blob(cx, crown - n * 0.1, n * 0.2, n * 0.14, LEAF);
}

fn pine(c: &mut Canvas, rng: &mut Rng, n: f32, gy: f32, cx: f32, snowy: bool) {
    let trunk_h = n * 0.14;
    c.trunk(
        cx,
        gy,
        cx,
        gy - trunk_h,
        0.0,
        (n * 0.1).max(2.0),
        (n * 0.09).max(2.0),
        TRUNK,
        false,
    );
    let tiers = 3 + (n / 20.0) as i32 + rng.range(0.0, 3.0) as i32;
    let girth = rng.range(0.75, 1.2);
    let top = n * rng.range(0.03, 0.12);
    let bottom = gy - trunk_h * 0.6;
    let span = bottom - top;
    for t in 0..tiers {
        let f = t as f32 / tiers as f32;
        let y0 = top + span * f * 0.92;
        let y1 = top + span * ((t + 1) as f32 / tiers as f32) + n * 0.05;
        let max_half = n * girth * (0.1 + 0.2 * (f + 1.0 / tiers as f32).min(1.0));
        let rows = ((y1 - y0).ceil() as i32).max(2);
        for r in 0..rows {
            let y = (y0 + r as f32).round() as i32;
            let half = max_half * (r as f32 + 1.0) / rows as f32 + rng.range(-0.4, 0.4);
            let (l, rt) = ((cx - half).round() as i32, (cx + half).round() as i32);
            for x in l..=rt {
                let u = (x - l) as f32 / (rt - l).max(1) as f32;
                let mut tone: u8 = if u < 0.3 {
                    2
                } else if u < 0.62 {
                    1
                } else {
                    0
                };
                if r >= rows - 2 {
                    tone = tone.saturating_sub(1);
                }
                if c.dither && (x + y) % 2 == 0 && (u - 0.3).abs() < 0.07 {
                    tone = (tone + 1).min(3);
                }
                let capped = snowy && (r < 2 || (t == 0 && r < 3));
                c.set(x, y, if capped { ACCENT } else { LEAF + tone });
            }
        }
    }
}

fn palm(c: &mut Canvas, rng: &mut Rng, n: f32, gy: f32, cx: f32) {
    let h = n * rng.range(0.52, 0.64);
    let lean = rng.range(-0.18, 0.18) * n;
    let top = (cx + lean, gy - h);
    c.trunk(
        cx,
        gy,
        top.0,
        top.1,
        -lean * 0.35,
        (n * 0.1).max(2.0),
        (n * 0.07).max(1.0),
        TRUNK,
        true,
    );
    let len = n * rng.range(0.38, 0.46);
    let fronds = 7 + (n / 20.0) as i32;
    for i in 0..fronds {
        let side = if i % 2 == 0 { 1.0f32 } else { -1.0 };
        let upright = i >= fronds - 2;
        let reach = if upright {
            rng.range(0.05, 0.25)
        } else {
            rng.range(0.45, 1.0)
        } * len;
        let rise = if upright {
            len * 0.85
        } else {
            rng.range(0.3, 0.75) * len
        };
        let drop = if upright {
            -len * 0.5
        } else {
            rng.range(0.3, 0.75) * len
        };
        let (sx, sy) = top;
        let (ex, ey) = (sx + side * reach, sy + drop);
        let (kx, ky) = (sx + side * reach * 0.55, sy - rise);
        let steps = ((len * 3.0) as i32).max(4);
        for s in 0..=steps {
            let t = s as f32 / steps as f32;
            let (u, v) = (1.0 - t, t);
            let x = (u * u * sx + 2.0 * u * v * kx + v * v * ex).round() as i32;
            let y = (u * u * sy + 2.0 * u * v * ky + v * v * ey).round() as i32;
            let inward = side as i32 * (t > 0.5) as i32;
            c.set(x, y, LEAF + 2);
            c.set(x, y + 1, LEAF + 1);
            if s % 2 == 0 && t > 0.15 {
                c.set(x - inward, y + 2, LEAF + 1);
                if s % 4 == 0 {
                    c.set(x - inward, y + 3, LEAF);
                }
            }
            if s % 3 == 0 {
                c.set(x, y - 1, LEAF + 3);
            }
        }
    }
    for k in 0..3 {
        c.set(top.0.round() as i32 + k - 1, top.1.round() as i32 + 1 + (k % 2), TRUNK);
    }
}

fn birch(c: &mut Canvas, rng: &mut Rng, n: f32, gy: f32, cx: f32) {
    let h = n * rng.range(0.5, 0.6);
    let w = (n * 0.085).max(2.0);
    let lean = rng.range(-0.05, 0.05) * n;
    c.trunk(cx, gy, cx + lean, gy - h, 0.0, w * 1.15, w * 0.8, PALE, false);
    let mut y = gy - 2.0;
    while y > gy - h {
        let x = cx + lean * (gy - y) / h + rng.range(-0.3, 0.3) * w;
        c.set(x.round() as i32, y.round() as i32, TRUNK);
        if rng.chance(0.4) {
            c.set(x.round() as i32 + 1, y.round() as i32, TRUNK);
        }
        y -= rng.range(2.0, 4.0);
    }
    let top = (cx + lean, gy - h);
    for _ in 0..4 {
        let dir = if rng.chance(0.5) { 1.0 } else { -1.0 };
        let (sy, len) = (top.1 + rng.range(0.0, 0.2) * h, rng.range(0.1, 0.2) * n);
        c.line(
            top.0 as i32,
            sy as i32,
            (top.0 + dir * len) as i32,
            (sy - len * 0.6) as i32,
            TRUNK + 1,
        );
    }
    canopy(
        c,
        rng,
        top.0,
        top.1 - n * 0.06,
        n * 0.2,
        n * 0.2,
        9 + (n / 8.0) as usize,
        n * 0.08,
        n * 0.14,
    );
}

fn willow(c: &mut Canvas, rng: &mut Rng, n: f32, gy: f32, cx: f32) {
    let h = n * rng.range(0.3, 0.38);
    let w = (n * 0.15).max(3.0);
    let bow = rng.range(-0.06, 0.06) * n;
    c.trunk(
        cx,
        gy,
        cx + rng.range(-0.05, 0.05) * n,
        gy - h,
        bow,
        w * 1.4,
        w,
        TRUNK,
        false,
    );
    let dome = gy - h - n * 0.1;
    canopy(
        c,
        rng,
        cx,
        dome,
        n * 0.17,
        n * 0.07,
        5 + (n / 12.0) as usize,
        n * 0.13,
        n * 0.2,
    );
    let reach = n * 0.34;
    let mut x = cx - reach;
    while x <= cx + reach {
        let edge = 1.0 - ((x - cx).abs() / reach).powi(2);
        let len = (n * rng.range(0.22, 0.46) * (0.45 + 0.55 * edge)).max(3.0);
        let top = dome + n * 0.02 + n * 0.06 * edge;
        let phase = rng.range(0.0, 6.0);
        for k in 0..len as i32 {
            let sway = ((k as f32 * 0.55 + phase).sin() * 0.8).round() as i32;
            let tone = if k as f32 > len * 0.65 {
                0
            } else if k % 3 == 0 {
                2
            } else {
                1
            };
            c.set(x.round() as i32 + sway, (top + k as f32).round() as i32, LEAF + tone);
        }
        x += if n > 40.0 { 1.0 } else { 2.0 };
    }
}

fn acacia(c: &mut Canvas, rng: &mut Rng, n: f32, gy: f32, cx: f32) {
    let h = n * rng.range(0.38, 0.46);
    let fork = gy - h * 0.62;
    let w = (n * 0.09).max(2.0);
    c.trunk(cx, gy, cx, fork, rng.range(-0.04, 0.04) * n, w * 1.3, w, TRUNK, false);
    let reach = n * 0.2;
    let top = gy - h;
    for side in [-1.0f32, 1.0] {
        let (ex, ey) = (cx + side * reach * rng.range(0.7, 1.1), top + n * 0.04);
        c.trunk(cx, fork, ex, ey, side * n * 0.03, w * 0.8, w * 0.5, TRUNK, false);
    }
    c.trunk(
        cx,
        fork,
        cx + rng.range(-0.05, 0.05) * n,
        top + n * 0.03,
        0.0,
        w * 0.7,
        w * 0.5,
        TRUNK,
        false,
    );
    for layer in 0..2 {
        let y = top - layer as f32 * n * 0.07;
        for _ in 0..5 + (n / 16.0) as usize {
            let x = cx + rng.range(-1.0, 1.0) * n * 0.3 * (1.0 - layer as f32 * 0.25);
            let (rx, ry) = (n * rng.range(0.1, 0.17), n * rng.range(0.045, 0.07));
            c.blob(x, y + rng.range(-0.02, 0.02) * n, rx, ry, LEAF);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn grow(c: &mut Canvas, rng: &mut Rng, x: f32, y: f32, angle: f32, len: f32, depth: i32, w: f32) {
    let (ex, ey) = (x + angle.cos() * len, y - angle.sin() * len);
    let steps = (len.ceil() as i32 * 2).max(2);
    for s in 0..=steps {
        let t = s as f32 / steps as f32;
        let (px, py) = ((x + (ex - x) * t).round() as i32, (y + (ey - y) * t).round() as i32);
        c.set(px, py, TRUNK + 1);
        if w >= 2.0 {
            c.set(px + 1, py, TRUNK);
            if w >= 3.0 {
                c.set(px - 1, py, TRUNK + 2);
            }
        }
    }
    if depth == 0 || len < 2.0 {
        return;
    }
    let kids = if depth > 2 { 2 } else { 2 + rng.chance(0.4) as i32 };
    for k in 0..kids {
        let turn = if k % 2 == 0 { 1.0 } else { -1.0 } * rng.range(0.3, 0.8);
        let shrink = rng.range(0.6, 0.8);
        grow(
            c,
            rng,
            ex,
            ey,
            angle + turn,
            len * shrink,
            depth - 1,
            (w - 1.0).max(1.0),
        );
    }
}

fn dead(c: &mut Canvas, rng: &mut Rng, n: f32, gy: f32, cx: f32) {
    let h = n * rng.range(0.28, 0.36);
    let w = (n * 0.11).max(2.0);
    c.trunk(
        cx,
        gy,
        cx,
        gy - h,
        rng.range(-0.04, 0.04) * n,
        w * 1.3,
        w * 0.8,
        TRUNK,
        false,
    );
    let depth = 3 + (n / 40.0) as i32;
    let a = PI / 2.0 + rng.range(-0.3, 0.3);
    grow(c, rng, cx, gy - h, a, n * 0.24, depth, 3.0);
    let a = PI / 2.0 + rng.range(0.7, 1.1);
    grow(c, rng, cx, gy - h * 0.7, a, n * 0.18, depth - 1, 2.0);
    let a = PI / 2.0 - rng.range(0.7, 1.1);
    grow(c, rng, cx, gy - h * 0.55, a, n * 0.17, depth - 1, 2.0);
}

fn bush(c: &mut Canvas, rng: &mut Rng, n: f32, gy: f32, cx: f32) {
    let count = 4 + (n / 14.0) as usize;
    let mut blobs: Vec<(f32, f32, f32)> = (0..count)
        .map(|_| {
            let r = n * rng.range(0.1, 0.17);
            (
                cx + rng.range(-1.0, 1.0) * n * 0.22,
                gy - r * 0.8 - rng.range(0.0, 0.12) * n,
                r,
            )
        })
        .collect();
    blobs.sort_by(|a, b| a.1.total_cmp(&b.1));
    for (x, y, r) in blobs {
        c.blob(x, y, r * 1.1, r * 0.85, LEAF);
    }
}

fn column(c: &mut Canvas, x: f32, y0: f32, y1: f32, w: f32) {
    let (left, right) = ((x - w / 2.0).round() as i32, (x + w / 2.0).round() as i32);
    let top = y1.round() as i32;
    for y in top..=y0.round() as i32 {
        for xi in left..right.max(left + 1) {
            let u = (xi - left) as f32 / (right - left).max(1) as f32;
            let mut tone: u8 = if u < 0.3 {
                2
            } else if u < 0.7 {
                1
            } else {
                0
            };
            if (xi - left) % 3 == 2 && w > 4.0 {
                tone = tone.saturating_sub(1);
            }
            let rounded = y == top && (xi == left || xi == right - 1);
            if !rounded {
                c.set(xi, y, LEAF + tone);
            }
        }
    }
}

fn cactus(c: &mut Canvas, rng: &mut Rng, n: f32, gy: f32, cx: f32) {
    let h = n * rng.range(0.55, 0.68);
    let w = (n * 0.15).max(3.0);
    column(c, cx, gy, gy - h, w);
    let arm_w = (w * 0.65).max(2.0);
    for side in [-1.0f32, 1.0] {
        if rng.chance(0.85) {
            let y = gy - h * rng.range(0.35, 0.6);
            let ax = cx + side * (w * rng.range(1.0, 1.4) + arm_w);
            let rise = h * rng.range(0.22, 0.38);
            for xi in cx.min(ax).round() as i32..=cx.max(ax).round() as i32 {
                for yy in 0..arm_w as i32 {
                    c.set(xi, y.round() as i32 - yy, LEAF + 1);
                }
            }
            column(c, ax, y, y - rise, arm_w);
        }
    }
    if rng.chance(0.7) {
        c.set(cx.round() as i32, (gy - h).round() as i32 - 1, ACCENT);
        c.set(cx.round() as i32 - 1, (gy - h).round() as i32, ACCENT);
    }
}
