//! How change 27 looks: the thrown card, the blunderbuss, the stars and the
//! crystals. Until the three heroes' own sheets are in, `wear` dresses the
//! plain shape as each of them. Looks only; the rules are in jester.rs.

use crate::battle::*;
use crate::data::*;
use crate::draw::*;
use crate::jester::PIRATE_CONE;
use crate::map::PERSPECTIVE;
use macroquad::prelude::*;

const PINK: Color = Color::new(0.86, 0.22, 0.50, 1.0);
const TEAL: Color = Color::new(0.16, 0.62, 0.66, 1.0);
const NAVY: Color = Color::new(0.16, 0.20, 0.36, 1.0);
const LEATHER: Color = Color::new(0.50, 0.31, 0.16, 1.0);
const GOLD: Color = Color::new(0.98, 0.80, 0.28, 1.0);
const STEEL: Color = Color::new(0.80, 0.84, 0.90, 1.0);

fn see(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, c.a * a)
}

pub fn body(k: CardKind) -> Option<Color> {
    Some(match k {
        CardKind::Jester => Color::new(0.97, 0.80, 0.66, 1.0),
        CardKind::Pirate => Color::new(0.90, 0.66, 0.48, 1.0),
        CardKind::Outlaw => Color::new(0.30, 0.30, 0.38, 1.0),
        _ => return None,
    })
}

/// A triangle with a dark edge.
fn cut(a: Vec2, b: Vec2, c: Vec2, col: Color) {
    let m = (a + b + c) / 3.0;
    let out = |p: Vec2| p + (p - m).normalize_or_zero() * 3.0;
    draw_triangle(out(a), out(b), out(c), INK);
    draw_triangle(a, b, c, col);
}

/// The hat and the weapon of each, over the plain shape.
pub fn wear(k: CardKind, p: Vec2, r: f32, facing: Vec2) {
    let side = if facing.x < 0.0 { -1.0 } else { 1.0 };
    let at = |x: f32, y: f32| p + vec2(x * side, y) * r;
    let bar = |a: Vec2, b: Vec2, w: f32, c: Color| {
        draw_line(a.x, a.y, b.x, b.y, w * r + 2.5, INK);
        draw_line(a.x, a.y, b.x, b.y, w * r, c);
    };
    let dot = |c: Vec2, s: f32, col: Color| {
        draw_circle(c.x, c.y, s * r + 1.3, INK);
        draw_circle(c.x, c.y, s * r, col);
    };
    match k {
        CardKind::Jester => {
            bar(at(0.8, 0.7), at(1.5, -0.7), 0.16, LEATHER);
            bar(at(1.2, -0.95), at(1.85, -0.65), 0.55, GOLD);
            // Two floppy horns with bells.
            cut(at(-0.95, -0.35), at(0.05, -0.75), at(-1.35, -1.55), PINK);
            cut(at(0.95, -0.35), at(-0.05, -0.75), at(1.1, -1.75), TEAL);
            dot(at(-1.35, -1.6), 0.2, GOLD);
            dot(at(1.1, -1.8), 0.2, GOLD);
            dot(at(0.4, 0.05), 0.12, INK);
            dot(at(-0.2, 0.05), 0.12, INK);
        }
        CardKind::Pirate => {
            bar(at(0.3, 0.45), at(1.5, 0.2), 0.3, STEEL);
            dot(at(1.6, 0.18), 0.27, INK);
            // A three-cornered hat, and a patch.
            cut(at(-1.35, -0.35), at(1.35, -0.35), at(0.0, -1.55), NAVY);
            bar(at(-1.2, -0.42), at(1.2, -0.42), 0.12, GOLD);
            dot(at(0.0, -0.85), 0.2, WHITE);
            dot(at(0.4, 0.05), 0.22, INK);
            dot(at(-0.25, 0.05), 0.1, INK);
        }
        CardKind::Outlaw => {
            // The skin between hat and mask, then the wide hat.
            draw_rectangle(p.x - r * 0.75, p.y - r * 0.3, r * 1.5, r * 0.45, Color::new(0.95, 0.78, 0.62, 1.0));
            dot(at(0.35, -0.06), 0.1, INK);
            dot(at(-0.25, -0.06), 0.1, INK);
            cut(at(-0.7, -0.45), at(0.7, -0.45), at(0.0, -1.7), LEATHER);
            bar(at(-1.5, -0.45), at(1.5, -0.45), 0.24, LEATHER);
            star(at(1.25, 0.45), r * 0.42, 0.4);
        }
        _ => {}
    }
}

