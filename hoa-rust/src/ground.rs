//! Paints a stage's ground from its terrain letters (assets/stages/FORMAT.md):
//! soft wavy edges, shores and foam, road borders, rock faces and bridges.
//! No graphics calls here, only numbers in and a picture out.

use crate::map::*;
use crate::rng::Rng;
use crate::stages::{StageMap, Theme};
use macroquad::prelude::{Image, ImageFormat, Vec2, vec2};

/// Size of the painted picture. It is drawn at 800 x 640.
pub const W: usize = 1120;
pub const H: usize = 896;

type Rgb = [f32; 3];

const fn hex(c: u32) -> Rgb {
    [(c >> 16 & 255) as f32 / 255.0, (c >> 8 & 255) as f32 / 255.0, (c & 255) as f32 / 255.0]
}

fn mix(a: Rgb, b: Rgb, k: f32) -> Rgb {
    let k = k.clamp(0.0, 1.0);
    [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k]
}

fn lit(c: Rgb, k: f32) -> Rgb {
    [c[0] * k, c[1] * k, c[2] * k]
}

/// 0 below `a`, 1 above `b`, smooth between.
fn ramp(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

struct Palette {
    ground: [Rgb; 3],
    /// Under woods and stones, and along the borders of the map.
    under: Rgb,
    dark: [Rgb; 2],
    path: [Rgb; 3],
    /// The band of ground along a road.
    verge: Rgb,
    shore: [Rgb; 2],
    /// Deep, middle, shallow, foam.
    water: [Rgb; 4],
    /// Rim outside, deep, middle, shine.
    pool: [Rgb; 4],
    /// Top, top in the light, face, dark of the face.
    rock: [Rgb; 4],
    plank: [Rgb; 2],
    /// Small strokes on the ground: grass, dry grass, moss.
    tuft: [Rgb; 2],
    /// Pebbles, bones, crystal dust.
    bit: Rgb,
}

const SLIME: Palette = Palette {
    ground: [hex(0x5fa52f), hex(0x6fb435), hex(0x82c243)],
    under: hex(0x3c7a30),
    dark: [hex(0x56702c), hex(0x687433)],
    path: [hex(0xc9b26a), hex(0xeddc98), hex(0xfaf0b8)],
    verge: hex(0x4b9428),
    shore: [hex(0xc8ae6c), hex(0xf0dfa2)],
    water: [hex(0x3f7ccb), hex(0x4c90dc), hex(0x6fb4ea), hex(0xe4f6ff)],
    pool: [hex(0x35591c), hex(0x6cbc22), hex(0x9cdc3a), hex(0xf4ffb8)],
    rock: [hex(0x7d8f63), hex(0x9bab78), hex(0x7b7a74), hex(0x4b4a4c)],
    plank: [hex(0xa9743f), hex(0x5e3b1e)],
    tuft: [hex(0xc3dc62), hex(0x4f9a2a)],
    bit: hex(0xf6f1c4),
};

const SKULL: Palette = Palette {
    ground: [hex(0x6b7355), hex(0x7b8463), hex(0x8b9371)],
    under: hex(0x474e3f),
    dark: [hex(0x5f5b4c), hex(0x716c5a)],
    path: [hex(0x77725a), hex(0xa39e86), hex(0xb8b39b)],
    verge: hex(0x585e45),
    shore: [hex(0x5a5642), hex(0x7d775b)],
    water: [hex(0x2d4a50), hex(0x3a5f62), hex(0x54807b), hex(0xb9d6c6)],
    pool: [hex(0x3d3a33), hex(0x16141a), hex(0x26222d), hex(0x7b7390)],
    rock: [hex(0x83858a), hex(0x9da0a3), hex(0x64666d), hex(0x393a42)],
    plank: [hex(0x7d6a52), hex(0x3d3227)],
    tuft: [hex(0xa9a872), hex(0x565c40)],
    bit: hex(0xded8c0),
};

const BEHOLDER: Palette = Palette {
    ground: [hex(0x6b5694), hex(0x7a64a6), hex(0x8b75b8)],
    under: hex(0x45346b),
    dark: [hex(0x523f7e), hex(0x5d4585)],
    path: [hex(0x8f84ab), hex(0xbab1d0), hex(0xd3cce4)],
    verge: hex(0x5a4685),
    shore: [hex(0x54428a), hex(0x9a86d2)],
    water: [hex(0x1f8fae), hex(0x35b5cd), hex(0x7be3e6), hex(0xecffff)],
    pool: [hex(0x3b2a63), hex(0x120b2b), hex(0x2a1757), hex(0xe58cff)],
    rock: [hex(0x6a559e), hex(0x8d78c4), hex(0x4d3a7e), hex(0x281c4a)],
    plank: [hex(0x8d6f9e), hex(0x43305c)],
    tuft: [hex(0xc7a6ee), hex(0x4f3b7d)],
    bit: hex(0xa9f0f2),
};

// ------------------------------------------------------------- textures

/// The detail of a painted texture, around 1, repeating (see
/// tools/import_themes.py). Empty: no texture for that material.
struct Tile {
    w: usize,
    h: usize,
    px: Vec<Rgb>,
}

impl Tile {
    fn new(png: &[u8]) -> Tile {
        let img = Image::from_file_with_format(png, Some(ImageFormat::Png)).unwrap_or_else(|_| Image::empty());
        let px = img.bytes.chunks_exact(4).map(|c| [c[0] as f32 / 128.0, c[1] as f32 / 128.0, c[2] as f32 / 128.0]).collect();
        Tile { w: img.width as usize, h: img.height as usize, px }
    }

    /// `c` with the detail at pixel (x, y) of the picture being painted.
    fn on(&self, c: Rgb, x: usize, y: usize) -> Rgb {
        if self.px.is_empty() {
            return c;
        }
        let t = self.px[(y % self.h) * self.w + x % self.w];
        [c[0] * t[0], c[1] * t[1], c[2] * t[2]]
    }
}

struct Tiles {
    ground: Tile,
    dark: Tile,
    path: Tile,
    water: Tile,
    pool: Tile,
}

impl Tiles {
    fn of(theme: Theme) -> Tiles {
        macro_rules! t {
            ($name:literal) => {
                Tile::new(include_bytes!(concat!("../assets/ground/", $name, ".png")))
            };
        }
        let none = || Tile { w: 0, h: 0, px: Vec::new() };
        match theme {
            Theme::Slime => {
                Tiles { ground: t!("slime_ground"), dark: t!("slime_dark"), path: t!("slime_path"), water: none(), pool: t!("slime_pool") }
            }
            Theme::Skull => {
                Tiles { ground: t!("skull_ground"), dark: t!("skull_dark"), path: t!("skull_path"), water: t!("skull_water"), pool: none() }
            }
            Theme::Beholder => Tiles {
                ground: t!("beholder_ground"),
                dark: t!("beholder_dark"),
                path: t!("beholder_path"),
                water: t!("beholder_water"),
                pool: none(),
            },
        }
    }
}

// ---------------------------------------------------------------- noise

/// Smooth noise around 0, about -1 to 1, repeating every 256 steps.
struct Noise(Vec<f32>);

impl Noise {
    const N: usize = 256;

    fn new(seed: u64) -> Noise {
        let mut rng = Rng::new(seed);
        let mut out = vec![0.0; Self::N * Self::N];
        for (cells, amp) in [(8usize, 0.9f32), (16, 0.55), (32, 0.32), (64, 0.18)] {
            let knots: Vec<f32> = (0..cells * cells).map(|_| rng.range(-1.0, 1.0)).collect();
            let step = Self::N / cells;
            for y in 0..Self::N {
                for x in 0..Self::N {
                    let (i, j) = (x / step, y / step);
                    let f = |v: usize| ramp(0.0, 1.0, (v % step) as f32 / step as f32);
                    let at = |i: usize, j: usize| knots[(j % cells) * cells + i % cells];
                    let top = at(i, j) + (at(i + 1, j) - at(i, j)) * f(x);
                    let low = at(i, j + 1) + (at(i + 1, j + 1) - at(i, j + 1)) * f(x);
                    out[y * Self::N + x] += (top + (low - top) * f(y)) * amp;
                }
            }
        }
        Noise(out)
    }

    fn at(&self, x: f32, y: f32) -> f32 {
        let (fx, fy) = (x.floor(), y.floor());
        let (kx, ky) = (x - fx, y - fy);
        let m = Self::N as i32 - 1;
        let (x0, y0) = ((fx as i32 & m) as usize, (fy as i32 & m) as usize);
        let (x1, y1) = ((x0 + 1) & m as usize, (y0 + 1) & m as usize);
        let v = |x: usize, y: usize| self.0[y * Self::N + x];
        let top = v(x0, y0) + (v(x1, y0) - v(x0, y0)) * kx;
        let low = v(x0, y1) + (v(x1, y1) - v(x0, y1)) * kx;
        top + (low - top) * ky
    }
}

// ------------------------------------------------- distance to an edge

/// How far a point is inside an area made of cells (below 0: outside), in
/// game pixels, up to `FAR`, with the corners of the cells rounded off.
struct Edge {
    v: Vec<f32>,
    any: bool,
}

const STEP: f32 = 4.0;
const EW: usize = 200;
const EH: usize = 160;
const FAR: f32 = 48.0;

impl Edge {
    fn new(inside: impl Fn(i32, i32) -> bool) -> Edge {
        let cells: Vec<bool> = (0..GW * GH).map(|i| inside((i % GW) as i32, (i / GW) as i32)).collect();
        let any = cells.iter().any(|c| *c);
        let mut v = vec![-FAR; EW * EH];
        if !any {
            return Edge { v, any };
        }
        let reach = (FAR / CELL) as i32;
        for y in 0..EH {
            for x in 0..EW {
                let p = vec2((x as f32 + 0.5) * STEP, (y as f32 + 0.5) * STEP);
                let (cx, cy) = Grid::cell_of(p);
                let me = cells[Grid::idx(cx, cy)];
                let mut best = FAR;
                for ny in (cy - reach).max(0)..=(cy + reach).min(GH as i32 - 1) {
                    for nx in (cx - reach).max(0)..=(cx + reach).min(GW as i32 - 1) {
                        if cells[Grid::idx(nx, ny)] != me {
                            let (x0, y0) = (nx as f32 * CELL, ny as f32 * CELL);
                            let dx = (x0 - p.x).max(p.x - x0 - CELL).max(0.0);
                            let dy = (y0 - p.y).max(p.y - y0 - CELL).max(0.0);
                            best = best.min(dx.hypot(dy));
                        }
                    }
                }
                v[y * EW + x] = if me { best } else { -best };
            }
        }
        for _ in 0..2 {
            blur(&mut v, 2);
        }
        Edge { v, any }
    }

    fn at(&self, p: Vec2) -> f32 {
        if !self.any {
            return -FAR;
        }
        let x = (p.x / STEP - 0.5).clamp(0.0, EW as f32 - 1.001);
        let y = (p.y / STEP - 0.5).clamp(0.0, EH as f32 - 1.001);
        let (i, j) = (x as usize, y as usize);
        let (kx, ky) = (x - i as f32, y - j as f32);
        let v = |i: usize, j: usize| self.v[j * EW + i];
        let top = v(i, j) + (v(i + 1, j) - v(i, j)) * kx;
        let low = v(i, j + 1) + (v(i + 1, j + 1) - v(i, j + 1)) * kx;
        top + (low - top) * ky
    }
}

fn blur(v: &mut Vec<f32>, r: i32) {
    for (dx, dy) in [(1, 0), (0, 1)] {
        let old = v.clone();
        for y in 0..EH as i32 {
            for x in 0..EW as i32 {
                let mut sum = 0.0;
                for k in -r..=r {
                    let i = (x + dx * k).clamp(0, EW as i32 - 1) as usize;
                    let j = (y + dy * k).clamp(0, EH as i32 - 1) as usize;
                    sum += old[j * EW + i];
                }
                v[y as usize * EW + x as usize] = sum / (2 * r + 1) as f32;
            }
        }
    }
}

/// For a ford or bridge cell: the liquid it crosses, the closest one.
fn crossed(map: &StageMap, cx: i32, cy: i32) -> u8 {
    for r in 1..12 {
        for (dx, dy) in [(r, 0), (-r, 0), (0, r), (0, -r)] {
            let l = map.letter(cx + dx, cy + dy);
            if l == b'w' || l == b'o' {
                return l;
            }
        }
    }
    b'w'
}

/// Bridges as cell rectangles: x, y, width, height, and whether you walk them
/// left to right.
fn bridges(map: &StageMap) -> Vec<(i32, i32, i32, i32, bool)> {
    let mut seen = vec![false; GW * GH];
    let mut out = Vec::new();
    for i in 0..GW * GH {
        if map.terrain[i] != b'b' || seen[i] {
            continue;
        }
        let (mut x0, mut y0, mut x1, mut y1) = (GW as i32, GH as i32, 0, 0);
        let mut todo = vec![i];
        seen[i] = true;
        while let Some(k) = todo.pop() {
            let (cx, cy) = ((k % GW) as i32, (k / GW) as i32);
            (x0, y0, x1, y1) = (x0.min(cx), y0.min(cy), x1.max(cx), y1.max(cy));
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                if Grid::in_bounds(cx + dx, cy + dy) {
                    let n = Grid::idx(cx + dx, cy + dy);
                    if map.terrain[n] == b'b' && !seen[n] {
                        seen[n] = true;
                        todo.push(n);
                    }
                }
            }
        }
        // It runs across the liquid: count which sides are wet.
        let wet = |cx: i32, cy: i32| matches!(map.letter(cx, cy), b'w' | b'o' | b'c') as i32;
        let rows: i32 = (x0..=x1).map(|x| wet(x, y0 - 1) + wet(x, y1 + 1)).sum();
        let cols: i32 = (y0..=y1).map(|y| wet(x0 - 1, y) + wet(x1 + 1, y)).sum();
        out.push((x0, y0, x1 - x0 + 1, y1 - y0 + 1, rows * (y1 - y0 + 1) >= cols * (x1 - x0 + 1)));
    }
    out
}

