use serde_json::json;

use super::canvas::Canvas;
use super::palette::{Palette, SHADOW, SLOTS};
use super::species::{Species, paint};
use super::{Look, Rng, hash};

/// What sits behind the tree.
#[derive(Clone, Copy, Debug)]
pub enum Bg {
    None,
    Sky,
    Color([u8; 3]),
}

impl Bg {
    /// `none`, `sky`, or six hex digits with or without a leading `#`.
    pub fn parse(s: &str) -> Bg {
        let s = s.trim().trim_start_matches('#');
        match s {
            "sky" => Bg::Sky,
            _ if s.len() == 6 && s.chars().all(|c| c.is_ascii_hexdigit()) => {
                let v = u32::from_str_radix(s, 16).unwrap_or(0);
                Bg::Color([(v >> 16) as u8, (v >> 8) as u8, v as u8])
            }
            _ => Bg::None,
        }
    }
}

struct Image {
    w: usize,
    h: usize,
    data: Vec<u8>,
}

impl Image {
    fn new(w: usize, h: usize) -> Self {
        Image {
            w,
            h,
            data: vec![0; w * h * 4],
        }
    }

    fn over(&mut self, x: i32, y: i32, c: [u8; 4]) {
        if x < 0 || y < 0 || x as usize >= self.w || y as usize >= self.h || c[3] == 0 {
            return;
        }
        let i = (y as usize * self.w + x as usize) * 4;
        let a = c[3] as u32;
        let da = self.data[i + 3] as u32;
        if a == 255 || da == 0 {
            self.data[i..i + 4].copy_from_slice(&c);
            return;
        }
        let out_a = a + da * (255 - a) / 255;
        for k in 0..3 {
            let s = c[k] as u32 * a;
            let d = self.data[i + k] as u32 * da * (255 - a) / 255;
            self.data[i + k] = ((s + d) / out_a.max(1)) as u8;
        }
        self.data[i + 3] = out_a as u8;
    }

    fn fill_bg(&mut self, pal: &Palette, bg: Bg, horizon: usize) {
        match bg {
            Bg::None => {}
            Bg::Color(c) => {
                for px in self.data.as_chunks_mut::<4>().0.iter_mut().map(|p| &mut p[..]) {
                    px.copy_from_slice(&[c[0], c[1], c[2], 255]);
                }
            }
            Bg::Sky => {
                for y in 0..self.h {
                    for x in 0..self.w {
                        let colour = if y >= horizon {
                            let stripe = (y - horizon) % 5 == 4 && hash(x as i32, y as i32, 3) < 0.7;
                            let speck = hash(x as i32, y as i32, 11) < 0.04;
                            let g = pal.ground;
                            if stripe || speck { mix(g, pal.outline, 0.14) } else { g }
                        } else {
                            let t = y as f32 / horizon.max(1) as f32;
                            let thr = BAYER4[y & 3][x & 3] / 16.0 * 0.5 + 0.25;
                            let band = ((t * 4.0).floor() / 4.0 + 0.125).clamp(0.0, 1.0);
                            if band + (t - band) * 0.5 > thr {
                                pal.sky[1]
                            } else {
                                pal.sky[0]
                            }
                        };
                        self.over(x as i32, y as i32, [colour[0], colour[1], colour[2], 255]);
                    }
                }
            }
        }
    }

    fn scaled(&self, k: usize) -> Image {
        if k <= 1 {
            return Image {
                w: self.w,
                h: self.h,
                data: self.data.clone(),
            };
        }
        let mut out = Image::new(self.w * k, self.h * k);
        for y in 0..self.h {
            for x in 0..self.w {
                let px = &self.data[(y * self.w + x) * 4..][..4];
                for dy in 0..k {
                    let row = ((y * k + dy) * out.w + x * k) * 4;
                    for dx in 0..k {
                        out.data[row + dx * 4..row + dx * 4 + 4].copy_from_slice(px);
                    }
                }
            }
        }
        out
    }

