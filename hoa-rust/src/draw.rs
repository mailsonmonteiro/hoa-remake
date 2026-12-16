//! Placeholder art: everything is drawn from shapes in the original's
//! "round ball with big eyes and one prop" style. The real sprites can
//! replace these functions later.

use crate::battle::*;
use crate::data::*;
use crate::map::*;
use macroquad::prelude::*;

pub const INK: Color = Color::new(0.12, 0.09, 0.07, 1.0);
pub const PARCHMENT: Color = Color::new(0.94, 0.87, 0.70, 1.0);
pub const WOOD: Color = Color::new(0.36, 0.23, 0.13, 1.0);
pub const WOOD_DARK: Color = Color::new(0.24, 0.15, 0.08, 1.0);
pub const ARCANE: Color = Color::new(0.30, 0.62, 1.0, 1.0);
pub const GILT: Color = Color::new(0.98, 0.78, 0.25, 1.0);
pub const GRASS: Color = Color::new(0.40, 0.66, 0.30, 1.0);

pub fn text(s: &str, x: f32, y: f32, size: f32, c: Color) {
    draw_text(s, x, y, size, c);
}

pub fn text_c(s: &str, cx: f32, y: f32, size: f32, c: Color) {
    let m = measure_text(s, None, size as u16, 1.0);
    draw_text(s, cx - m.width / 2.0, y, size, c);
}

pub fn text_outline(s: &str, cx: f32, y: f32, size: f32, c: Color) {
    let m = measure_text(s, None, size as u16, 1.0);
    let x = cx - m.width / 2.0;
    for (dx, dy) in [(-1.5, 0.0), (1.5, 0.0), (0.0, -1.5), (0.0, 1.5)] {
        draw_text(s, x + dx, y + dy, size, INK);
    }
    draw_text(s, x, y, size, c);
}

/// Immediate-mode button. Returns true when clicked this frame.
pub fn button(r: Rect, label: &str, mouse: Vec2, clicked: bool, enabled: bool) -> bool {
    let hover = enabled && r.contains(mouse);
    let base = if !enabled {
        Color::new(0.45, 0.40, 0.35, 1.0)
    } else if hover {
        Color::new(0.62, 0.42, 0.22, 1.0)
    } else {
        Color::new(0.50, 0.33, 0.17, 1.0)
    };
    draw_rectangle(r.x, r.y + 3.0, r.w, r.h, WOOD_DARK);
    draw_rectangle(r.x, r.y, r.w, r.h, base);
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, INK);
    let size = if r.h < 26.0 { 16.0 } else { 20.0 };
    let tc = if enabled { PARCHMENT } else { Color::new(0.75, 0.70, 0.62, 1.0) };
    text_c(label, r.x + r.w / 2.0, r.y + r.h / 2.0 + size * 0.3, size, tc);
    hover && clicked
}

pub fn panel(r: Rect) {
    draw_rectangle(r.x + 4.0, r.y + 4.0, r.w, r.h, Color::new(0.0, 0.0, 0.0, 0.35));
    draw_rectangle(r.x, r.y, r.w, r.h, PARCHMENT);
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 4.0, WOOD);
}

// ------------------------------------------------------------------ map

