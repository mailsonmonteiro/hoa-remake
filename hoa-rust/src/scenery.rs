//! The Fase 1 scenery: the painted ground (Nano Banana, ground only) and the
//! trees, rocks and cabin standing on the 29 prop rectangles of map.rs.
//!
//! Props are sprites, so they can sway, fade and be sorted with the units.
//! Cut-out prop pictures listed in src/prop_art.rs (written by
//! tools/import_props.py) are used first; any kind with no picture falls back
//! to the sprites painted here in code. None of this touches the collision map.

#[path = "prop_art.rs"]
mod prop_art;

use crate::map::*;
use crate::rng::Rng;
use macroquad::prelude::*;

/// Fase 1 ground only, 1120 x 895, drawn at 800 x 640.
static GROUND_PNG: &[u8] = include_bytes!("../assets/fase1_ground.png");

/// Sprite pixels per game pixel. The game renders at 2x, so sprites do too.
const SPR: f32 = 2.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum PropKind {
    Oak,
    Pine,
    Bush,
    Rock,
    /// Fallen logs and stumps, used in some rock spots when there is art.
    Log,
    Cabin,
    /// Art with no place on the Fase 1 map yet (signposts, flowers, bare trees).
    Other,
}

impl PropKind {
    /// How far the top leans at most, in radians.
    fn sway(self) -> f32 {
        match self {
            PropKind::Oak => 0.035,
            PropKind::Pine => 0.025,
            PropKind::Bush => 0.045,
            PropKind::Rock | PropKind::Log | PropKind::Cabin | PropKind::Other => 0.0,
        }
    }
}

/// The kind a prop picture stands for, from the start of its name.
pub fn kind_from_name(name: &str) -> PropKind {
    match name.split('_').next().unwrap_or("") {
        "tree" | "apple" | "oak" => PropKind::Oak,
        "pine" => PropKind::Pine,
        "bush" | "shrub" => PropKind::Bush,
        "rock" | "boulder" | "stone" => PropKind::Rock,
        "log" | "stump" => PropKind::Log,
        "cabin" => PropKind::Cabin,
        _ => PropKind::Other,
    }
}

/// Which sprites can stand for each kind: pictures when there are any,
/// otherwise the painted ones.
struct Pools {
    oak: Vec<usize>,
    pine: Vec<usize>,
    bush: Vec<usize>,
    rock: Vec<usize>,
    log: Vec<usize>,
    cabin: usize,
    /// True when the trees come from pictures: the original map has no pines,
    /// so pine spots get round trees too unless there is pine art.
    art_trees: bool,
    pine_art: bool,
    /// Spacing of props inside a blocked rectangle, in game pixels.
    step: f32,
}

pub struct Sprite {
    pub tex: Texture2D,
    /// Size in game pixels.
    pub size: Vec2,
    /// Where the foot sits inside the sprite, in game pixels.
    pub pivot: Vec2,
    /// Radii of the ground shadow, in game pixels.
    pub shadow: Vec2,
}

pub struct Prop {
    pub kind: PropKind,
    pub sprite: usize,
    pub foot: Vec2,
    pub scale: f32,
    pub flip: bool,
    pub phase: f32,
    pub speed: f32,
}

pub struct Scenery {
    pub ground: Option<Texture2D>,
    /// A soft white dot that fades to clear, for glows, shadows and smoke.
    pub soft: Texture2D,
    pub sprites: Vec<Sprite>,
    /// Sorted by foot y, top of the screen first.
    pub props: Vec<Prop>,
    /// Points inside the painted river, with the way the water flows there.
    pub water: Vec<(Vec2, Vec2)>,
    pub chimney: Option<Vec2>,
}

impl Scenery {
    pub fn new(obstacles: &[Obstacle]) -> Self {
        let ground_img = Image::from_file_with_format(GROUND_PNG, Some(ImageFormat::Png)).ok();
        let ground = ground_img.as_ref().map(|img| {
            let t = Texture2D::from_image(img);
            t.set_filter(FilterMode::Linear);
            t
        });
        let water = match &ground_img {
            Some(img) => water_from_image(img),
            None => water_from_rects(obstacles),
        };
        let soft = soft_dot();
        let (sprites, pools, cabin_chimney) = make_sprites();
        let (props, chimney) = place_props(obstacles, &pools, cabin_chimney);
        Scenery { ground, soft, sprites, props, water, chimney }
    }

