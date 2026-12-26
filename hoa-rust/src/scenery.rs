//! What a stage looks like: its ground (the painted Fase 1 picture, or one
//! painted from the terrain letters by ground.rs), the Arcana wells and the
//! trees, stones and other props standing on it.
//!
//! Props are sprites, so they can sway, fade and be sorted with the units.
//! Their pictures are listed in src/prop_art.rs (written by
//! tools/import_props.py). None of this touches what is blocked.

use crate::ground;
use crate::map::*;
use crate::prop_art::{PROP_ART, PropArtDef};
use crate::rng::Rng;
use crate::stages::{StageMap, Theme};
use macroquad::prelude::*;

/// The Fase 1 ground, 1120 x 895, drawn at 800 x 640. Its wells are painted in.
static FASE1_PNG: &[u8] = include_bytes!("../assets/fase1_ground.png");
/// One Arcana well for every other stage, 2 px per game pixel, centred.
static WELL_PNG: &[u8] = include_bytes!("../assets/well.png");

/// How far the top of a prop leans at most, in radians, from its name.
fn sway_of(name: &str) -> f32 {
    match name.split('_').next().unwrap_or("") {
        "tree" | "apple" => 0.035,
        "bush" | "eye" => 0.045,
        "reeds" => 0.07,
        "mushroom" | "bare" => 0.012,
        _ => 0.0,
    }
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
    /// A tree: butterflies live around these.
    pub leafy: bool,
    pub sprite: usize,
    pub foot: Vec2,
    pub scale: f32,
    pub flip: bool,
    pub phase: f32,
    pub speed: f32,
    pub sway: f32,
}

pub struct Scenery {
    pub theme: Theme,
    ground: Option<Texture2D>,
    /// None on the painted map, which has its own.
    well: Option<Texture2D>,
    wells: [Vec2; 3],
    /// A soft white dot that fades to clear, for glows, shadows and smoke.
    pub soft: Texture2D,
    pub sprites: Vec<Sprite>,
    /// Sorted by foot y, top of the screen first.
    pub props: Vec<Prop>,
    /// Points on the water, with the way it flows there.
    pub water: Vec<(Vec2, Vec2)>,
    /// Points on the slime, the tar or the void.
    pub pools: Vec<Vec2>,
    /// Where smoke rises.
    pub chimneys: Vec<Vec2>,
}

impl Scenery {
    pub fn new(map: &StageMap) -> Self {
        let img = if map.painted {
            Image::from_file_with_format(FASE1_PNG, Some(ImageFormat::Png)).ok()
        } else {
            Some(Image { bytes: ground::paint(map), width: ground::W as u16, height: ground::H as u16 })
        };
        let smooth = |img: &Image| {
            let t = Texture2D::from_image(img);
            t.set_filter(FilterMode::Linear);
            t
        };
        let (water, pools) = match &img {
            Some(img) if map.painted => (water_from_image(img), Vec::new()),
            _ => {
                let [w, p] = ground::liquid_points(map);
                (w, p.into_iter().map(|(p, _)| p).collect())
            }
        };
        let well = Image::from_file_with_format(WELL_PNG, Some(ImageFormat::Png)).ok().filter(|_| !map.painted);

        let mut rng = Rng::new(0xF15E_0001);
        let mut slots: Vec<Option<usize>> = vec![None; PROP_ART.len()];
        let (mut sprites, mut props, mut chimneys) = (Vec::new(), Vec::new(), Vec::new());
        for p in &map.props {
            let def = &PROP_ART[p.art];
            if slots[p.art].is_none() {
                let Some(s) = art_sprite(def) else { continue };
                slots[p.art] = Some(sprites.len());
                sprites.push(s);
            }
            let sprite = slots[p.art].unwrap();
            if let Some(c) = def.chimney {
                let s = &sprites[sprite];
                let mut top = vec2(c[0], c[1]) * (def.draw_height / s.tex.height()) - s.pivot;
                top.x *= if p.flip { -1.0 } else { 1.0 };
                chimneys.push(p.foot + top * p.scale);
            }
            props.push(Prop {
                leafy: def.name.contains("tree"),
                sprite,
                foot: p.foot,
                scale: p.scale,
                flip: p.flip,
                phase: p.foot.x * 0.13 + p.foot.y * 0.07 + rng.range(0.0, 1.0),
                speed: rng.range(1.6, 2.4),
                sway: sway_of(def.name),
            });
        }
        Scenery {
            theme: map.theme,
            ground: img.as_ref().map(smooth),
            well: well.as_ref().map(smooth),
            wells: map.wells,
            soft: soft_dot(),
            sprites,
            props,
            water,
            pools,
            chimneys,
        }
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
        if let Some(t) = &self.ground {
            let size = Some(vec2(VIEW_W, VIEW_H));
            draw_texture_ex(t, 0.0, 0.0, WHITE, DrawTextureParams { dest_size: size, ..Default::default() });
        }
        if let Some(t) = &self.well {
            let size = t.size() / 2.0;
            for w in self.wells {
                let at = w - size / 2.0;
                draw_texture_ex(t, at.x, at.y, WHITE, DrawTextureParams { dest_size: Some(size), ..Default::default() });
            }
        }
    }

    pub fn draw_shadows(&self) {
        for p in &self.props {
            let s = &self.sprites[p.sprite];
            let sh = s.shadow * p.scale;
            // Light from the top left, so shadows fall a little to the right.
            let c = p.foot + vec2(sh.x * 0.25, -sh.y * 0.15);
            self.soft_at(c, sh * 1.25, Color::new(0.02, 0.06, 0.03, 0.38));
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

/// The way the painted river runs at `p`: down the long stretch, then right.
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

fn art_sprite(def: &PropArtDef) -> Option<Sprite> {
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
    Some(Sprite { tex, size, pivot, shadow })
}