pub fn draw_map(obstacles: &[Obstacle], time: f32) {
    draw_rectangle(0.0, 0.0, VIEW_W, VIEW_H, GRASS);
    // Grass speckles.
    for i in 0..170 {
        let x = ((i * 97) % 800) as f32;
        let y = ((i * 53 + (i / 7) * 31) % 640) as f32;
        draw_circle(x, y, 2.0, Color::new(0.35, 0.60, 0.26, 1.0));
    }
    // Light dirt where the river can be crossed (the gap at y 120-160).
    draw_rectangle(420.0, 118.0, 80.0, 44.0, Color::new(0.85, 0.74, 0.50, 1.0));
    let bank = Color::new(0.80, 0.72, 0.48, 1.0);
    let water = Color::new(0.20, 0.50, 0.85, 1.0);
    for o in obstacles.iter().filter(|o| o.kind == ObstacleKind::River) {
        let r = o.rect;
        draw_rectangle(r.x - 3.0, r.y - 3.0, r.w + 6.0, r.h + 6.0, bank);
    }
    for o in obstacles.iter().filter(|o| o.kind == ObstacleKind::River) {
        let r = o.rect;
        draw_rectangle(r.x, r.y, r.w, r.h, water);
        let mut y = r.y.max(0.0) + ((time * 30.0) % 24.0);
        while y < r.y + r.h - 4.0 {
            draw_line(r.x + 8.0, y, r.x + 20.0, y + 2.0, 2.0, Color::new(0.55, 0.78, 1.0, 0.8));
            y += 24.0;
        }
    }
    // Props: each collision rectangle drawn as a clump of trees and rocks.
    for (n, o) in obstacles.iter().filter(|o| o.kind == ObstacleKind::Prop).enumerate() {
        let r = o.rect;
        draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.20, 0.42, 0.20, 1.0));
        let step = 24.0;
        let mut yy = r.y + 12.0;
        let mut k = n;
        while yy < r.y + r.h + 4.0 {
            let mut xx = r.x + 12.0;
            while xx < r.x + r.w + 4.0 {
                let rad = (r.w.min(r.h) * 0.5).min(14.0).max(7.0);
                let p = vec2(xx.min(r.x + r.w - rad * 0.6), yy.min(r.y + r.h - rad * 0.6));
                if k % 5 == 3 {
                    draw_circle(p.x, p.y, rad + 1.5, INK);
                    draw_circle(p.x, p.y, rad, Color::new(0.55, 0.55, 0.58, 1.0));
                    draw_circle(p.x - rad * 0.3, p.y - rad * 0.3, rad * 0.4, Color::new(0.68, 0.68, 0.70, 1.0));
                } else {
                    draw_circle(p.x, p.y, rad + 1.5, INK);
                    draw_circle(p.x, p.y, rad, Color::new(0.16, 0.45, 0.20, 1.0));
                    draw_circle(p.x - rad * 0.3, p.y - rad * 0.3, rad * 0.5, Color::new(0.24, 0.56, 0.26, 1.0));
                }
                k += 1;
                xx += step;
            }
            yy += step;
        }
    }
    // Checkpoints where monsters appear.
    for p in spawn_points() {
        draw_ellipse(p.x, p.y, 13.0, 9.0, 0.0, Color::new(0.35, 0.12, 0.30, 0.55));
        draw_ellipse_lines(p.x, p.y, 13.0, 9.0, 0.0, 2.0, Color::new(0.85, 0.3, 0.6, 0.8));
    }
}

/// Attack range ellipse, flattened by the camera's perspective.
pub fn draw_range(c: Vec2, range: f32, fill: f32, line: f32) {
    draw_ellipse(c.x, c.y, range, range * PERSPECTIVE, 0.0, Color::new(1.0, 1.0, 1.0, fill));
    draw_ellipse_lines(c.x, c.y, range, range * PERSPECTIVE, 0.0, 1.5, Color::new(1.0, 1.0, 1.0, line));
}

pub fn draw_ring(r: &Ring, time: f32, highlight: bool) {
    let frac = r.arcana as f32 / RING_ARCANA as f32;
    let pulse = (time * 3.0).sin() * 1.5;
    let (w, h) = (RING_HALF.x, RING_HALF.y);
    draw_ellipse(r.pos.x, r.pos.y, w, h, 0.0, Color::new(0.30, 0.62, 1.0, 0.18 + 0.3 * frac));
    draw_ellipse_lines(r.pos.x, r.pos.y, w + pulse * 0.3, h + pulse * 0.2, 0.0, 4.0, GILT);
    draw_ellipse_lines(r.pos.x, r.pos.y, w - 6.0, h - 4.0, 0.0, 1.5, Color::new(1.0, 0.9, 0.5, 0.8));
    if highlight {
        draw_ellipse_lines(r.pos.x, r.pos.y, w + 6.0 + pulse, h + 5.0 + pulse, 0.0, 3.0, WHITE);
    }
    text_outline(&format!("{}", r.arcana), r.pos.x, r.pos.y + h + 16.0, 16.0, Color::new(0.75, 0.88, 1.0, 1.0));
}

// --------------------------------------------------------------- actors