    /// Where a prop is drawn, in game pixels (before sway).
    pub fn prop_rect(&self, i: usize) -> Rect {
        let p = &self.props[i];
        let s = &self.sprites[p.sprite];
        let size = s.size * p.scale;
        let px = if p.flip { s.size.x - s.pivot.x } else { s.pivot.x } * p.scale;
        Rect::new(p.foot.x - px, p.foot.y - s.pivot.y * p.scale, size.x, size.y)
    }

    /// The part of a prop that can hide a unit standing behind it: the crown
    /// of a tree, the roof of the cabin, the top of a rock.
    pub fn cover_rect(&self, i: usize) -> Rect {
        let r = self.prop_rect(i);
        let top_cut = r.h * 0.08;
        let bottom = self.props[i].foot.y;
        Rect::new(r.x + r.w * 0.1, r.y + top_cut, r.w * 0.8, (bottom - r.y - top_cut).max(1.0))
    }

    pub fn draw_ground(&self) {
        match &self.ground {
            Some(t) => draw_texture_ex(
                t,
                0.0,
                0.0,
                WHITE,
                DrawTextureParams { dest_size: Some(vec2(VIEW_W, VIEW_H)), ..Default::default() },
            ),
            None => fallback_ground(),
        }
    }

    pub fn draw_shadows(&self) {
        for p in &self.props {
            let s = &self.sprites[p.sprite];
            let sh = s.shadow * p.scale;
            // Light from the top left, so shadows fall a little to the right.
            let c = p.foot + vec2(sh.x * 0.25, -sh.y * 0.15);
            self.soft_at(c, sh * 1.25, Color::new(0.02, 0.08, 0.02, 0.38));
        }
    }

    pub fn draw_prop(&self, i: usize, angle: f32, alpha: f32) {
        let p = &self.props[i];
        let s = &self.sprites[p.sprite];
        let r = self.prop_rect(i);
        draw_texture_ex(
            &s.tex,
            r.x,
            r.y,
            Color::new(1.0, 1.0, 1.0, alpha),
            DrawTextureParams {
                dest_size: Some(vec2(r.w, r.h)),
                flip_x: p.flip,
                rotation: angle,
                pivot: Some(p.foot),
                ..Default::default()
            },
        );
    }

    /// Draws the soft dot centred on `c` with radii `r`.
    pub fn soft_at(&self, c: Vec2, r: Vec2, color: Color) {
        draw_texture_ex(
            &self.soft,
            c.x - r.x,
            c.y - r.y,
            color,
            DrawTextureParams { dest_size: Some(r * 2.0), ..Default::default() },
        );
    }
}

// ------------------------------------------------------------- the ground

fn fallback_ground() {
    draw_rectangle(0.0, 0.0, VIEW_W, VIEW_H, Color::new(0.40, 0.66, 0.30, 1.0));
    draw_rectangle(420.0, 118.0, 80.0, 44.0, Color::new(0.85, 0.74, 0.50, 1.0));
    for o in obstacles().iter().filter(|o| o.kind == ObstacleKind::River) {
        let r = o.rect;
        draw_rectangle(r.x - 3.0, r.y - 3.0, r.w + 6.0, r.h + 6.0, Color::new(0.80, 0.72, 0.48, 1.0));
    }
    for o in obstacles().iter().filter(|o| o.kind == ObstacleKind::River) {
        let r = o.rect;
        draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.20, 0.50, 0.85, 1.0));
    }
}

/// The way the water runs at `p`: down the long stretch, then right.
fn flow_at(p: Vec2) -> Vec2 {
    if p.y < 345.0 {
        vec2(0.0, 1.0)
    } else if p.x < 480.0 {
        vec2(0.6, 0.8)
    } else {
        vec2(1.0, 0.0)
    }
}

fn water_from_image(img: &Image) -> Vec<(Vec2, Vec2)> {
    let (w, h) = (img.width as u32, img.height as u32);
    let (sx, sy) = (VIEW_W / w as f32, VIEW_H / h as f32);
    let mut out = Vec::new();
    let mut y = 2;
    while y < h {
        let mut x = 2;
        while x < w {
            let c = img.get_pixel(x, y);
            // Saturated blue only: the pale glow of the wells is left out.
            if c.b > 0.55 && c.b > c.r + 0.3 && c.b > c.g + 0.08 {
                let p = vec2(x as f32 * sx, y as f32 * sy);
                if p.y < FIELD_H {
                    out.push((p, flow_at(p)));
                }
            }
            x += 5;
        }
        y += 5;
    }
    out
}

