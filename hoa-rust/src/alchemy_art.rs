//! How change 26 looks: flasks, puddles, roots, thorn trees and skeletons. The
//! flask, the splash, the branches and the ghosts are the designer's drawings
//! (tools/import_alchemy_art.py); puddles and skeletons are drawn in code. The
//! three heroes are in hero_sheets.rs. Looks only; the rules are in alchemy.rs.

use crate::alchemy::*;
use crate::alchemy_table::{BRANCHES, FLASK, GHOSTS, SPLASH};
use crate::battle::*;
use crate::data::*;
use crate::draw::*;
use crate::map::PERSPECTIVE;
use macroquad::prelude::*;

/// Game pixels to one pixel of the art, as the heroes are drawn.
const ART: f32 = 68.0 / 256.0;

/// A row of equal frames, and the point in each that stands on the ground.
pub struct Strip {
    pub png: &'static [u8],
    pub frames: usize,
    pub cell: [f32; 2],
    pub foot: [f32; 2],
}

thread_local! {
    static TEX: std::cell::RefCell<Vec<(usize, Option<Texture2D>)>> = const { std::cell::RefCell::new(Vec::new()) };
}

impl Strip {
    /// Draws a frame standing on `at`, `size` times as big as the heroes' art.
    pub fn draw(&'static self, frame: usize, at: Vec2, size: f32, turn: f32, c: Color) {
        let key = self.png.as_ptr() as usize;
        TEX.with_borrow_mut(|v| {
            if !v.iter().any(|t| t.0 == key) {
                v.push((key, crate::sprites::load_png(self.png)));
            }
            let Some(tex) = v.iter().find(|t| t.0 == key).and_then(|t| t.1.as_ref()) else { return };
            let ([w, h], s) = (self.cell, ART * size);
            let foot = at - vec2(self.foot[0], self.foot[1]) * s;
            draw_texture_ex(tex, foot.x, foot.y, c, DrawTextureParams {
                dest_size: Some(vec2(w, h) * s),
                source: Some(Rect::new(w * frame.min(self.frames - 1) as f32, 0.0, w, h)),
                rotation: turn,
                pivot: Some(at),
                ..Default::default()
            });
        });
    }
}

const BREW: Color = Color::new(0.20, 0.78, 0.74, 1.0);
const LEAF: Color = Color::new(0.40, 0.66, 0.22, 1.0);
const BONE: Color = Color::new(0.93, 0.90, 0.80, 1.0);

fn see(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, c.a * a)
}

/// A brew takes the colour of the spell in it.
fn brew(mix: Option<CardKind>) -> Color {
    mix.map(spell_color).unwrap_or(BREW)
}

/// Under everyone's feet.
pub fn draw_puddles(a: &Alchemy, time: f32) {
    for p in &a.puddles {
        let c = brew(p.mix);
        let grow = ((PUDDLE.1 - p.left) / 0.2).clamp(0.3, 1.0);
        let fade = (p.left / 0.6).clamp(0.0, 1.0);
        let (rx, ry) = (p.reach * grow, p.reach * grow * PERSPECTIVE);
        draw_ellipse(p.pos.x, p.pos.y, rx, ry, 0.0, see(c, 0.32 * fade));
        draw_ellipse(p.pos.x - rx * 0.1, p.pos.y - ry * 0.1, rx * 0.7, ry * 0.66, 0.0, see(c, 0.28 * fade));
        draw_ellipse_lines(p.pos.x, p.pos.y, rx, ry, 0.0, 2.0, see(c, 0.75 * fade));
        for i in 0..5 {
            let s = i as f32 * 2.4 + p.pos.x;
            let k = (time * 0.9 + i as f32 * 0.37).fract();
            let q = p.pos + vec2(s.cos() * rx * 0.62, s.sin() * ry * 0.62 - k * 5.0);
            draw_circle_lines(q.x, q.y, 1.2 + k * 2.4, 1.2, see(WHITE, 0.7 * (1.0 - k) * fade));
        }
    }
}

pub fn draw_flasks(a: &Alchemy, time: f32) {
    for f in &a.flasks {
        let whole = f.from.distance(f.to).max(1.0);
        let k = (f.from.distance(f.pos) / whole).clamp(0.0, 1.0);
        // From the raised hand, in an arc.
        let hand = vec2(if f.to.x < f.from.x { -5.0 } else { 5.0 }, -14.0) * (1.0 - k);
        let p = f.pos + hand - vec2(0.0, (k * std::f32::consts::PI).sin() * (10.0 + whole * 0.12));
        if let Some(m) = f.mix {
            draw_circle(p.x, p.y, 8.5, see(spell_color(m), 0.55));
        }
        FLASK.draw(0, p, 1.0, time * 11.0 * if f.to.x < f.from.x { -1.0 } else { 1.0 }, WHITE);
    }
}