fn ball(pos: Vec2, r: f32, body: Color, facing: Vec2, flash: f32) {
    draw_ellipse(pos.x, pos.y + r * 0.85, r * 0.9, r * 0.3, 0.0, Color::new(0.0, 0.0, 0.0, 0.25));
    draw_circle(pos.x, pos.y, r + 2.5, INK);
    let c = if flash > 0.0 { WHITE } else { body };
    draw_circle(pos.x, pos.y, r, c);
    draw_circle(pos.x - r * 0.35, pos.y - r * 0.4, r * 0.28, Color::new(1.0, 1.0, 1.0, 0.35));
    let look = facing.normalize_or_zero() * r * 0.12;
    for sx in [-1.0, 1.0] {
        let e = pos + vec2(sx * r * 0.34, -r * 0.05);
        draw_circle(e.x, e.y, r * 0.27, WHITE);
        draw_circle(e.x + look.x, e.y + look.y, r * 0.14, INK);
    }
}

pub fn hp_bar(pos: Vec2, w: f32, frac: f32, color: Color) {
    let frac = frac.clamp(0.0, 1.0);
    draw_rectangle(pos.x - w / 2.0 - 1.0, pos.y - 1.0, w + 2.0, 6.0, INK);
    draw_rectangle(pos.x - w / 2.0, pos.y, w * frac, 4.0, color);
}

pub fn unit_color(kind: UnitKind) -> Color {
    match kind {
        UnitKind::Summoner => Color::new(0.66, 0.86, 1.0, 1.0),
        UnitKind::Hero(CardKind::Archer) => Color::new(0.42, 0.74, 0.32, 1.0),
        UnitKind::Hero(CardKind::Warrior) => Color::new(0.85, 0.62, 0.45, 1.0),
        UnitKind::Hero(CardKind::Mage) => Color::new(0.62, 0.52, 0.90, 1.0),
        UnitKind::Hero(_) => Color::new(0.96, 0.95, 0.90, 1.0),
    }
}

pub fn draw_hero_icon(kind: UnitKind, pos: Vec2, r: f32, facing: Vec2, flash: f32) {
    let body = unit_color(kind);
    // Props behind the body.
    match kind {
        UnitKind::Hero(CardKind::Archer) => {
            draw_line(pos.x + r * 0.9, pos.y - r, pos.x + r * 1.2, pos.y + r, 2.5, WOOD_DARK);
        }
        UnitKind::Hero(CardKind::Warrior) => {
            draw_line(pos.x + r * 0.9, pos.y + r * 0.4, pos.x + r * 1.5, pos.y - r * 1.1, 3.5, LIGHTGRAY);
            draw_circle(pos.x - r * 1.0, pos.y + r * 0.2, r * 0.55, Color::new(0.55, 0.20, 0.18, 1.0));
        }
        UnitKind::Hero(CardKind::Cleric) => {
            draw_line(pos.x + r * 1.0, pos.y + r, pos.x + r * 1.0, pos.y - r * 1.3, 3.0, WOOD);
            draw_circle(pos.x + r * 1.0, pos.y - r * 1.4, r * 0.35, ARCANE);
        }
        UnitKind::Summoner => {
            draw_line(pos.x - r * 1.2, pos.y + r * 0.6, pos.x - r * 1.5, pos.y - r * 1.2, 3.5, Color::new(0.75, 0.95, 1.0, 1.0));
        }
        _ => {}
    }
    ball(pos, r, body, facing, flash);
    // Props on top.
    match kind {
        UnitKind::Hero(CardKind::Archer) => {
            draw_triangle(
                vec2(pos.x - r * 1.05, pos.y - r * 0.25),
                vec2(pos.x + r * 1.05, pos.y - r * 0.25),
                vec2(pos.x, pos.y - r * 1.55),
                Color::new(0.18, 0.48, 0.18, 1.0),
            );
        }
        UnitKind::Hero(CardKind::Warrior) => {
            draw_rectangle(pos.x - r * 0.95, pos.y - r * 1.05, r * 1.9, r * 0.6, Color::new(0.62, 0.64, 0.70, 1.0));
            draw_rectangle_lines(pos.x - r * 0.95, pos.y - r * 1.05, r * 1.9, r * 0.6, 1.5, INK);
        }
        UnitKind::Hero(CardKind::Mage) => {
            draw_triangle(
                vec2(pos.x - r * 1.25, pos.y - r * 0.45),
                vec2(pos.x + r * 1.25, pos.y - r * 0.45),
                vec2(pos.x + r * 0.3, pos.y - r * 2.1),
                Color::new(0.45, 0.30, 0.16, 1.0),
            );
        }
        UnitKind::Hero(CardKind::Cleric) => {
            draw_triangle(
                vec2(pos.x - r * 1.05, pos.y - r * 0.15),
                vec2(pos.x + r * 1.05, pos.y - r * 0.15),
                vec2(pos.x, pos.y - r * 1.4),
                Color::new(0.88, 0.88, 0.84, 1.0),
            );
        }
        UnitKind::Summoner => {
            for i in 0..5 {
                let a = -2.6 + i as f32 * 0.32;
                let p = pos + vec2(a.cos(), a.sin()) * r * 0.95;
                draw_circle(p.x, p.y, r * 0.32, WHITE);
            }
        }
        _ => {}
    }
}