fn water_from_rects(obstacles: &[Obstacle]) -> Vec<(Vec2, Vec2)> {
    let mut out = Vec::new();
    for o in obstacles.iter().filter(|o| o.kind == ObstacleKind::River) {
        let r = o.rect;
        let mut y = r.y.max(0.0) + 4.0;
        while y < r.y + r.h - 2.0 {
            let mut x = r.x + 4.0;
            while x < r.x + r.w - 2.0 {
                out.push((vec2(x, y), flow_at(vec2(x, y))));
                x += 8.0;
            }
            y += 8.0;
        }
    }
    out
}

fn soft_dot() -> Texture2D {
    const N: u16 = 64;
    let mut img = Image::gen_image_color(N, N, Color::new(1.0, 1.0, 1.0, 0.0));
    for y in 0..N as u32 {
        for x in 0..N as u32 {
            let dx = (x as f32 + 0.5) / N as f32 * 2.0 - 1.0;
            let dy = (y as f32 + 0.5) / N as f32 * 2.0 - 1.0;
            let d = (dx * dx + dy * dy).sqrt().min(1.0);
            let a = (1.0 - d) * (1.0 - d);
            img.set_pixel(x, y, Color::new(1.0, 1.0, 1.0, a));
        }
    }
    let t = Texture2D::from_image(&img);
    t.set_filter(FilterMode::Linear);
    t
}

// ---------------------------------------------------------- prop sprites

/// A tiny software painter with soft edges, used to paint the prop sprites
/// once at start-up. Coordinates are in game pixels; the canvas holds SPR
/// pixels per game pixel.
struct Canvas {
    w: usize,
    h: usize,
    px: Vec<[f32; 4]>,
}

impl Canvas {
    fn new(size: Vec2) -> Self {
        let (w, h) = ((size.x * SPR).ceil() as usize, (size.y * SPR).ceil() as usize);
        Canvas { w, h, px: vec![[0.0; 4]; w * h] }
    }

    fn blend(&mut self, x: usize, y: usize, c: Color, cov: f32) {
        let a = c.a * cov;
        if a <= 0.0 {
            return;
        }
        let d = &mut self.px[y * self.w + x];
        let out_a = a + d[3] * (1.0 - a);
        for (k, s) in [c.r, c.g, c.b].into_iter().enumerate() {
            d[k] = (s * a + d[k] * d[3] * (1.0 - a)) / out_a;
        }
        d[3] = out_a;
    }