// --------------------------------------------------------------- painting

struct Picture {
    px: Vec<Rgb>,
}

impl Picture {
    /// A soft-ended stroke, in game pixels.
    fn stroke(&mut self, a: Vec2, b: Vec2, width: f32, c: Rgb, alpha: f32) {
        let k = W as f32 / VIEW_W;
        let (a, b, r) = (a * k, b * k, width * k / 2.0);
        let (x0, x1) = ((a.x.min(b.x) - r - 1.0).max(0.0) as usize, ((a.x.max(b.x) + r + 2.0).max(0.0) as usize).min(W));
        let (y0, y1) = ((a.y.min(b.y) - r - 1.0).max(0.0) as usize, ((a.y.max(b.y) + r + 2.0).max(0.0) as usize).min(H));
        let d = b - a;
        for y in y0..y1 {
            for x in x0..x1 {
                let p = vec2(x as f32 + 0.5, y as f32 + 0.5);
                let t = ((p - a).dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0);
                let cover = (r + 0.5 - p.distance(a + d * t)).clamp(0.0, 1.0);
                if cover > 0.0 {
                    let q = &mut self.px[y * W + x];
                    *q = mix(*q, c, cover * alpha);
                }
            }
        }
    }
}

/// Paints the whole ground, RGBA.
pub fn paint(map: &StageMap) -> Vec<u8> {
    let theme = map.theme;
    let pal = match theme {
        Theme::Slime => &SLIME,
        Theme::Skull => &SKULL,
        Theme::Beholder => &BEHOLDER,
    };
    let seed = map.id.bytes().fold(7u64, |s, b| s.wrapping_mul(31).wrapping_add(b as u64));
    let (n1, n2) = (Noise::new(seed), Noise::new(seed ^ 0xBEEF));
    let tiles = Tiles::of(theme);

    let liquid = |cx: i32, cy: i32, want: u8| match map.letter(cx, cy) {
        l @ (b'w' | b'o') => l == want,
        b'f' | b'b' => crossed(map, cx, cy) == want,
        _ => false,
    };
    let is = |l: u8| Edge::new(move |cx, cy| map.letter(cx, cy) == l);
    let water = Edge::new(|cx, cy| liquid(cx, cy, b'w'));
    let pool = Edge::new(|cx, cy| liquid(cx, cy, b'o'));
    let (ford, path, dark, rock) = (is(b'f'), is(b'p'), is(b'd'), is(b'c'));
    let woods_grid = Grid::new(&map.obstacles.iter().filter(|o| o.kind == ObstacleKind::Prop).copied().collect::<Vec<_>>());
    let woods = Edge::new(|cx, cy| woods_grid.is_blocked(cx, cy));

    let mut pic = Picture { px: vec![[0.0; 3]; W * H] };
    let scale = VIEW_W / W as f32;
    for y in 0..H {
        for x in 0..W {
            let p = vec2((x as f32 + 0.5) * scale, (y as f32 + 0.5) * scale);
            let (a, b) = (n1.at(p.x * 0.8, p.y * 0.8), n2.at(p.x * 0.8, p.y * 0.8));
            let q = p + vec2(a, b) * 4.5;
            // Fine grain, and ragged edges like grass over sand.
            let fine = n1.at(p.x * 5.3 + 31.0, p.y * 5.3);
            let ragged = n2.at(p.x * 4.1, p.y * 4.1 + 77.0) * 2.4;

            // ---- the ground itself
            let big = n1.at(p.x * 0.22 + 90.0, p.y * 0.22);
            let mut c = mix(pal.ground[0], pal.ground[1], ramp(-0.7, 0.25, big));
            c = mix(c, pal.ground[2], ramp(0.1, 1.0, big + b * 0.35) * 0.8);
            let blot = n2.at(p.x * 1.7, p.y * 1.7 + 40.0);
            c = mix(c, pal.under, ramp(0.45, 1.1, blot) * 0.22);
            c = tiles.ground.on(lit(c, 1.0 + fine * 0.03), x, y);

            let sd = dark.at(q) + b * 7.0;
            if sd > -12.0 {
                let d = mix(pal.dark[0], pal.dark[1], ramp(-0.4, 0.7, a + fine * 0.4));
                c = mix(c, tiles.dark.on(lit(d, 1.0 + fine * 0.03), x, y), ramp(-12.0, 9.0, sd) * 0.92);
            }
            // Shade under the woods and toward the borders of the map.
            let shade = ramp(-34.0, 14.0, woods.at(q) + a * 12.0);
            let rim = p.x.min(VIEW_W - p.x).min(p.y).min((VIEW_H - p.y) * 1.5);
            let border = (1.0 - ramp(0.0, 46.0, rim + a * 14.0)) * 0.45;
            c = mix(c, pal.under, (shade * 0.8).max(border));

            // ---- roads
            let sp = path.at(q) + ragged;
            if sp > -13.0 {
                c = mix(c, pal.verge, ramp(-13.0, -3.0, sp) * 0.75);
                let mut r = mix(pal.path[0], pal.path[1], ramp(0.0, 6.0, sp));
                r = mix(r, pal.path[2], ramp(5.0, 15.0, sp + b * 5.0) * 0.8);
                r = tiles.path.on(lit(r, 1.0 + fine * 0.03), x, y);
                c = mix(c, r, ramp(-0.7, 0.7, sp));
            }

            // ---- rock: its shadow, its top and the face toward you
            let sc = rock.at(q);
            if sc <= 0.0 {
                let above = rock.at(q - vec2(2.0, 13.0));
                c = lit(c, 1.0 - 0.42 * ramp(-3.0, 8.0, above));
            } else {
                let face = rock.at(q + vec2(0.0, 17.0));
                let top = match theme {
                    Theme::Skull => lit(mix(pal.rock[0], pal.rock[1], ramp(-0.5, 0.8, a)), bricks(p, 22.0, 13.0)),
                    Theme::Beholder => lit(mix(pal.rock[0], pal.rock[1], ramp(-0.3, 0.5, a)), facets(p, &n1)),
                    Theme::Slime => mix(pal.rock[0], pal.rock[1], ramp(-0.4, 0.6, a + fine * 0.4)),
                };
                let mut wall = mix(pal.rock[2], pal.rock[3], ramp(6.0, -14.0, rock.at(q + vec2(0.0, 4.0)) - 6.0));
                wall = match theme {
                    Theme::Skull => lit(wall, bricks(p, 14.0, 7.0)),
                    _ => lit(wall, 1.0 + 0.28 * n2.at(p.x * 3.0, p.y * 0.7)),
                };
                let on_face = ramp(1.0, -1.0, face);
                let mut r = mix(top, wall, on_face);
                // A bright lip where the top meets the face.
                r = mix(r, lit(pal.rock[1], 1.18), (1.0 - (face - 1.5).abs() / 1.6).clamp(0.0, 1.0) * 0.8);
                r = mix(lit(pal.rock[3], 0.6), r, ramp(0.0, 2.2, sc));
                c = mix(c, r, ramp(-0.6, 0.6, sc));
            }

            // ---- water, with its shore
            let sw = water.at(q);
            if sw > -30.0 {
                let sf = ford.at(q);
                let wide = 10.0 + ramp(-26.0, 0.0, sf) * 16.0;
                let bank = sw + ragged * 0.8 + wide;
                if theme == Theme::Beholder {
                    // No sand here: the water lights up the moss.
                    c = mix(c, pal.shore[1], ramp(-6.0, wide, bank) * 0.75);
                } else {
                    let s = mix(pal.shore[0], pal.shore[1], ramp(0.0, 5.0, bank) * ramp(wide + 1.0, wide - 4.0, bank));
                    c = mix(c, lit(pal.under, 0.9), ramp(-3.0, 0.0, bank) * 0.6);
                    c = mix(c, lit(s, 1.0 + fine * 0.05), ramp(-0.6, 0.6, bank));
                }
                if sw > -1.0 {
                    let mut r = mix(pal.water[2], pal.water[1], ramp(1.0, 9.0, sw));
                    r = mix(r, pal.water[0], ramp(9.0, 26.0, sw + a * 6.0));
                    r = tiles.water.on(r, x, y);
                    // Ripples follow the shore, broken up by the noise.
                    let wave = (sw * 0.62 + a * 5.0).sin();
                    r = mix(r, pal.water[2], ramp(0.90, 1.0, wave) * ramp(0.1, 0.5, b) * 0.55);
                    if sf > -6.0 {
                        let bed = mix(pal.shore[1], pal.water[2], 0.32 + 0.25 * a);
                        r = mix(r, bed, ramp(-9.0, 6.0, sf + a * 6.0 + ragged) * 0.8);
                        r = mix(r, pal.water[3], ramp(0.93, 1.0, (p.x * 0.35 + b * 5.0).sin()) * ramp(0.0, 5.0, sf) * 0.35);
                    }
                    let foam = (1.0 - (sw - 1.6 - fine * 0.8).abs() / 1.5).clamp(0.0, 1.0) * ramp(-0.7, 0.0, b);
                    r = mix(r, pal.water[3], foam * 0.85);
                    c = mix(c, r, ramp(-0.6, 0.6, sw));
                }
            }

            // ---- pools: slime, tar, void
            let so = pool.at(q);
            if so > -16.0 {
                let glow = if theme == Theme::Beholder { pal.pool[3] } else { pal.pool[0] };
                let strong = if theme == Theme::Beholder { 0.30 } else { 0.85 };
                c = mix(c, glow, ramp(-14.0, 0.0, so + ragged) * strong);
                if so > -1.0 {
                    let mut r = mix(pal.pool[2], pal.pool[1], ramp(0.0, 14.0, so + a * 5.0));
                    r = tiles.pool.on(r, x, y);
                    match theme {
                        Theme::Beholder => {
                            r = mix(r, hex(0x5b2f9a), ramp(0.2, 1.1, a - b * 0.5) * 0.55);
                            r = mix(r, [1.0; 3], stars(p) * ramp(4.0, 9.0, so));
                            r = mix(r, pal.pool[3], (1.0 - (so - 1.2).abs() / 2.0).clamp(0.0, 1.0) * 0.8);
                        }
                        _ => {
                            // Thick and shiny: a light rim and long highlights.
                            r = mix(r, pal.pool[2], ramp(0.3, 0.9, b) * 0.6);
                            let shine = (so * 0.42 + b * 4.0).sin();
                            r = mix(r, pal.pool[3], ramp(0.88, 1.0, shine) * ramp(0.0, 0.5, a) * 0.8);
                            r = mix(r, pal.pool[3], (1.0 - (so - 2.6).abs() / 1.4).clamp(0.0, 1.0) * ramp(-0.5, 0.2, b) * 0.75);
                        }
                    }
                    r = mix(lit(pal.pool[0], 0.55), r, ramp(-0.4, 1.4, so));
                    if ford.any {
                        r = mix(r, mix(pal.pool[2], pal.path[1], 0.55), ramp(-5.0, 4.0, ford.at(q)) * 0.85);
                    }
                    c = mix(c, r, ramp(-0.6, 0.6, so));
                }
            }
            pic.px[y * W + x] = c;
        }
    }

    paint_details(&mut pic, map, pal, &[&water, &pool, &rock, &path], seed);
    paint_stones(&mut pic, map, pal, seed);
    for b in bridges(map) {
        paint_bridge(&mut pic, b, pal);
    }
    let mut out = Vec::with_capacity(W * H * 4);
    for c in &pic.px {
        out.extend(c.map(|v| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8));
        out.push(255);
    }
    out
}