    fn png(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.data.len() / 8);
        {
            let mut enc = png::Encoder::new(&mut out, self.w as u32, self.h as u32);
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            enc.set_compression(png::Compression::Fast);
            if let Ok(mut writer) = enc.write_header() {
                let _ = writer.write_image_data(&self.data);
            }
        }
        out
    }
}

const BAYER4: [[f32; 4]; 4] = [
    [0.0, 8.0, 2.0, 10.0],
    [12.0, 4.0, 14.0, 6.0],
    [3.0, 11.0, 1.0, 9.0],
    [15.0, 7.0, 13.0, 5.0],
];

fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    [0, 1, 2].map(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round() as u8)
}

fn ground_row(n: i32) -> i32 {
    (n as f32 * 0.92).floor() as i32
}

/// Draw the canvas into the image at (ox, oy). `haze` pulls colours toward a distance colour.
fn stamp(img: &mut Image, c: &Canvas, pal: &Palette, ox: i32, oy: i32, shadow: bool, haze: Option<([u8; 3], f32)>) {
    let n = c.n;
    let gy = ground_row(n);
    let (rx, ry) = (n as f32 * 0.3, (n as f32 * 0.04).max(1.0));
    for y in 0..n {
        for x in 0..n {
            let mut slot = c.get(x, y);
            if slot == 0 && shadow {
                let (dx, dy) = ((x as f32 + 0.5 - n as f32 / 2.0) / rx, (y - gy) as f32 / ry);
                if dx * dx + dy * dy <= 1.0 && y >= gy {
                    slot = SHADOW;
                }
            }
            if slot == 0 {
                continue;
            }
            let mut rgba = pal.rgba(slot);
            if let Some((to, t)) = haze {
                let m = mix([rgba[0], rgba[1], rgba[2]], to, t);
                rgba = [m[0], m[1], m[2], rgba[3]];
            }
            img.over(ox + x, oy + y, rgba);
        }
    }
}

fn look_for(base: &Look, species: Species, seed: u64, size: u32) -> Look {
    Look {
        species,
        seed,
        size,
        ..base.clone()
    }
}

pub fn tree_png(look: &Look, pal: &Palette, scale: u32, bg: Bg) -> Vec<u8> {
    let c = paint(look, pal.snowy);
    let n = c.n as usize;
    let mut img = Image::new(n, n);
    img.fill_bg(pal, bg, ground_row(c.n) as usize);
    stamp(&mut img, &c, pal, 0, 0, look.shadow, None);
    img.scaled(scale as usize).png()
}

pub fn tree_svg(look: &Look, pal: &Palette, scale: u32) -> String {
    let c = paint(look, pal.snowy);
    let n = c.n;
    let gy = ground_row(n);
    let (rx, ry) = (n as f32 * 0.3, (n as f32 * 0.04).max(1.0));
    let mut paths: Vec<String> = vec![String::new(); SLOTS];
    for y in 0..n {
        let mut x = 0;
        while x < n {
            let mut slot = c.get(x, y);
            if slot == 0 && look.shadow {
                let (dx, dy) = ((x as f32 + 0.5 - n as f32 / 2.0) / rx, (y - gy) as f32 / ry);
                if dx * dx + dy * dy <= 1.0 && y >= gy {
                    slot = SHADOW;
                }
            }
            if slot == 0 {
                x += 1;
                continue;
            }
            let start = x;
            while x < n {
                let mut s = c.get(x, y);
                if s == 0 && look.shadow {
                    let (dx, dy) = ((x as f32 + 0.5 - n as f32 / 2.0) / rx, (y - gy) as f32 / ry);
                    if dx * dx + dy * dy <= 1.0 && y >= gy {
                        s = SHADOW;
                    }
                }
                if s != slot {
                    break;
                }
                x += 1;
            }
            paths[slot as usize].push_str(&format!("M{start} {y}h{}v1h-{}z", x - start, x - start));
        }
    }
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {n} {n}\" width=\"{}\" height=\"{}\" shape-rendering=\"crispEdges\">",
        n as u32 * scale,
        n as u32 * scale
    );
    for (slot, d) in paths.iter().enumerate() {
        if d.is_empty() {
            continue;
        }
        let opacity = if slot as u8 == SHADOW {
            " fill-opacity=\"0.31\""
        } else {
            ""
        };
        svg.push_str(&format!("<path fill=\"{}\"{opacity} d=\"{d}\"/>", pal.hex(slot as u8)));
    }
    svg.push_str("</svg>");
    svg
}