    /// Filled ellipse centred on (cx, cy), radii (rx, ry), in game pixels.
    fn ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, c: Color) {
        let (cx, cy, rx, ry) = (cx * SPR, cy * SPR, rx * SPR, ry * SPR);
        let x0 = ((cx - rx - 1.0).floor().max(0.0)) as usize;
        let x1 = ((cx + rx + 1.0).ceil() as usize).min(self.w);
        let y0 = ((cy - ry - 1.0).floor().max(0.0)) as usize;
        let y1 = ((cy + ry + 1.0).ceil() as usize).min(self.h);
        let m = rx.min(ry).max(0.5);
        for y in y0..y1 {
            for x in x0..x1 {
                let dx = (x as f32 + 0.5 - cx) / rx;
                let dy = (y as f32 + 0.5 - cy) / ry;
                let dist = ((dx * dx + dy * dy).sqrt() - 1.0) * m;
                let cov = (0.5 - dist).clamp(0.0, 1.0);
                self.blend(x, y, c, cov);
            }
        }
    }

    fn circle(&mut self, cx: f32, cy: f32, r: f32, c: Color) {
        self.ellipse(cx, cy, r, r, c);
    }

    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: Color) {
        let (x, y, w, h) = (x * SPR, y * SPR, w * SPR, h * SPR);
        let x0 = x.floor().max(0.0) as usize;
        let x1 = ((x + w).ceil() as usize).min(self.w);
        let y0 = y.floor().max(0.0) as usize;
        let y1 = ((y + h).ceil() as usize).min(self.h);
        for py in y0..y1 {
            for px in x0..x1 {
                let cx = ((px as f32 + 1.0).min(x + w) - (px as f32).max(x)).clamp(0.0, 1.0);
                let cy = ((py as f32 + 1.0).min(y + h) - (py as f32).max(y)).clamp(0.0, 1.0);
                self.blend(px, py, c, cx * cy);
            }
        }
    }

    /// Filled triangle with soft edges.
    fn tri(&mut self, a: Vec2, b: Vec2, c: Vec2, col: Color) {
        let (a, b, c) = (a * SPR, b * SPR, c * SPR);
        let x0 = a.x.min(b.x).min(c.x).floor().max(0.0) as usize;
        let x1 = (a.x.max(b.x).max(c.x).ceil() as usize + 1).min(self.w);
        let y0 = a.y.min(b.y).min(c.y).floor().max(0.0) as usize;
        let y1 = (a.y.max(b.y).max(c.y).ceil() as usize + 1).min(self.h);
        let area = (b - a).perp_dot(c - a);
        let sign = area.signum();
        let edge = |p: Vec2, q: Vec2, s: Vec2| -> f32 {
            let e = q - p;
            sign * e.perp_dot(s - p) / e.length().max(1e-3)
        };
        for y in y0..y1 {
            for x in x0..x1 {
                let s = vec2(x as f32 + 0.5, y as f32 + 0.5);
                let d = edge(a, b, s).min(edge(b, c, s)).min(edge(c, a, s));
                let cov = (d + 0.5).clamp(0.0, 1.0);
                self.blend(x, y, col, cov);
            }
        }
    }

    fn texture(&self) -> Texture2D {
        let mut bytes = Vec::with_capacity(self.w * self.h * 4);
        for p in &self.px {
            for v in [p[0], p[1], p[2], p[3]] {
                bytes.push((v.clamp(0.0, 1.0) * 255.0).round() as u8);
            }
        }
        let img = Image { bytes, width: self.w as u16, height: self.h as u16 };
        let t = Texture2D::from_image(&img);
        t.set_filter(FilterMode::Linear);
        t
    }
}

fn rgb(r: f32, g: f32, b: f32) -> Color {
    Color::new(r, g, b, 1.0)
}

const LEAF_LINE: Color = Color::new(0.09, 0.22, 0.09, 1.0);

/// Round leafy tree. `s` is its base size in game pixels.
fn paint_oak(s: f32, seed: u64) -> Sprite {
    let size = vec2(s * 2.3, s * 2.4);
    let foot = vec2(size.x / 2.0, size.y - s * 0.12);
    let mut c = Canvas::new(size);
    let mut rng = Rng::new(seed);
    // Trunk with a dark right side and a little root flare.
    let tw = s * 0.15;
    c.ellipse(foot.x, foot.y - s * 0.02, tw * 1.9, s * 0.09, rgb(0.28, 0.17, 0.09));
    c.rect(foot.x - tw - 0.6, foot.y - s * 1.0, tw * 2.0 + 1.2, s * 1.0, rgb(0.20, 0.12, 0.06));
    c.rect(foot.x - tw, foot.y - s * 1.0, tw * 2.0, s * 0.98, rgb(0.47, 0.30, 0.16));
    c.rect(foot.x + tw * 0.2, foot.y - s * 1.0, tw * 0.8, s * 0.98, rgb(0.34, 0.21, 0.11));
    // Crown: a few overlapping blobs, outlined, then shaded from the top left.
    let cc = vec2(foot.x, foot.y - s * 1.35);
    let mut blobs = vec![
        (0.0, 0.0, 0.62),
        (-0.48, 0.18, 0.44),
        (0.48, 0.16, 0.44),
        (-0.22, -0.38, 0.42),
        (0.26, -0.33, 0.42),
        (0.0, 0.34, 0.46),
    ];
    for b in blobs.iter_mut() {
        b.0 += rng.range(-0.06, 0.06);
        b.1 += rng.range(-0.05, 0.05);
        b.2 *= rng.range(0.92, 1.08);
    }
    for &(dx, dy, r) in &blobs {
        c.circle(cc.x + dx * s, cc.y + dy * s, r * s + 1.1, LEAF_LINE);
    }
    for &(dx, dy, r) in &blobs {
        c.circle(cc.x + dx * s, cc.y + dy * s, r * s, rgb(0.17, 0.43, 0.17));
    }
    for &(dx, dy, r) in &blobs {
        c.circle(cc.x + (dx - 0.07) * s, cc.y + (dy - 0.09) * s, r * s * 0.74, rgb(0.27, 0.56, 0.22));
    }
    for &(dx, dy, r) in blobs.iter().filter(|b| b.1 < 0.1) {
        c.circle(cc.x + (dx - 0.14) * s, cc.y + (dy - 0.16) * s, r * s * 0.38, rgb(0.43, 0.71, 0.30));
    }
    // A few leaf flecks.
    for _ in 0..7 {
        let a = rng.range(0.0, std::f32::consts::TAU);
        let d = rng.range(0.1, 0.6) * s;
        c.circle(cc.x + a.cos() * d, cc.y + a.sin() * d * 0.8, s * 0.06, rgb(0.52, 0.78, 0.36));
    }
    Sprite { tex: c.texture(), size, pivot: foot, shadow: vec2(s * 0.95, s * 0.36) }
}