fn bricks(p: Vec2, w: f32, h: f32) -> f32 {
    let row = (p.y / h).floor();
    let (fx, fy) = (((p.x + (row as i32 & 1) as f32 * w / 2.0) / w).fract().abs(), (p.y / h).fract().abs());
    let joint = (fx.min(1.0 - fx) * w).min(fy.min(1.0 - fy) * h);
    let tone = (((row * 7.3 + ((p.x + (row as i32 & 1) as f32 * w / 2.0) / w).floor() * 3.1).sin()) * 0.5 + 0.5) * 0.10;
    (0.76 + 0.24 * ramp(0.1, 1.3, joint)) * (0.95 + tone)
}

/// Crystal rock: flat planes that each catch the light a little differently.
fn facets(p: Vec2, n: &Noise) -> f32 {
    let u = (p.x * 0.9 + p.y * 0.5 + n.at(p.x * 0.4, p.y * 0.4) * 16.0) / 19.0;
    let v = (p.y * 1.1 - p.x * 0.45 + n.at(p.y * 0.4, p.x * 0.4) * 14.0) / 15.0;
    let tone = ((u.floor() * 12.9 + v.floor() * 78.2).sin() * 43758.5).fract().abs();
    let line = u.fract().abs().min(v.fract().abs());
    0.86 + tone * 0.26 + if line < 0.06 { 0.14 } else { 0.0 }
}