pub fn draw_unit(u: &Unit, selected: bool) {
    if selected && u.range > 0.0 && !u.is_worker() {
        draw_range(u.pos, u.range, 0.08, 0.5);
    }
    if u.curse_stacks > 0 {
        draw_circle_lines(u.pos.x, u.pos.y, u.radius() + 6.0, 2.0, Color::new(0.6, 0.2, 0.8, 0.8));
    }
    draw_hero_icon(u.kind, u.pos, u.radius(), u.facing, u.flash);
    let col = if u.is_summoner() { ARCANE } else { Color::new(0.35, 0.85, 0.35, 1.0) };
    hp_bar(u.pos + vec2(0.0, u.radius() + 7.0), if u.is_summoner() { 38.0 } else { 26.0 }, u.hp / u.max_hp, col);
}

pub fn enemy_color(k: EnemyKind) -> Color {
    match k {
        EnemyKind::Baby => Color::new(0.60, 0.90, 0.35, 1.0),
        EnemyKind::Fighter => Color::new(0.25, 0.72, 0.65, 1.0),
        EnemyKind::Demon => Color::new(0.86, 0.28, 0.25, 1.0),
    }
}

pub fn draw_enemy(e: &Enemy) {
    let r = e.radius();
    let squish = (e.phase).sin() * 0.08;
    let pos = e.pos + vec2(0.0, squish * r * 2.0);
    // Slimes are flatter balls.
    draw_ellipse(pos.x, pos.y + r * 0.8, r, r * 0.3, 0.0, Color::new(0.0, 0.0, 0.0, 0.25));
    draw_ellipse(pos.x, pos.y, r * (1.08 + squish) + 2.5, r * (0.92 - squish) + 2.5, 0.0, INK);
    let c = if e.flash > 0.0 { WHITE } else { enemy_color(e.kind) };
    draw_ellipse(pos.x, pos.y, r * (1.08 + squish), r * (0.92 - squish), 0.0, c);
    draw_circle(pos.x - r * 0.4, pos.y - r * 0.35, r * 0.25, Color::new(1.0, 1.0, 1.0, 0.4));
    for sx in [-1.0, 1.0] {
        let p = pos + vec2(sx * r * 0.33 + r * 0.1, -r * 0.05);
        draw_circle(p.x, p.y, r * 0.24, WHITE);
        draw_circle(p.x + r * 0.06, p.y, r * 0.12, INK);
    }
    match e.kind {
        EnemyKind::Fighter => {
            draw_line(pos.x + r * 0.9, pos.y, pos.x + r * 1.6, pos.y - r * 0.9, 3.0, LIGHTGRAY);
        }
        EnemyKind::Demon => {
            for sx in [-1.0, 1.0] {
                draw_triangle(
                    vec2(pos.x + sx * r * 0.5, pos.y - r * 0.7),
                    vec2(pos.x + sx * r * 0.2, pos.y - r * 0.8),
                    vec2(pos.x + sx * r * 0.7, pos.y - r * 1.4),
                    Color::new(0.30, 0.10, 0.10, 1.0),
                );
            }
        }
        _ => {}
    }
    if e.cursed() {
        draw_circle(pos.x, pos.y - r - 6.0, 3.5, Color::new(0.65, 0.25, 0.85, 1.0));
    }
    if e.hp < e.max_hp {
        hp_bar(pos + vec2(0.0, -r - 12.0), r * 2.0, e.hp / e.max_hp, Color::new(0.9, 0.25, 0.2, 1.0));
    }
}

