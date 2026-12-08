use std::f32::consts::PI;

use super::canvas::Canvas;
use super::palette::{ACCENT, LEAF, PALE, TRUNK};
use super::{Look, Rng, Stage, hash};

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
    match look.stage {
        Stage::Sapling => sapling(&mut c, &mut rng, n, gy, cx),
        Stage::Stump => stump(&mut c, &mut rng, n, gy, cx),
        Stage::Log => felled(&mut c, &mut rng, n, gy),
        Stage::Grown => grown(&mut c, &mut rng, look, n, gy, cx, snowy),
    }
    if look.outline {
        c.outline();
    }
    c
}

fn grown(c: &mut Canvas, rng: &mut Rng, look: &Look, n: f32, gy: f32, cx: f32, snowy: bool) {
    match look.species {
        Species::Oak if n >= 96.0 => giant_oak(c, rng, n, gy, cx),
        Species::Oak => oak(c, rng, n, gy, cx),
        Species::Pine if n >= 192.0 => giant_pine(c, rng, n, gy, cx),
        Species::Pine => pine(c, rng, n, gy, cx, snowy),
        Species::Palm => palm(c, rng, n, gy, cx),
        Species::Birch if n >= 192.0 => giant_birch(c, rng, n, gy, cx),
        Species::Birch => birch(c, rng, n, gy, cx),
        Species::Willow => willow(c, rng, n, gy, cx),
        Species::Acacia => acacia(c, rng, n, gy, cx),
        Species::Dead => dead(c, rng, n, gy, cx),
        Species::Bush => bush(c, rng, n, gy, cx),
        Species::Cactus => cactus(c, rng, n, gy, cx),
    }
    if !matches!(
        look.species,
        Species::Dead | Species::Pine | Species::Palm | Species::Cactus
    ) {
        c.bloom(look.bloom, ACCENT, rng);
    }
    c.bark(look.seed ^ 0x5eed);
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

/// A full-grown oak for a world where a mouse is tiny: flared roots, a thick barked trunk, heavy limbs splaying into
/// a canopy made of several layers of leaf clusters.
fn giant_oak(c: &mut Canvas, rng: &mut Rng, n: f32, gy: f32, cx: f32) {
    // From 192 px up the oak is an ancient one: the trunk runs off the top of the sprite and the crown is cropped, so up close
    // it fills the view and from far away it still reads as huge.
    let big = n >= 192.0;
    let h = n * if big { rng.range(0.74, 0.82) } else { rng.range(0.44, 0.5) };
    let w = n * if big { rng.range(0.15, 0.18) } else { rng.range(0.1, 0.125) };
    let crown = gy - h - n * if big { 0.05 } else { 0.15 };
    c.trunk(cx, gy, cx, gy - h * 0.2, 0.0, w * 2.3, w * 1.35, TRUNK, false);
    c.trunk(cx, gy - h * 0.2, cx + rng.range(-0.02, 0.02) * n, gy - h, rng.range(-0.02, 0.02) * n, w * 1.35, w * 1.0, TRUNK, false);
    for side in [-1.0f32, 1.0] {
        for k in 0..3 {
            let reach = w * (0.9 + k as f32 * 0.6) + rng.range(0.0, w * 0.4);
            c.trunk(cx + side * w * 0.9, gy - 1.0, cx + side * (w + reach), gy + 1.0, 0.0, w * 0.5, w * 0.2, TRUNK, false);
        }
    }
    let fork = gy - h * 0.9;
    for (dx, up, wd) in [(-0.26f32, 0.16f32, 0.6f32), (0.25, 0.18, 0.6), (-0.07, 0.3, 0.5), (0.1, 0.32, 0.45)] {
        c.trunk(cx, fork, cx + dx * n, fork - up * n, rng.range(-0.02, 0.02) * n, w * wd * 1.1, w * wd * 0.5, TRUNK, false);
    }
    // Crown: separate clumps, each lit on its own, so the canopy has structure rather than one soft ball.
    let spread = if big { 0.5 } else { 0.3 };
    let clumps = if big { 9 } else { 6 };
    for i in 0..clumps {
        let t = i as f32 / (clumps - 1) as f32;
        let x = cx + (t - 0.5) * 2.0 * n * spread + rng.range(-0.03, 0.03) * n;
        let y = crown + (0.5 - (t - 0.5).abs()) * n * 0.1 + rng.range(-0.04, 0.06) * n;
        let (rx, ry) = (n * rng.range(0.14, 0.2), n * rng.range(0.1, 0.14));
        for k in 0..4 {
            let a = rng.range(0.0, 2.0 * PI);
            c.blob(x + a.cos() * rx * 0.5, y + a.sin() * ry * 0.5, rx * 0.55, ry * 0.6, LEAF);
            if k == 0 {
                c.blob(x, y, rx, ry, LEAF);
            }
        }
    }
    c.blob(cx - n * 0.02, crown - n * 0.1, n * 0.2, n * 0.1, LEAF);
    if big {
        // Details that only show up close: knot holes, moss on the lit side of the buttresses, hanging leaves under the crown.
        for _ in 0..3 {
            let (kx, ky) = (cx + rng.range(-0.6, 0.6) * w, gy - rng.range(0.15, 0.6) * h);
            c.ellipse(kx, ky, w * 0.14, w * 0.2, TRUNK);
            c.ellipse(kx + 1.0, ky + 1.0, w * 0.09, w * 0.14, TRUNK + 2);
        }
        for _ in 0..40 {
            let x = cx - w * rng.range(0.2, 1.4);
            let y = gy - rng.range(0.0, 0.3) * h;
            if (TRUNK..=TRUNK + 2).contains(&c.get(x.round() as i32, y.round() as i32)) {
                c.set(x.round() as i32, y.round() as i32, LEAF + 1);
                c.set(x.round() as i32, y.round() as i32 + 1, LEAF);
            }
        }
    }
}

/// An old pine: a trunk wider than a mouse's whole house that runs off the top, with drooping tiers of needles
/// that overlap in ragged layers.
fn giant_pine(c: &mut Canvas, rng: &mut Rng, n: f32, gy: f32, cx: f32) {
    let w = n * rng.range(0.11, 0.14);
    c.trunk(cx, gy, cx, gy - n * 0.2, 0.0, w * 2.1, w * 1.3, TRUNK, false);
    c.trunk(cx, gy - n * 0.2, cx + rng.range(-0.02, 0.02) * n, -4.0, rng.range(-0.02, 0.02) * n, w * 1.3, w * 0.8, TRUNK, false);
    for side in [-1.0f32, 1.0] {
        for k in 0..3 {
            let reach = w * (0.8 + k as f32 * 0.5) + rng.range(0.0, w * 0.4);
            c.trunk(cx + side * w * 0.9, gy - 1.0, cx + side * (w + reach), gy + 1.0, 0.0, w * 0.45, w * 0.18, TRUNK, false);
        }
    }
    let tiers = 11;
    for t in 0..tiers {
        let f = t as f32 / (tiers - 1) as f32;
        let y = n * 0.03 + f * n * 0.68 + rng.range(-0.015, 0.015) * n;
        let hw = n * (0.12 + 0.3 * f) * rng.range(0.85, 1.1);
        for side in [-1.0f32, 1.0] {
            let reach = hw * rng.range(0.85, 1.1);
            for k in 0..7 {
                let u = (k + 1) as f32 / 7.0;
                let bx = cx + side * (w * 0.6 + (reach - w * 0.6) * u);
                let by = y + u * n * 0.1 + rng.range(-0.015, 0.02) * n;
                let r = n * (0.085 - 0.04 * u) * rng.range(0.75, 1.2);
                c.blob(bx, by, r, r * 0.8, LEAF);
            }
        }
        c.blob(cx, y + n * 0.01, w * 1.3, n * 0.035, LEAF);
    }
}

/// An old birch: a thick pale trunk with black peeling marks and horizontal scars, a few heavy limbs, and a crown of clumps.
fn giant_birch(c: &mut Canvas, rng: &mut Rng, n: f32, gy: f32, cx: f32) {
    let w = n * rng.range(0.12, 0.15);
    let lean = rng.range(-0.02, 0.02) * n;
    c.trunk(cx, gy, cx, gy - n * 0.15, 0.0, w * 1.9, w * 1.25, PALE, false);
    c.trunk(cx, gy - n * 0.15, cx + lean, gy - n * 0.7, rng.range(-0.02, 0.02) * n, w * 1.25, w * 0.95, PALE, false);
    let mut y = gy - 2.0;
    while y > gy - n * 0.7 {
        let half = w * (1.0 - 0.3 * (gy - y) / (n * 0.7)) * 0.95;
        let x0 = cx + lean * (gy - y) / (n * 0.7) - half + rng.range(0.0, half);
        let run = rng.range(0.25, 0.9) * half;
        for dx in 0..run.round() as i32 {
            c.set(x0.round() as i32 + dx, y.round() as i32, TRUNK);
            if rng.chance(0.5) {
                c.set(x0.round() as i32 + dx, y.round() as i32 + 1, TRUNK);
            }
        }
        y -= rng.range(2.0, 5.0);
    }
    for side in [-1.0f32, 1.0] {
        c.trunk(cx + side * w * 0.9, gy - 1.0, cx + side * w * 2.0, gy + 1.0, 0.0, w * 0.4, w * 0.15, PALE, false);
    }
    let fork = gy - n * 0.66;
    for (dx, up) in [(-0.2f32, 0.1f32), (0.18, 0.12), (-0.04, 0.14), (0.1, 0.08)] {
        c.trunk(cx + lean, fork, cx + lean + dx * n, fork - up * n, rng.range(-0.02, 0.02) * n, w * 0.5, w * 0.25, PALE, false);
    }
    for i in 0..8 {
        let t = i as f32 / 7.0;
        let x = cx + (t - 0.5) * 2.0 * n * 0.42 + rng.range(-0.03, 0.03) * n;
        let y = n * (0.14 + (t - 0.5).abs() * 0.16) + rng.range(-0.04, 0.05) * n;
        let (rx, ry) = (n * rng.range(0.12, 0.17), n * rng.range(0.09, 0.14));
        for _ in 0..3 {
            let a = rng.range(0.0, 2.0 * PI);
            c.blob(x + a.cos() * rx * 0.5, y + a.sin() * ry * 0.5, rx * 0.55, ry * 0.6, LEAF);
        }
        c.blob(x, y, rx, ry, LEAF);
    }
}

/// A sapling: a thin trunk, a couple of twigs and a small tuft of leaves. Small enough for a mouse to fell.
fn sapling(c: &mut Canvas, rng: &mut Rng, n: f32, gy: f32, cx: f32) {
    let h = n * rng.range(0.55, 0.65);
    let lean = rng.range(-0.06, 0.06) * n;
    c.trunk(cx, gy, cx + lean, gy - h, rng.range(-0.03, 0.03) * n, (n * 0.07).max(2.0), (n * 0.035).max(1.0), TRUNK, false);
    let top = (cx + lean, gy - h);
    for side in [-1.0f32, 1.0] {
        let y = gy - h * rng.range(0.4, 0.7);
        let x = cx + lean * (gy - y) / h;
        let (ex, ey) = (x + side * n * rng.range(0.12, 0.2), y - n * rng.range(0.06, 0.12));
        c.line(x.round() as i32, y.round() as i32, ex.round() as i32, ey.round() as i32, TRUNK + 1);
        c.blob(ex, ey - n * 0.03, n * 0.1, n * 0.08, LEAF);
    }
    c.blob(top.0, top.1 - n * 0.02, n * 0.15, n * 0.12, LEAF);
}

/// What is left after the cut: a wide stump with a pale cut face and growth rings, flared roots and wood chips.
fn stump(c: &mut Canvas, rng: &mut Rng, n: f32, gy: f32, cx: f32) {
    let w = n * rng.range(0.3, 0.36);
    let h = n * rng.range(0.16, 0.22);
    c.trunk(cx, gy, cx, gy - h, 0.0, w * 1.45, w, TRUNK, false);
    for side in [-1.0f32, 1.0] {
        c.trunk(cx + side * w * 0.5, gy - 1.0, cx + side * w * 0.95, gy + 1.0, 0.0, w * 0.3, w * 0.12, TRUNK, false);
    }
    c.bark(0x57a4);
    let (fx, fy, rx, ry) = (cx, gy - h, w * 0.5, w * 0.2);
    c.ellipse(fx, fy, rx, ry, PALE + 1);
    for (i, k) in [0.8f32, 0.6, 0.42, 0.24].iter().enumerate() {
        let slot = if i % 2 == 0 { PALE } else { PALE + 2 };
        for a in 0..40 {
            let t = a as f32 / 40.0 * 2.0 * PI;
            c.set((fx + t.cos() * rx * k).round() as i32, (fy + t.sin() * ry * k).round() as i32, slot);
        }
    }
    c.set(fx.round() as i32, fy.round() as i32, PALE);
    for _ in 0..(3 + n as usize / 16) {
        let x = cx + rng.range(-1.2, 1.2) * w;
        c.set(x.round() as i32, (gy + rng.range(0.0, 1.0)).round() as i32, if rng.chance(0.5) { PALE + 2 } else { TRUNK + 2 });
    }
}

/// The felled trunk lying on its side: a barked cylinder, a cut face at one end, stubs where the branches were.
fn felled(c: &mut Canvas, rng: &mut Rng, n: f32, gy: f32) {
    let r = n * rng.range(0.13, 0.16);
    let (x0, x1) = (n * 0.08, n * 0.9);
    let cy = gy - r;
    for y in (cy - r).round() as i32..=(cy + r).round() as i32 {
        let t = (y as f32 + 0.5 - cy) / r;
        let half = r * (1.0 - t * t).sqrt().max(0.3);
        let _ = half;
        let slot = if t < -0.35 { TRUNK + 2 } else if t < 0.3 { TRUNK + 1 } else { TRUNK };
        for x in x0.round() as i32..=x1.round() as i32 {
            c.set(x, y, slot);
        }
    }
    for y in (cy - r).round() as i32..=(cy + r).round() as i32 {
        for x in x0.round() as i32..=x1.round() as i32 {
            let s = c.get(x, y);
            if hash(x / 3, y, 0x109) < 0.2 && s > TRUNK {
                c.set(x, y, s - 1);
            } else if hash(x, y, 0x10a) < 0.03 && s < TRUNK + 2 {
                c.set(x, y, s + 1);
            }
        }
    }
    let fx = x1;
    c.ellipse(fx, cy, r * 0.32, r, PALE + 1);
    for (i, k) in [0.85f32, 0.62, 0.4].iter().enumerate() {
        let slot = if i % 2 == 0 { PALE } else { PALE + 2 };
        for a in 0..36 {
            let t = a as f32 / 36.0 * 2.0 * PI;
            c.set((fx + t.cos() * r * 0.32 * k).round() as i32, (cy + t.sin() * r * k).round() as i32, slot);
        }
    }
    for _ in 0..3 {
        let sx = rng.range(x0 + r, x1 - r * 2.0);
        c.trunk(sx, cy - r + 1.0, sx + rng.range(-1.5, 1.5), cy - r - n * 0.06, 0.0, (n * 0.04).max(2.0), (n * 0.025).max(1.0), TRUNK, false);
    }
}