fn stars(p: Vec2) -> f32 {
    let cell = (p / 9.0).floor();
    let h = ((cell.x * 127.1 + cell.y * 311.7).sin() * 43758.547).fract().abs();
    if h < 0.62 {
        return 0.0;
    }
    let at = (cell + vec2(0.2 + 0.6 * (h * 17.0).fract(), 0.2 + 0.6 * (h * 53.0).fract())) * 9.0;
    let size = 0.5 + 0.8 * (h * 91.0).fract();
    ramp(size + 0.5, size - 0.4, p.distance(at)) * (0.4 + 0.6 * (h * 7.0).fract())
}

/// Tufts, pebbles, bones and dust scattered on the open ground.
fn paint_details(pic: &mut Picture, map: &StageMap, pal: &Palette, keep_off: &[&Edge], seed: u64) {
    let mut rng = Rng::new(seed ^ 0xD07);
    for k in 0..230 {
        let p = vec2(rng.range(8.0, VIEW_W - 8.0), rng.range(10.0, VIEW_H - 8.0));
        if keep_off.iter().any(|e| e.at(p) > -13.0) || map.wells.iter().any(|w| w.distance(p) < 44.0) {
            continue;
        }
        let r = rng.range(0.8, 1.2);
        if k % 4 != 0 {
            let c = pal.tuft[(k % 3 == 0) as usize];
            for i in -2..=2 {
                let lean = i as f32;
                let tip = p + vec2(lean * 2.3, -(5.0 - lean.abs() * 1.1)) * r;
                pic.stroke(p + vec2(lean * 1.1, 0.0) * r, tip, 1.1, c, 0.8);
            }
            continue;
        }
        match map.theme {
            Theme::Slime => {
                // Tiny flowers.
                let c = [hex(0xfff3a8), hex(0xffffff), hex(0xf7b0c8)][rng.below(3)];
                for (dx, dy) in [(-1.3, 0.0), (1.3, 0.0), (0.0, -1.3), (0.0, 1.3)] {
                    let q = p + vec2(dx, dy) * r;
                    pic.stroke(q, q, 2.0, c, 0.95);
                }
                pic.stroke(p, p, 1.6, hex(0xe8a33a), 1.0);
            }
            Theme::Skull => {
                // A small bone, or a crack in the dry ground.
                let a = rng.range(0.0, 3.1);
                let d = vec2(a.cos(), a.sin() * 0.7) * 4.0 * r;
                if rng.chance(0.55) {
                    pic.stroke(p - d + vec2(0.6, 1.0), p + d + vec2(0.6, 1.0), 2.4, pal.under, 0.6);
                    pic.stroke(p - d, p + d, 1.7, pal.bit, 0.95);
                    let side = vec2(-d.y, d.x) * 0.3;
                    for e in [p - d, p + d] {
                        pic.stroke(e - side, e + side, 2.0, pal.bit, 0.95);
                    }
                } else {
                    let m = p + vec2(rng.range(-3.0, 3.0), rng.range(-2.0, 2.0));
                    pic.stroke(p - d * 2.0, m, 1.1, pal.under, 0.7);
                    pic.stroke(m, p + d * 1.8, 0.9, pal.under, 0.7);
                    pic.stroke(m, m + vec2(d.y, -d.x), 0.8, pal.under, 0.6);
                }
            }
            Theme::Beholder => {
                // Glowing dust.
                for _ in 0..3 {
                    let q = p + vec2(rng.range(-6.0, 6.0), rng.range(-4.0, 4.0));
                    pic.stroke(q, q, 4.2, pal.bit, 0.25);
                    pic.stroke(q, q, 1.5, pal.bit, 0.95);
                }
            }
        }
    }
}