/// Rows as hex digits (0 is empty, d is the shadow slot) with the palette beside them,
/// so a game can load the tree without decoding an image.
pub fn tree_json(look: &Look, pal: &Palette) -> String {
    let c = paint(look, pal.snowy);
    let rows: Vec<String> = (0..c.n)
        .map(|y| {
            (0..c.n)
                .map(|x| char::from_digit(c.get(x, y) as u32, 16).unwrap_or('0'))
                .collect()
        })
        .collect();
    let colours: Vec<String> = (0..SLOTS as u8).map(|s| pal.hex(s)).collect();
    json!({
        "species": look.species.id(),
        "seed": look.seed,
        "size": c.n,
        "palette": pal.id,
        "slots": colours,
        "ground_row": ground_row(c.n),
        "rows": rows,
    })
    .to_string()
}

/// A grid of trees: one column per species and one row per variant, or all variants of one species.
pub fn sheet(species: &[Species], base: &Look, pal: &Palette, cols: u32, rows: u32, scale: u32, bg: Bg) -> Vec<u8> {
    let n = base.size as usize;
    let tile = n + 2;
    let cols = if species.len() > 1 {
        species.len()
    } else {
        cols.clamp(1, 20) as usize
    };
    let rows = rows.clamp(1, 12) as usize;
    let mut img = Image::new(cols * tile, rows * tile);
    img.fill_bg(pal, bg, usize::MAX);
    for r in 0..rows {
        for col in 0..cols {
            let sp = if species.len() > 1 { species[col] } else { species[0] };
            let seed = base.seed.wrapping_add((r * cols + col) as u64 * 7919 + r as u64);
            let look = look_for(
                base,
                sp,
                if species.len() > 1 {
                    base.seed + r as u64 * 7919
                } else {
                    seed
                },
                base.size,
            );
            let c = paint(&look, pal.snowy);
            stamp(
                &mut img,
                &c,
                pal,
                (col * tile + 1) as i32,
                (r * tile + 1) as i32,
                base.shadow,
                None,
            );
        }
    }
    img.scaled(scale as usize).png()
}

/// A wide scene: sky, ground and three depths of trees drawn with the same generator.
#[allow(clippy::too_many_arguments)]
pub fn forest(species: &[Species], base: &Look, pal: &Palette, w: u32, h: u32, scale: u32, bare_sky: bool) -> Vec<u8> {
    let (w, h) = (w as usize, h as usize);
    let horizon = h * 11 / 20;
    let mut img = Image::new(w, h);
    img.fill_bg(pal, Bg::Sky, horizon);
    let _ = bare_sky;
    let mut rng = Rng::new(base.seed ^ 0xF0_4E57);
    // (tree size, ground line below the horizon, spacing in cells, haze)
    let layers: [(u32, usize, usize, f32); 3] = [
        (24, 2, 13, 0.5),
        (32, (h - horizon) * 3 / 8, 24, 0.22),
        (40, (h - horizon) * 3 / 4, 30, 0.0),
    ];
    for (li, (size, drop, spacing, haze)) in layers.iter().enumerate() {
        let count = (w / spacing).max(2);
        let base_y = (horizon + drop).min(h - 2) as i32;
        let haze = if *haze > 0.0 { Some((pal.sky[1], *haze)) } else { None };
        for i in 0..count {
            let x = ((i as f32 + rng.range(0.1, 0.9)) * w as f32 / count as f32) as i32;
            let sp = rng.pick(species);
            let seed = base.seed.wrapping_mul(131).wrapping_add((li * 100 + i) as u64);
            let look = look_for(base, sp, seed, *size);
            let c = paint(&look, pal.snowy);
            let oy = base_y - ground_row(c.n);
            stamp(&mut img, &c, pal, x - c.n / 2, oy, base.shadow, haze);
        }
    }
    img.scaled(scale as usize).png()
}
