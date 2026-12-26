//! How change 26 looks: flasks, puddles, roots, thorn trees and skeletons,
//! drawn in code, and stand-in shapes for the three heroes until their sheets
//! are imported. Looks only; the rules are in alchemy.rs.

use crate::alchemy::*;
use crate::battle::*;
use crate::data::*;
use crate::draw::*;
use crate::map::PERSPECTIVE;
use macroquad::prelude::*;

const BREW: Color = Color::new(0.20, 0.78, 0.74, 1.0);
const BARK: Color = Color::new(0.42, 0.27, 0.15, 1.0);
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
        // Thrown in an arc.
        let p = f.pos - vec2(0.0, (k * std::f32::consts::PI).sin() * (14.0 + whole * 0.12));
        let up = Vec2::from_angle(time * 9.0);
        let neck = p + up * 7.5;
        draw_line(p.x, p.y, neck.x, neck.y, 5.0, INK);
        draw_line(p.x, p.y, neck.x, neck.y, 2.6, Color::new(0.86, 0.95, 0.95, 1.0));
        let cork = p + up * 8.5;
        draw_circle(cork.x, cork.y, 2.2, Color::new(0.68, 0.45, 0.25, 1.0));
        draw_circle(p.x, p.y, 6.2, INK);
        draw_circle(p.x, p.y, 4.8, brew(f.mix));
        draw_circle(p.x - 1.6, p.y - 1.8, 1.4, see(WHITE, 0.85));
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
            let sway = (time * 1.6 + p.x).sin() * 0.05;
            let limb = |from: Vec2, ang: f32, len: f32, w: f32| {
                let to = from + Vec2::from_angle(ang + sway) * len;
                draw_line(from.x, from.y, to.x, to.y, w + 2.0, INK);
                draw_line(from.x, from.y, to.x, to.y, w, BARK);
                to
            };
            let top = limb(p, -1.57, 13.0, 5.0);
            for (a, l) in [(-2.5, 10.0), (-1.9, 13.0), (-1.2, 13.0), (-0.6, 10.0)] {
                let tip = limb(top, a, l, 2.4);
                draw_circle(tip.x, tip.y, 4.4, INK);
                draw_circle(tip.x, tip.y, 3.2, if u.flash > 0.0 { WHITE } else { LEAF });
                // Thorns.
                let mid = top.lerp(tip, 0.55);
                draw_line(mid.x, mid.y, mid.x + 3.0, mid.y - 3.5, 1.4, BONE);
            }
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
            let c = brew(*mix);
            for i in 0..8 {
                let d = Vec2::from_angle(i as f32 * 0.785 + 0.3) * (6.0 + 22.0 * k);
                let q = p + vec2(d.x, d.y * PERSPECTIVE - (k * std::f32::consts::PI).sin() * 9.0);
                draw_circle(q.x, q.y, 3.4 * a + 0.6, see(if i % 2 == 0 { c } else { WHITE }, a));
            }
        }
        EffectKind::Roots => {
            for i in 0..5 {
                let x = p.x + (i as f32 - 2.0) * 6.0;
                let h = (k * std::f32::consts::PI).sin() * (12.0 + (i % 2) as f32 * 5.0);
                draw_line(x, p.y + 4.0, x + 3.0, p.y + 4.0 - h, 4.0, see(INK, a));
                draw_line(x, p.y + 4.0, x + 3.0, p.y + 4.0 - h, 2.2, see(BARK, a));
            }
        }
        EffectKind::Grow => {
            draw_ellipse_lines(p.x, p.y, 8.0 + 18.0 * k, (8.0 + 18.0 * k) * PERSPECTIVE, 0.0, 2.5, see(LEAF, a));
        }
        EffectKind::Rise => {
            draw_circle(p.x, p.y - 8.0 - 14.0 * k, 7.0 * a + 2.0, Color::new(0.45, 1.0, 0.35, 0.45 * a));
            draw_ellipse_lines(p.x, p.y, 12.0, 12.0 * PERSPECTIVE, 0.0, 2.0, Color::new(0.45, 1.0, 0.35, a));
        }
        _ => return false,
    }
    true
}

/// The ring under a monster that roots hold.
pub fn draw_rooted(e: &Enemy) {
    if e.root > 0.0 {
        let (r, y) = (e.radius(), e.pos.y + e.radius() * 0.7);
        for i in 0..4 {
            let x = e.pos.x + (i as f32 - 1.5) * r * 0.6;
            draw_line(x, y + 3.0, x + 2.0, y - r * 0.55, 3.6, INK);
            draw_line(x, y + 3.0, x + 2.0, y - r * 0.55, 2.0, BARK);
        }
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

/// What they wear, over the stand-in ball.
pub fn wear(k: CardKind, p: Vec2, r: f32) {
    match k {
        CardKind::Alchemist => {
            draw_rectangle(p.x - r, p.y - r * 1.05, r * 2.0, r * 0.55, Color::new(0.45, 0.28, 0.16, 1.0));
            for sx in [-0.42, 0.42] {
                draw_circle(p.x + sx * r, p.y - r * 0.68, r * 0.36, GILT);
                draw_circle(p.x + sx * r, p.y - r * 0.68, r * 0.22, BREW);
            }
        }
        CardKind::Druid => {
            for sx in [-1.0, 1.0] {
                let b = p + vec2(sx * r * 0.5, -r * 0.8);
                let t = b + vec2(sx * r * 0.5, -r * 0.8);
                draw_line(b.x, b.y, t.x, t.y, r * 0.2, BARK);
                draw_line(t.x, t.y, t.x - sx * r * 0.35, t.y - r * 0.3, r * 0.15, BARK);
            }
            draw_rectangle(p.x - r * 0.95, p.y - r * 1.0, r * 1.9, r * 0.45, BARK);
        }
        CardKind::Necromancer => {
            draw_circle(p.x, p.y - r * 0.75, r * 0.62, BONE);
            for sx in [-1.0, 1.0] {
                draw_circle(p.x + sx * r * 0.85, p.y - r * 0.75, r * 0.3, BONE);
                draw_circle(p.x + sx * r * 0.24, p.y - r * 0.72, r * 0.15, Color::new(0.35, 0.85, 0.30, 1.0));
            }
        }
        _ => {}
    }
}

/// On a card, until each has its own card front: standing on `foot`, `h` tall.
pub fn card_picture(k: CardKind, foot: Vec2, h: f32, dim: bool) {
    let r = h * 0.36;
    let c = foot - vec2(0.0, r);
    let kind = UnitKind::Hero(k);
    if !crate::sprites::draw_icon(kind, c, r) {
        draw_hero_shape(kind, c, r, vec2(0.0, 1.0), 0.0);
    }
    if dim {
        draw_circle(c.x, c.y, r * 1.1, Color::new(0.88, 0.82, 0.68, 0.45));
    }
}