/// Flat stones in the fords, so it's plain that you can walk there.
fn paint_stones(pic: &mut Picture, map: &StageMap, pal: &Palette, seed: u64) {
    let mut rng = Rng::new(seed ^ 0x5707E);
    let mut put: Vec<Vec2> = Vec::new();
    let mut cells: Vec<usize> = (0..GW * GH).filter(|i| map.terrain[*i] == b'f').collect();
    rng.shuffle(&mut cells);
    for i in cells {
        let c = Grid::center((i % GW) as i32, (i / GW) as i32) + vec2(rng.range(-5.0, 5.0), rng.range(-5.0, 5.0));
        if put.iter().any(|p| p.distance(c) < 19.0) {
            continue;
        }
        put.push(c);
        let (w, h) = (rng.range(4.0, 7.5), rng.range(6.0, 8.5));
        let half = vec2(w / 2.0, rng.range(-0.6, 0.6));
        pic.stroke(c - half + vec2(0.8, 2.4), c + half + vec2(0.8, 2.4), h + 2.0, lit(pal.water[0], 0.55), 0.55);
        pic.stroke(c - half, c + half, h + 1.2, lit(pal.rock[3], 0.8), 0.9);
        pic.stroke(c - half, c + half, h, pal.rock[2], 1.0);
        pic.stroke(c - half - vec2(0.0, 1.0), c + half * 0.8 - vec2(0.0, 1.0), h - 2.4, pal.rock[1], 1.0);
    }
}