pub fn draw_projectile(p: &Projectile) {
    match p.kind {
        ProjKind::Arrow => {
            let tail = p.pos - p.dir * 14.0;
            draw_line(tail.x, tail.y, p.pos.x, p.pos.y, 2.5, WOOD_DARK);
            draw_circle(p.pos.x, p.pos.y, 2.5, LIGHTGRAY);
        }
    }
}

pub fn draw_effect(e: &Effect) {
    let k = e.t / e.dur;
    let a = 1.0 - k;
    match &e.kind {
        EffectKind::Slash => {
            draw_line(e.pos.x - 10.0, e.pos.y - 10.0, e.pos.x + 10.0, e.pos.y + 10.0, 3.0, Color::new(1.0, 1.0, 1.0, a));
        }
        EffectKind::Pentagram => {
            let c = Color::new(0.75, 0.45, 1.0, a);
            let rad = 14.0;
            let pts: Vec<Vec2> = (0..5)
                .map(|i| {
                    let ang = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::TAU / 5.0;
                    e.pos + vec2(ang.cos() * rad, ang.sin() * rad * PERSPECTIVE)
                })
                .collect();
            for i in 0..5 {
                let (p, q) = (pts[i], pts[(i + 2) % 5]);
                draw_line(p.x, p.y, q.x, q.y, 2.0, c);
            }
            draw_ellipse_lines(e.pos.x, e.pos.y, rad + 2.0, (rad + 2.0) * PERSPECTIVE, 0.0, 1.5, c);
        }
        EffectKind::CurseArea => {
            let r = CURSE_RADIUS * (0.5 + 0.5 * k);
            draw_ellipse(e.pos.x, e.pos.y, r, r * PERSPECTIVE, 0.0, Color::new(0.6, 0.25, 0.8, 0.22 * a));
            draw_ellipse_lines(e.pos.x, e.pos.y, r, r * PERSPECTIVE, 0.0, 2.0, Color::new(0.75, 0.4, 1.0, a));
        }
        EffectKind::Thunder => {
            draw_circle(e.pos.x, e.pos.y, 100.0, Color::new(1.0, 0.95, 0.4, 0.25 * a));
            draw_circle_lines(e.pos.x, e.pos.y, 100.0 * (0.6 + 0.4 * k), 3.0, Color::new(1.0, 1.0, 0.6, a));
            // The clicked monster takes a second hit.
            draw_circle(e.pos.x, e.pos.y, 12.0 * a + 4.0, Color::new(1.0, 1.0, 0.7, a));
            let mut p = e.pos + vec2(0.0, -130.0);
            for i in 0..5 {
                let q = p + vec2(if i % 2 == 0 { 10.0 } else { -10.0 }, 26.0);
                draw_line(p.x, p.y, q.x, q.y, 4.0, Color::new(1.0, 1.0, 0.5, a));
                p = q;
            }
        }
        EffectKind::Heal => {
            for i in 0..3 {
                let y = e.pos.y - 10.0 - k * 30.0 - i as f32 * 8.0;
                let x = e.pos.x - 10.0 + i as f32 * 10.0;
                draw_rectangle(x - 1.5, y - 5.0, 3.0, 10.0, Color::new(1.0, 0.3, 0.35, a));
                draw_rectangle(x - 5.0, y - 1.5, 10.0, 3.0, Color::new(1.0, 0.3, 0.35, a));
            }
        }
        EffectKind::Buff(kind) => {
            let c = spell_color(*kind);
            draw_circle_lines(e.pos.x, e.pos.y, 14.0 + k * 22.0, 3.0, Color::new(c.r, c.g, c.b, a));
        }
        EffectKind::Puff(r) => {
            draw_circle(e.pos.x, e.pos.y, r * (1.0 + k), Color::new(1.0, 1.0, 1.0, 0.5 * a));
        }
        EffectKind::Text(s) => {
            text_outline(s, e.pos.x, e.pos.y - k * 18.0, 16.0, Color::new(0.7, 0.88, 1.0, a));
        }
        EffectKind::Sacrifice => {
            draw_circle(e.pos.x, e.pos.y - k * 30.0, 16.0 * a, Color::new(0.3, 0.6, 1.0, 0.6 * a));
        }
        EffectKind::Summon => {
            draw_circle_lines(e.pos.x, e.pos.y, 30.0 * (1.0 - k) + 10.0, 3.0, Color::new(0.6, 0.85, 1.0, a));
        }
    }
}