fn paint_pine(s: f32, seed: u64) -> Sprite {
    let size = vec2(s * 1.8, s * 2.9);
    let foot = vec2(size.x / 2.0, size.y - s * 0.1);
    let mut c = Canvas::new(size);
    let mut rng = Rng::new(seed);
    let tw = s * 0.12;
    c.rect(foot.x - tw - 0.6, foot.y - s * 0.55, tw * 2.0 + 1.2, s * 0.55, rgb(0.20, 0.12, 0.06));
    c.rect(foot.x - tw, foot.y - s * 0.55, tw * 2.0, s * 0.53, rgb(0.45, 0.28, 0.15));
    let tiers = [(0.45, 0.85), (1.05, 0.7), (1.6, 0.52)];
    for &(base, half) in &tiers {
        let hw = half * s * rng.range(0.95, 1.05);
        let by = foot.y - base * s;
        let top = by - s * 1.05;
        c.tri(vec2(foot.x - hw - 1.2, by + 1.0), vec2(foot.x + hw + 1.2, by + 1.0), vec2(foot.x, top - 1.4), LEAF_LINE);
        c.tri(vec2(foot.x - hw, by), vec2(foot.x + hw, by), vec2(foot.x, top), rgb(0.12, 0.38, 0.22));
        c.tri(vec2(foot.x - hw, by), vec2(foot.x, by - s * 0.12), vec2(foot.x, top), rgb(0.20, 0.50, 0.28));
        c.tri(vec2(foot.x - hw * 0.5, by - s * 0.35), vec2(foot.x - hw * 0.1, by - s * 0.4), vec2(foot.x, top + 1.0), rgb(0.33, 0.62, 0.36));
    }
    Sprite { tex: c.texture(), size, pivot: foot, shadow: vec2(s * 0.7, s * 0.28) }
}

fn paint_bush(s: f32, seed: u64) -> Sprite {
    let size = vec2(s * 2.0, s * 1.5);
    let foot = vec2(size.x / 2.0, size.y - s * 0.12);
    let mut c = Canvas::new(size);
    let mut rng = Rng::new(seed);
    let cc = vec2(foot.x, foot.y - s * 0.5);
    let blobs = [(-0.42, 0.08, 0.42), (0.42, 0.1, 0.4), (0.0, -0.12, 0.52), (-0.1, 0.18, 0.4), (0.22, 0.2, 0.36)];
    for &(dx, dy, r) in &blobs {
        c.circle(cc.x + dx * s, cc.y + dy * s, r * s + 1.0, LEAF_LINE);
    }
    for &(dx, dy, r) in &blobs {
        c.circle(cc.x + dx * s, cc.y + dy * s, r * s, rgb(0.19, 0.47, 0.18));
    }
    for &(dx, dy, r) in &blobs {
        c.circle(cc.x + (dx - 0.06) * s, cc.y + (dy - 0.08) * s, r * s * 0.68, rgb(0.30, 0.60, 0.24));
    }
    for &(dx, dy, r) in blobs.iter().take(3) {
        c.circle(cc.x + (dx - 0.12) * s, cc.y + (dy - 0.15) * s, r * s * 0.3, rgb(0.46, 0.74, 0.32));
    }
    // Small flowers on some bushes.
    if rng.chance(0.5) {
        let fc = if rng.chance(0.5) { rgb(0.98, 0.92, 0.55) } else { rgb(0.98, 0.70, 0.78) };
        for _ in 0..4 {
            c.circle(cc.x + rng.range(-0.6, 0.6) * s, cc.y + rng.range(-0.3, 0.25) * s, s * 0.07, fc);
        }
    }
    Sprite { tex: c.texture(), size, pivot: foot, shadow: vec2(s * 0.9, s * 0.3) }
}