/// The spell in an Alchemist's next flask, as a dot beside its head.
pub fn draw_mix(a: &Alchemy, u: &Unit) {
    if let Some(k) = a.mix_of(u.id) {
        draw_circle(u.pos.x + 13.0, u.pos.y - 24.0, 4.6, INK);
        draw_circle(u.pos.x + 13.0, u.pos.y - 24.0, 3.4, spell_color(k));
    }
}

pub fn draw_guard(u: &Unit) {
    if u.guard > 0.0 {
        let c = spell_color(CardKind::Endurance);
        draw_ellipse_lines(u.pos.x, u.pos.y - 9.0, 16.0, 17.0, 0.0, 2.0, see(c, 0.35 + 0.5 * u.guard / MIX_GUARD));
    }
}

/// A tree or a skeleton. `pos` is its feet.
pub fn draw_ally(u: &Unit, time: f32) {
    let UnitKind::Ally(kind) = u.kind else { return };
    let p = u.pos;
    draw_ellipse(p.x, p.y, 10.0, 4.0, 0.0, Color::new(0.0, 0.0, 0.0, 0.25));
    match kind {
        AllyKind::Tree => {
            // The drawn branches, fully grown.
            let sway = (time * 1.6 + p.x).sin() * 0.04;
            BRANCHES.draw(5, p, 1.15, sway, WHITE);
        }
        AllyKind::Skeleton => {
            // It fades in its last two seconds.
            let a = (u.life / 2.0).clamp(0.25, 1.0);
            let c = if u.flash > 0.0 { WHITE } else { BONE };
            let hop = (time * 7.0 + p.x).sin().abs() * 1.6;
            let h = p - vec2(0.0, 9.0 + hop);
            draw_circle(h.x, h.y, 9.4, see(INK, a));
            draw_circle(h.x, h.y, 7.8, see(c, a));
            draw_rectangle(h.x - 5.0, h.y + 4.0, 10.0, 6.0, see(INK, a));
            draw_rectangle(h.x - 4.0, h.y + 3.5, 8.0, 5.2, see(c, a));
            let look = if u.facing.x < 0.0 { -1.0 } else { 1.0 };
            for sx in [-3.2, 3.2] {
                draw_circle(h.x + sx + look, h.y - 0.5, 2.6, see(INK, a));
                draw_circle(h.x + sx + look, h.y - 0.5, 1.2, Color::new(0.45, 1.0, 0.35, a));
            }
            for i in -1..=1 {
                draw_line(h.x + i as f32 * 2.6, h.y + 5.0, h.x + i as f32 * 2.6, h.y + 8.5, 1.0, see(INK, a));
            }
        }
    }
    let gone = u.hp < u.max_hp;
    if gone {
        hp_bar(p + vec2(0.0, 5.0), 20.0, u.hp / u.max_hp, Color::new(0.55, 0.75, 0.40, 1.0));
    }
}

/// The effects of this change; false for any other.
pub fn draw_effect(e: &Effect) -> bool {
    let k = e.t / e.dur;
    let a = 1.0 - k;
    let p = e.pos;
    match &e.kind {
        EffectKind::Shatter(mix) => {
            SPLASH.draw((k * SPLASH.frames as f32) as usize, p + vec2(0.0, 9.0), 1.7, 0.0, WHITE);
            if let Some(m) = mix {
                draw_ellipse_lines(p.x, p.y, 14.0 + 22.0 * k, (14.0 + 22.0 * k) * PERSPECTIVE, 0.0, 3.0, see(spell_color(*m), a));
            }
        }
        EffectKind::Grow => {
            draw_ellipse_lines(p.x, p.y, 8.0 + 18.0 * k, (8.0 + 18.0 * k) * PERSPECTIVE, 0.0, 2.5, see(LEAF, a));
        }
        EffectKind::Rise => {
            GHOSTS.draw((k * GHOSTS.frames as f32) as usize, p + vec2(0.0, 6.0), 1.0, 0.0, WHITE);
        }
        _ => return false,
    }
    true
}

/// The branches around a monster that roots hold: they grow, stay, and wither
/// as the hold ends.
pub fn draw_rooted(e: &Enemy) {
    if e.root > 0.0 {
        let f = if e.root > 0.35 { ((ROOT - e.root) * 20.0).min(5.0) } else { 5.0 + (0.35 - e.root) / 0.35 * 6.0 };
        let at = vec2(e.pos.x, e.pos.y + e.radius() * 0.8);
        BRANCHES.draw(f as usize, at, (e.radius() / 10.0).clamp(0.9, 2.2), 0.0, WHITE);
    }
}

/// Body colour of the three heroes, for shapes and marks.
pub fn body(k: CardKind) -> Option<Color> {
    Some(match k {
        CardKind::Alchemist => Color::new(0.50, 0.24, 0.60, 1.0),
        CardKind::Druid => Color::new(0.80, 0.42, 0.16, 1.0),
        CardKind::Necromancer => Color::new(0.10, 0.32, 0.36, 1.0),
        _ => return None,
    })
}