pub fn spell_color(k: CardKind) -> Color {
    match k {
        CardKind::Thunder => Color::new(0.98, 0.85, 0.2, 1.0),
        CardKind::Cure => Color::new(0.92, 0.3, 0.35, 1.0),
        CardKind::Endurance => Color::new(0.95, 0.55, 0.2, 1.0),
        CardKind::Curse => Color::new(0.6, 0.25, 0.8, 1.0),
        CardKind::EagleEyes => Color::new(0.25, 0.65, 0.95, 1.0),
        _ => GILT,
    }
}

fn spell_icon(k: CardKind, c: Vec2, s: f32) {
    let col = INK;
    match k {
        CardKind::Thunder => {
            for i in 0..3 {
                let x = c.x - s * 0.6 + i as f32 * s * 0.6;
                draw_line(x + 4.0, c.y - s * 0.7, x - 3.0, c.y, 3.0, col);
                draw_line(x - 3.0, c.y, x + 4.0, c.y, 3.0, col);
                draw_line(x + 4.0, c.y, x - 3.0, c.y + s * 0.7, 3.0, col);
            }
        }
        CardKind::Cure => {
            draw_circle(c.x - s * 0.25, c.y - s * 0.15, s * 0.32, col);
            draw_circle(c.x + s * 0.25, c.y - s * 0.15, s * 0.32, col);
            draw_triangle(vec2(c.x - s * 0.55, c.y - s * 0.05), vec2(c.x + s * 0.55, c.y - s * 0.05), vec2(c.x, c.y + s * 0.6), col);
            draw_rectangle(c.x + s * 0.5, c.y - s * 0.75, 3.0, 10.0, col);
            draw_rectangle(c.x + s * 0.5 - 3.5, c.y - s * 0.75 + 3.5, 10.0, 3.0, col);
        }
        CardKind::Endurance => {
            draw_circle(c.x, c.y - s * 0.5, s * 0.25, col);
            draw_line(c.x, c.y - s * 0.2, c.x, c.y + s * 0.3, 5.0, col);
            draw_line(c.x - s * 0.6, c.y - s * 0.5, c.x - s * 0.3, c.y - s * 0.05, 4.0, col);
            draw_line(c.x + s * 0.6, c.y - s * 0.5, c.x + s * 0.3, c.y - s * 0.05, 4.0, col);
            draw_line(c.x - s * 0.3, c.y - s * 0.05, c.x + s * 0.3, c.y - s * 0.05, 4.0, col);
            draw_line(c.x, c.y + s * 0.3, c.x - s * 0.3, c.y + s * 0.75, 4.0, col);
            draw_line(c.x, c.y + s * 0.3, c.x + s * 0.3, c.y + s * 0.75, 4.0, col);
        }
        CardKind::Curse => {
            draw_circle(c.x, c.y - s * 0.1, s * 0.55, col);
            draw_rectangle(c.x - s * 0.3, c.y + s * 0.3, s * 0.6, s * 0.35, col);
            draw_circle(c.x - s * 0.22, c.y - s * 0.12, s * 0.15, PARCHMENT);
            draw_circle(c.x + s * 0.22, c.y - s * 0.12, s * 0.15, PARCHMENT);
        }
        CardKind::EagleEyes => {
            draw_circle_lines(c.x, c.y, s * 0.7, 3.0, col);
            draw_circle_lines(c.x, c.y, s * 0.38, 3.0, col);
            draw_circle(c.x, c.y, s * 0.12, col);
        }
        _ => {}
    }
}