fn paint_rock(s: f32, seed: u64) -> Sprite {
    let size = vec2(s * 2.0, s * 1.5);
    let foot = vec2(size.x / 2.0, size.y - s * 0.12);
    let mut c = Canvas::new(size);
    let mut rng = Rng::new(seed);
    let cc = vec2(foot.x, foot.y - s * 0.42);
    let (rx, ry) = (s * rng.range(0.75, 0.9), s * rng.range(0.48, 0.58));
    c.ellipse(cc.x, cc.y, rx + 1.1, ry + 1.1, rgb(0.17, 0.17, 0.19));
    c.ellipse(cc.x, cc.y, rx, ry, rgb(0.47, 0.47, 0.52));
    c.ellipse(cc.x - rx * 0.12, cc.y - ry * 0.2, rx * 0.78, ry * 0.68, rgb(0.60, 0.60, 0.64));
    c.ellipse(cc.x - rx * 0.32, cc.y - ry * 0.42, rx * 0.32, ry * 0.22, rgb(0.76, 0.76, 0.79));
    // A smaller stone beside it and a patch of moss.
    let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
    let sc = vec2(cc.x + side * rx * 0.85, foot.y - s * 0.22);
    c.ellipse(sc.x, sc.y, s * 0.32 + 1.0, s * 0.22 + 1.0, rgb(0.17, 0.17, 0.19));
    c.ellipse(sc.x, sc.y, s * 0.32, s * 0.22, rgb(0.55, 0.55, 0.59));
    c.ellipse(cc.x + rx * 0.25, cc.y + ry * 0.35, rx * 0.35, ry * 0.25, rgb(0.33, 0.55, 0.22));
    Sprite { tex: c.texture(), size, pivot: foot, shadow: vec2(s * 1.0, s * 0.3) }
}

/// The small wooden cabin. Returns the sprite and where its chimney top is,
/// relative to the foot.
fn paint_cabin() -> (Sprite, Vec2) {
    let size = vec2(78.0, 66.0);
    let foot = vec2(39.0, 62.0);
    let mut c = Canvas::new(size);
    let log = rgb(0.52, 0.33, 0.18);
    let log_dark = rgb(0.30, 0.18, 0.09);
    let (wx, ww, wy, wh) = (12.0, 54.0, 34.0, 27.0);
    // Chimney behind the roof.
    c.rect(49.0, 6.0, 10.0, 24.0, rgb(0.22, 0.20, 0.20));
    c.rect(50.0, 7.0, 8.0, 23.0, rgb(0.55, 0.53, 0.52));
    c.rect(50.0, 7.0, 3.0, 23.0, rgb(0.66, 0.64, 0.62));
    // Walls of stacked logs.
    c.rect(wx - 1.0, wy - 1.0, ww + 2.0, wh + 2.0, log_dark);
    c.rect(wx, wy, ww, wh, log);
    let mut y = wy + 4.5;
    while y < wy + wh {
        c.rect(wx, y, ww, 1.0, log_dark);
        y += 5.0;
    }
    c.rect(wx + 30.0, wy, ww - 30.0, wh, Color::new(0.0, 0.0, 0.0, 0.18));
    // Door and a warm window.
    c.rect(wx + 21.0, wy + 9.0, 12.0, 18.0, log_dark);
    c.rect(wx + 22.0, wy + 10.0, 10.0, 17.0, rgb(0.36, 0.22, 0.12));
    c.circle(wx + 30.0, wy + 19.0, 0.8, rgb(0.95, 0.8, 0.4));
    c.rect(wx + 5.0, wy + 8.0, 11.0, 9.0, log_dark);
    c.rect(wx + 6.0, wy + 9.0, 9.0, 7.0, rgb(0.98, 0.83, 0.45));
    c.rect(wx + 10.0, wy + 9.0, 1.0, 7.0, log_dark);
    c.rect(wx + 40.0, wy + 8.0, 9.0, 9.0, log_dark);
    c.rect(wx + 41.0, wy + 9.0, 7.0, 7.0, rgb(0.85, 0.70, 0.40));
    // Roof.
    let roof_line = rgb(0.22, 0.08, 0.06);
    c.tri(vec2(4.0, 37.0), vec2(74.0, 37.0), vec2(39.0, 9.0), roof_line);
    c.tri(vec2(6.0, 35.5), vec2(72.0, 35.5), vec2(39.0, 11.0), rgb(0.62, 0.25, 0.17));
    c.tri(vec2(6.0, 35.5), vec2(39.0, 35.5), vec2(39.0, 11.0), rgb(0.73, 0.32, 0.21));
    for k in 0..4 {
        let t = 0.25 + k as f32 * 0.18;
        let yy = 11.0 + (35.5 - 11.0) * t;
        let half = 33.0 * t;
        c.rect(39.0 - half, yy, half * 2.0, 0.9, Color::new(0.30, 0.10, 0.07, 0.7));
    }
    let chimney = vec2(54.0, 6.0) - foot;
    (Sprite { tex: c.texture(), size, pivot: foot, shadow: vec2(36.0, 9.0) }, chimney)
}