fn paint_bridge(pic: &mut Picture, (cx, cy, cw, ch, across): (i32, i32, i32, i32, bool), pal: &Palette) {
    let (x, y, w, h) = (cx as f32 * CELL, cy as f32 * CELL, cw as f32 * CELL, ch as f32 * CELL);
    // Work along the walk (u) and across it (v), whichever way it runs. It
    // rests a little on both banks.
    let (len, wide) = if across { (w + 16.0, h) } else { (h + 16.0, w) };
    let at = |u: f32, v: f32| if across { vec2(x - 8.0 + u, y + v) } else { vec2(x + v, y - 8.0 + u) };
    let (dark, wood) = (pal.plank[1], pal.plank[0]);
    // Its shadow on the liquid.
    let n = (len / 7.0).round().max(2.0) as i32;
    let step = len / n as f32;
    for i in 2..n - 1 {
        let u = i as f32 * step;
        let drop = vec2(3.0, 6.0);
        pic.stroke(at(u, 5.0) + drop, at(u, wide - 5.0) + drop, step, [0.0, 0.02, 0.05], 0.30);
    }
    let mut rng = Rng::new((cx * 91 + cy * 7) as u64);
    for i in 0..n {
        let u = (i as f32 + 0.5) * step;
        let (a, b) = (rng.range(-1.2, 1.2), rng.range(-1.2, 1.2));
        pic.stroke(at(u, 3.0 + a), at(u, wide - 3.0 + b), step + 0.6, dark, 1.0);
        let tone = lit(wood, rng.range(0.88, 1.12));
        pic.stroke(at(u, 3.4 + a), at(u, wide - 3.4 + b), step - 1.4, tone, 1.0);
        pic.stroke(at(u - step * 0.2, 5.0 + a), at(u - step * 0.2, wide - 5.0 + b), 0.9, lit(wood, 1.25), 0.6);
    }
    for v in [1.5, wide - 1.5] {
        pic.stroke(at(1.0, v), at(len - 1.0, v), 4.0, dark, 1.0);
        pic.stroke(at(1.0, v), at(len - 1.0, v), 2.2, lit(wood, 1.12), 1.0);
        for u in [2.0, len * 0.5, len - 2.0] {
            let p = at(u, v);
            pic.stroke(p, p, 6.4, dark, 1.0);
            pic.stroke(p - vec2(0.4, 0.6), p - vec2(0.4, 0.6), 4.2, lit(wood, 1.3), 1.0);
        }
    }
}