/// A throwing star, turned by `turn`.
fn star(c: Vec2, r: f32, turn: f32) {
    for (g, col) in [(1.8, INK), (0.0, STEEL)] {
        for i in 0..4 {
            let a = Vec2::from_angle(turn + i as f32 * std::f32::consts::FRAC_PI_2);
            let b = a.perp() * (r * 0.34 + g);
            draw_triangle(c + a * (r + g), c + b, c - b, col);
        }
    }
    draw_circle(c.x, c.y, r * 0.2, INK);
}

/// True when the projectile is one of this line's.
pub fn draw_projectile(p: &Projectile, time: f32) -> bool {
    match p.kind {
        ProjKind::Star => star(p.pos, 6.5, time * 22.0),
        ProjKind::Card(k) => {
            let turn = time * 16.0;
            let face = if k.is_spell() { spell_color(k) } else { unit_color(UnitKind::Hero(k)) };
            for (w, h, c) in [(15.0, 20.0, INK), (12.0, 17.0, Color::new(0.97, 0.92, 0.80, 1.0)), (7.5, 9.0, face)] {
                draw_rectangle_ex(p.pos.x, p.pos.y, w, h, DrawRectangleParams { offset: vec2(0.5, 0.5), rotation: turn, color: c });
            }
        }
        _ => return false,
    }
    true
}

/// True when the effect is one of this line's.
pub fn draw_effect(e: &Effect) -> bool {
    let k = (e.t / e.dur).clamp(0.0, 1.0);
    let a = 1.0 - k;
    match e.kind {
        EffectKind::Blast(dir, range) => {
            // The cone on the ground, as wide as it hits.
            let flat = vec2(dir.x, dir.y / PERSPECTIVE);
            let mid = flat.y.atan2(flat.x);
            let half = (PIRATE_CONE / 2.0).to_radians();
            let edge = |t: f32, reach: f32| {
                let v = Vec2::from_angle(mid - half + 2.0 * half * t) * reach;
                e.pos + vec2(v.x, v.y * PERSPECTIVE)
            };
            let reach = range * (0.45 + 0.55 * k.sqrt());
            for i in 0..8 {
                let (s, t) = (i as f32 / 8.0, (i + 1) as f32 / 8.0);
                draw_triangle(e.pos, edge(s, reach), edge(t, reach), Color::new(1.0, 0.72, 0.30, 0.34 * a));
            }
            for i in 0..9 {
                let q = edge(((i * 5) % 9) as f32 / 8.0, reach * (0.72 + 0.035 * i as f32));
                draw_circle(q.x, q.y, 2.6, see(INK, a));
            }
            let m = e.pos + dir * 20.0 - vec2(0.0, 8.0);
            draw_circle(m.x, m.y, 5.0 + 9.0 * k, Color::new(1.0, 0.95, 0.75, 0.8 * a));
        }
        EffectKind::Loot(n) => {
            let y = e.pos.y - k * 20.0;
            crate::ui::sign("gem", vec2(e.pos.x - 7.0, y - 5.0), 13.0, see(WHITE, (a * 2.0).min(1.0)));
            text_outline(&format!("+{n}"), e.pos.x + 8.0, y, 15.0, Color::new(1.0, 0.88, 0.45, (a * 2.0).min(1.0)));
        }
        _ => return false,
    }
    true
}