/// The painted sprites, then the pictures from prop_art.rs, and for each
/// kind the sprites to pick from. Also the cabin's chimney top, relative to
/// its foot (None: no smoke).
fn make_sprites() -> (Vec<Sprite>, Pools, Option<Vec2>) {
    // Painted: 0-2 oaks, 3-4 pines, 5-6 bushes, 7-8 rocks, 9 cabin.
    let mut v = vec![paint_oak(16.0, 11), paint_oak(17.0, 12), paint_oak(15.0, 13)];
    let (cabin, painted_chimney) = paint_cabin();
    v.push(paint_pine(15.0, 21));
    v.push(paint_pine(14.0, 22));
    v.push(paint_bush(12.0, 31));
    v.push(paint_bush(11.0, 32));
    v.push(paint_rock(11.0, 41));
    v.push(paint_rock(10.0, 42));
    v.push(cabin);
    let mut pools = Pools {
        oak: vec![0, 1, 2],
        pine: vec![3, 4],
        bush: vec![5, 6],
        rock: vec![7, 8],
        log: Vec::new(),
        cabin: 9,
        art_trees: false,
        pine_art: false,
        step: 26.0,
    };
    let mut chimney = Some(painted_chimney);
    let (mut oak, mut pine, mut bush, mut rock, mut log) = (vec![], vec![], vec![], vec![], vec![]);
    let mut tree_w = Vec::new();
    for def in prop_art::PROP_ART {
        let Some((sprite, png_scale)) = art_sprite(def) else { continue };
        let idx = v.len();
        match kind_from_name(def.name) {
            PropKind::Oak => {
                tree_w.push(sprite.size.x);
                oak.push(idx);
            }
            PropKind::Pine => pine.push(idx),
            PropKind::Bush => bush.push(idx),
            PropKind::Rock => rock.push(idx),
            PropKind::Log => log.push(idx),
            PropKind::Cabin => {
                pools.cabin = idx;
                chimney = def.chimney.map(|c| vec2(c[0], c[1]) * png_scale - sprite.pivot);
            }
            PropKind::Other => {}
        }
        v.push(sprite);
    }
    if !oak.is_empty() {
        pools.art_trees = true;
        pools.oak = oak;
        // Bigger trees stand further apart, as in the original woods.
        let avg = tree_w.iter().sum::<f32>() / tree_w.len() as f32;
        pools.step = (avg * 0.72).clamp(26.0, 44.0);
    }
    if !pine.is_empty() {
        pools.pine_art = true;
        pools.pine = pine;
    }
    if !bush.is_empty() {
        pools.bush = bush;
    }
    if !rock.is_empty() {
        pools.rock = rock;
    }
    pools.log = log;
    (v, pools, chimney)
}