/// Points on the liquids with the way they flow there, for the moving glints:
/// water first, then pools.
pub fn liquid_points(map: &StageMap) -> [Vec<(Vec2, Vec2)>; 2] {
    let mut out = [Vec::new(), Vec::new()];
    let edges = [b'w', b'o'].map(|l| Edge::new(|cx, cy| map.letter(cx, cy) == l));
    for cy in 0..(FIELD_H / CELL) as i32 {
        for cx in 0..GW as i32 {
            let k = match map.letter(cx, cy) {
                b'w' => 0,
                b'o' => 1,
                _ => continue,
            };
            for (dx, dy) in [(4.0, 4.0), (12.0, 4.0), (4.0, 12.0), (12.0, 12.0)] {
                let p = vec2(cx as f32 * CELL + dx, cy as f32 * CELL + dy);
                if edges[k].at(p) < 4.0 {
                    continue;
                }
                // Along the banks: across the way the depth grows, going down
                // or right.
                let slope = |d: Vec2| edges[k].at(p + d) - edges[k].at(p - d);
                let g = vec2(slope(vec2(6.0, 0.0)), slope(vec2(0.0, 6.0)));
                let mut flow = if g.length() < 1.0 { vec2(0.7, 0.7) } else { vec2(-g.y, g.x).normalize() };
                if flow.x + flow.y < 0.0 {
                    flow = -flow;
                }
                out[k].push((p, flow));
            }
        }
    }
    out
}