/// A card face. `rect` is the full card.
pub fn draw_card(card: &Card, r: Rect, affordable: bool, selected: bool) {
    let small = r.h < 80.0;
    draw_rectangle(r.x + 3.0, r.y + 3.0, r.w, r.h, Color::new(0.0, 0.0, 0.0, 0.35));
    draw_rectangle(r.x, r.y, r.w, r.h, WOOD);
    draw_rectangle(r.x + 3.0, r.y + 3.0, r.w - 6.0, r.h - 6.0, PARCHMENT);
    let border = if selected { GILT } else { INK };
    draw_rectangle_lines(r.x, r.y, r.w, r.h, if selected { 4.0 } else { 2.0 }, border);

    let name_size = if small { 13.0 } else { 15.0 };
    text_c(card.kind.name(), r.x + r.w / 2.0 + 6.0, r.y + (if small { 15.0 } else { 17.0 }), name_size, INK);

    let icon_c = vec2(r.x + r.w / 2.0, r.y + r.h * if small { 0.58 } else { 0.45 });
    let s = if small { 12.0 } else { 20.0 };
    if card.kind.is_hero() {
        draw_hero_icon(UnitKind::Hero(card.kind), icon_c, s * 0.8, vec2(0.0, 1.0), 0.0);
    } else {
        draw_circle(icon_c.x, icon_c.y, s * 1.05, spell_color(card.kind));
        spell_icon(card.kind, icon_c, s * 0.85);
    }

    if !small {
        if card.kind.is_hero() {
            let st = card.hero_stats();
            if st.dmg > 0.0 {
                text_c(&format!("HP {}  R {}", st.hp as i32, st.range as i32), r.x + r.w / 2.0, r.y + r.h - 22.0, 13.0, INK);
                text_c(&format!("D {}  {:.2}s", fmt_num(st.dmg), st.delay), r.x + r.w / 2.0, r.y + r.h - 9.0, 13.0, INK);
            } else {
                text_c(&format!("HP {}", st.hp as i32), r.x + r.w / 2.0, r.y + r.h - 22.0, 13.0, INK);
                text_c("+2 Arcana/5s", r.x + r.w / 2.0, r.y + r.h - 9.0, 13.0, INK);
            }
        } else {
            let words = card.kind.blurb();
            let (a, b) = split_two(words);
            text_c(a, r.x + r.w / 2.0, r.y + r.h - 22.0, 13.0, INK);
            text_c(b, r.x + r.w / 2.0, r.y + r.h - 9.0, 13.0, INK);
        }
    }
    if card.kind == CardKind::Thunder {
        for i in 0..card.charges {
            draw_circle(r.x + r.w - 10.0 - i as f32 * 9.0, r.y + r.h * 0.3, 3.5, Color::new(0.95, 0.8, 0.1, 1.0));
        }
    }
    for i in 0..card.runes {
        let x = r.x + r.w - 8.0;
        let y = r.y + r.h * 0.42 + i as f32 * 10.0;
        draw_triangle(vec2(x, y - 5.0), vec2(x - 4.0, y), vec2(x + 4.0, y), Color::new(0.4, 0.9, 1.0, 1.0));
        draw_triangle(vec2(x, y + 5.0), vec2(x - 4.0, y), vec2(x + 4.0, y), Color::new(0.2, 0.6, 0.9, 1.0));
    }

    // Cost gem.
    let cr = if small { 10.0 } else { 13.0 };
    draw_circle(r.x + cr + 2.0, r.y + cr + 2.0, cr + 2.0, INK);
    draw_circle(r.x + cr + 2.0, r.y + cr + 2.0, cr, ARCANE);
    text_c(&card.cost().to_string(), r.x + cr + 2.0, r.y + cr + 2.0 + cr * 0.45, if small { 14.0 } else { 17.0 }, WHITE);

    if !affordable {
        draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.1, 0.1, 0.1, 0.45));
    }
}

fn fmt_num(x: f32) -> String {
    if (x - x.round()).abs() < 0.01 { format!("{}", x.round() as i32) } else { format!("{x:.1}") }
}

fn split_two(s: &str) -> (&str, &str) {
    if s.len() <= 14 {
        return (s, "");
    }
    let mid = s.len() / 2;
    let cut = s[..mid].rfind(' ').or_else(|| s[mid..].find(' ').map(|i| i + mid));
    match cut {
        Some(i) => (&s[..i], s[i + 1..].trim()),
        None => (s, ""),
    }
}