/// A prop picture as a sprite, and how many game pixels one PNG pixel is.
fn art_sprite(def: &prop_art::PropArtDef) -> Option<(Sprite, f32)> {
    let img = Image::from_file_with_format(def.png, Some(ImageFormat::Png)).ok()?;
    if img.width == 0 || img.height == 0 || def.draw_height <= 0.0 {
        return None;
    }
    let k = def.draw_height / img.height as f32;
    let size = vec2(img.width as f32 * k, def.draw_height);
    let pivot = vec2(def.foot[0], def.foot[1]) * k;
    let tex = Texture2D::from_image(&img);
    tex.set_filter(FilterMode::Linear);
    let shadow = vec2(size.x * 0.40, (size.x * 0.12).max(2.0));
    Some((Sprite { tex, size, pivot, shadow }, k))
}

const CABIN_RECT: (f32, f32, f32, f32) = (688.0, 80.0, 112.0, 80.0);

fn pick(pool: &[usize], rng: &mut Rng) -> usize {
    pool[rng.below(pool.len())]
}

fn place_props(obstacles: &[Obstacle], pools: &Pools, cabin_chimney: Option<Vec2>) -> (Vec<Prop>, Option<Vec2>) {
    let mut rng = Rng::new(0xF15E_0001);
    let mut props: Vec<Prop> = Vec::new();
    let mut chimney = None;
    let add = |props: &mut Vec<Prop>, kind: PropKind, sprite: usize, foot: Vec2, scale: f32, rng: &mut Rng| {
        props.push(Prop {
            kind,
            sprite,
            foot,
            scale,
            flip: rng.chance(0.5) && kind != PropKind::Cabin,
            phase: foot.x * 0.13 + foot.y * 0.07 + rng.range(0.0, 1.0),
            speed: rng.range(1.6, 2.4),
        });
    };
    let step = pools.step;
    let min_gap = step * 0.5;
    for o in obstacles.iter().filter(|o| o.kind == ObstacleKind::Prop) {
        let r = o.rect;
        if (r.x, r.y, r.w, r.h) == CABIN_RECT {
            let foot = vec2(r.x + r.w * 0.45, r.y + r.h - 10.0);
            chimney = cabin_chimney.map(|c| foot + c);
            add(&mut props, PropKind::Cabin, pools.cabin, foot, 1.0, &mut rng);
            let b = pick(&pools.bush, &mut rng);
            add(&mut props, PropKind::Bush, b, vec2(r.x + r.w - 10.0, r.y + r.h - 6.0), 0.9, &mut rng);
            continue;
        }
        let nx = ((r.w / step).round() as i32).max(1);
        let ny = ((r.h / step).round() as i32).max(1);
        let small = r.w.min(r.h) < 24.0;
        for j in 0..ny {
            for i in 0..nx {
                let cw = r.w / nx as f32;
                let ch = r.h / ny as f32;
                let x = r.x + (i as f32 + 0.5) * cw + rng.range(-3.0, 3.0);
                let y = (r.y + (j as f32 + 0.75) * ch + rng.range(-2.0, 2.0)).min(r.y + r.h - 2.0);
                let foot = vec2(x, y);
                if props.iter().any(|p| p.foot.distance(foot) < min_gap) {
                    continue;
                }
                let rock_or_log = |rng: &mut Rng| {
                    if !pools.log.is_empty() && rng.chance(0.3) {
                        (PropKind::Log, pick(&pools.log, rng))
                    } else {
                        (PropKind::Rock, pick(&pools.rock, rng))
                    }
                };
                let (kind, sprite) = if small {
                    if rng.chance(0.3) { rock_or_log(&mut rng) } else { (PropKind::Bush, pick(&pools.bush, &mut rng)) }
                } else {
                    match rng.below(10) {
                        0 | 1 => rock_or_log(&mut rng),
                        2 | 3 if !pools.art_trees || pools.pine_art => {
                            (PropKind::Pine, pick(&pools.pine, &mut rng))
                        }
                        4 => (PropKind::Bush, pick(&pools.bush, &mut rng)),
                        _ => (PropKind::Oak, pick(&pools.oak, &mut rng)),
                    }
                };
                let scale = if small { rng.range(0.75, 0.9) } else { rng.range(0.88, 1.12) };
                add(&mut props, kind, sprite, foot, scale, &mut rng);
            }
        }
    }
    props.sort_by(|a, b| a.foot.y.total_cmp(&b.foot.y));
    (props, chimney)
}

impl Prop {
    pub fn sway(&self) -> f32 {
        self.kind.sway()
    }
}
