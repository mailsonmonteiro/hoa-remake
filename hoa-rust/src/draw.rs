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

/// Words wrapped to `width`, centred on `cx` (or from `cx` when `left`).
/// Returns the y after the last line.
pub fn text_wrap(s: &str, cx: f32, y: f32, width: f32, size: f32, c: Color, left: bool) -> f32 {
    let mut y = y;
    let mut line = String::new();
    let put = |line: &str, y: f32| {
        if left {
            draw_text(line, cx, y, size, c);
        } else {
            text_c(line, cx, y, size, c);
        }
    };
    for w in s.split(' ') {
        let next = if line.is_empty() { w.to_string() } else { format!("{line} {w}") };
        if !line.is_empty() && measure_text(&next, None, size as u16, 1.0).width > width {
            put(&line, y);
            y += size;
            line = w.to_string();
        } else {
            line = next;
        }
    }
    if !line.is_empty() {
        put(&line, y);
        y += size;
    }
    y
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
    if hover && clicked {
        crate::audio::play(crate::audio::Sfx::Click);
    }
    hover && clicked
}

pub fn panel(r: Rect) {
    draw_rectangle(r.x + 4.0, r.y + 4.0, r.w, r.h, Color::new(0.0, 0.0, 0.0, 0.35));
    draw_rectangle(r.x, r.y, r.w, r.h, PARCHMENT);
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 4.0, WOOD);
}

// ------------------------------------------------------------------ map

/// The map with everything on it, for screens without a battle.
pub fn draw_map(obstacles: &[Obstacle], _time: f32) {
    let _ = obstacles;
    crate::ambient::draw_ground();
    crate::ambient::draw_all_props();
    crate::ambient::draw_sky();
}

/// Where monsters walk in: a faint dusky mark at each of the 6 checkpoints.
pub fn draw_spawn_marks(time: f32) {
    for (i, p) in spawn_points().iter().enumerate() {
        let pulse = 0.5 + 0.5 * (time * 1.3 + i as f32).sin();
        draw_ellipse(p.x, p.y, 14.0, 9.5, 0.0, Color::new(0.30, 0.10, 0.28, 0.22 + 0.08 * pulse));
        draw_ellipse_lines(p.x, p.y, 14.0, 9.5, 0.0, 1.5, Color::new(0.80, 0.35, 0.65, 0.35 + 0.2 * pulse));
    }
}

/// Attack range ellipse, flattened by the camera's perspective.
pub fn draw_range(c: Vec2, range: f32, fill: f32, line: f32) {
    draw_ellipse(c.x, c.y, range, range * PERSPECTIVE, 0.0, Color::new(1.0, 1.0, 1.0, fill));
    draw_ellipse_lines(c.x, c.y, range, range * PERSPECTIVE, 0.0, 1.5, Color::new(1.0, 1.0, 1.0, line));
}

/// An Arcana well: the moving light comes from ambient.rs, the number of
/// Arcana left is written under it as before.
pub fn draw_ring(i: usize, r: &Ring, occupied: bool, highlight: bool) {
    crate::ambient::draw_well(i, r.arcana, RING_ARCANA.max(r.arcana), occupied, highlight);
    text_outline(&format!("{}", r.arcana), r.pos.x, r.pos.y + RING_HALF.y + 16.0, 16.0, Color::new(0.75, 0.88, 1.0, 1.0));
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
        UnitKind::Hero(CardKind::Hunter) => Color::new(0.62, 0.50, 0.28, 1.0),
        UnitKind::Hero(CardKind::Barbarian) => Color::new(0.90, 0.42, 0.34, 1.0),
        UnitKind::Hero(CardKind::FireMage) => Color::new(0.98, 0.52, 0.22, 1.0),
        UnitKind::Hero(_) => Color::new(0.96, 0.95, 0.90, 1.0),
    }
}

pub fn draw_hero_icon(kind: UnitKind, pos: Vec2, r: f32, facing: Vec2, flash: f32) {
    if crate::sprites::draw_icon(kind, pos, r) {
        return;
    }
    draw_hero_shape(kind, pos, r, facing, flash);
}

/// The placeholder shape for a hero, used until its sheet is imported.
pub fn draw_hero_shape(kind: UnitKind, pos: Vec2, r: f32, facing: Vec2, flash: f32) {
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

/// A gold star: this hero has evolved.
pub fn star(c: Vec2, r: f32) {
    star_in(c, r, GILT);
}

/// Blue stars for battle levels, in a row centred on `c`.
fn level_stars(c: Vec2, level: u8) {
    for i in 0..level {
        star_in(c + vec2((i as f32 - (level as f32 - 1.0) / 2.0) * 10.5, 0.0), 4.4, Color::new(0.55, 0.85, 1.0, 1.0));
    }
}

fn star_in(c: Vec2, r: f32, color: Color) {
    let pts: Vec<Vec2> = (0..10)
        .map(|i| {
            let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
            c + Vec2::from_angle(a) * if i % 2 == 0 { r } else { r * 0.45 }
        })
        .collect();
    draw_circle(c.x, c.y, r * 1.05, INK);
    for i in 0..10 {
        draw_triangle(c, pts[i], pts[(i + 1) % 10], color);
    }
}

/// `target`: where the unit's living target stands. `drawing`: it stands on
/// a well that still has Arcana. Both only pick the animation and facing.
pub fn draw_unit(u: &Unit, selected: bool, target: Option<Vec2>, drawing: bool, time: f32) {
    if selected && u.range > 0.0 && !u.is_worker() {
        draw_range(u.pos, u.range, 0.08, 0.5);
    }
    if u.curse_stacks > 0 {
        draw_circle_lines(u.pos.x, u.pos.y, u.radius() + 6.0, 2.0, Color::new(0.6, 0.2, 0.8, 0.8));
    }
    let sprite = crate::sprites::draw_unit_sprite(u, target, drawing, time);
    if !sprite {
        draw_hero_shape(u.kind, u.pos, u.radius(), u.facing, u.flash);
    }
    if matches!(u.kind, UnitKind::Hero(k) if k != k.base_form()) {
        // Above the hat of a hero with its own drawing, not on it.
        let up = if crate::sprites::has_own_sheet(u.kind) { 32.0 } else { u.radius() + 13.0 };
        star(u.pos + vec2(0.0, -up), 4.0);
    }
    let col = if u.is_summoner() { ARCANE } else { Color::new(0.35, 0.85, 0.35, 1.0) };
    // A sprite's position is its feet, so its bar sits just under them.
    let bar_y = if sprite { 6.0 } else { u.radius() + 7.0 };
    hp_bar(u.pos + vec2(0.0, bar_y), if u.is_summoner() { 38.0 } else { 26.0 }, u.hp / u.max_hp, col);
    level_stars(u.pos + vec2(0.0, bar_y + 11.0), u.level);
}

pub fn enemy_color(k: EnemyKind) -> Color {
    match k {
        EnemyKind::Baby => Color::new(0.60, 0.90, 0.35, 1.0),
        EnemyKind::Fighter => Color::new(0.25, 0.72, 0.65, 1.0),
        EnemyKind::Demon => Color::new(0.86, 0.28, 0.25, 1.0),
        EnemyKind::SlimeKing => Color::new(0.45, 0.80, 0.28, 1.0),
        EnemyKind::SkullLord => Color::new(0.93, 0.91, 0.84, 1.0),
        EnemyKind::ElderBeholder => Color::new(0.55, 0.32, 0.72, 1.0),
    }
}

/// A monster as an icon: its sheet's resting frame, or the shape.
pub fn draw_monster(kind: EnemyKind, pos: Vec2, r: f32, squish: f32, flash: bool) {
    if !crate::monsters::draw_icon(kind, pos, r) {
        draw_monster_shape(kind, pos, r, squish, flash);
    }
}

/// The placeholder shape for a monster, used until its sheet is imported.
fn draw_monster_shape(kind: EnemyKind, pos: Vec2, r: f32, squish: f32, flash: bool) {
    // Slimes are flatter balls.
    draw_ellipse(pos.x, pos.y + r * 0.8, r, r * 0.3, 0.0, Color::new(0.0, 0.0, 0.0, 0.25));
    let line = if r < 14.0 { 2.0 } else { 2.5 };
    let metal = Color::new(0.45, 0.47, 0.55, 1.0);
    // Behind the body.
    match kind {
        EnemyKind::ElderBeholder => {
            for i in 0..5 {
                let a = -2.5 + i as f32 * 0.47;
                let tip = pos + vec2(a.cos() * r * 1.45, a.sin() * r * 1.35 + squish * r);
                draw_line(pos.x, pos.y - r * 0.3, tip.x, tip.y, r * 0.16 + 2.0, INK);
                draw_line(pos.x, pos.y - r * 0.3, tip.x, tip.y, r * 0.14, Color::new(0.45, 0.25, 0.60, 1.0));
                draw_circle(tip.x, tip.y, r * 0.2 + 1.5, INK);
                draw_circle(tip.x, tip.y, r * 0.2, WHITE);
                draw_circle(tip.x, tip.y, r * 0.09, Color::new(0.75, 0.1, 0.2, 1.0));
            }
        }
        EnemyKind::SkullLord => {
            draw_line(pos.x + r * 0.9, pos.y + r * 0.6, pos.x + r * 1.7, pos.y - r * 1.2, r * 0.22 + 2.0, INK);
            draw_line(pos.x + r * 0.9, pos.y + r * 0.6, pos.x + r * 1.7, pos.y - r * 1.2, r * 0.18, LIGHTGRAY);
            draw_line(pos.x + r * 0.85, pos.y - r * 0.05, pos.x + r * 1.45, pos.y + r * 0.2, r * 0.16, WOOD);
        }
        _ => {}
    }
    draw_ellipse(pos.x, pos.y, r * (1.08 + squish) + line, r * (0.92 - squish) + line, 0.0, INK);
    let c = if flash { WHITE } else { enemy_color(kind) };
    draw_ellipse(pos.x, pos.y, r * (1.08 + squish), r * (0.92 - squish), 0.0, c);
    draw_circle(pos.x - r * 0.4, pos.y - r * 0.35, r * 0.25, Color::new(1.0, 1.0, 1.0, 0.4));
    match kind {
        EnemyKind::SkullLord => {
            for sx in [-1.0, 1.0] {
                draw_circle(pos.x + sx * r * 0.38, pos.y, r * 0.27, INK);
                draw_circle(pos.x + sx * r * 0.38, pos.y, r * 0.10, Color::new(0.95, 0.25, 0.15, 1.0));
                draw_triangle(
                    vec2(pos.x + sx * r * 0.75, pos.y - r * 0.55),
                    vec2(pos.x + sx * r * 0.95, pos.y - r * 0.35),
                    vec2(pos.x + sx * r * 1.25, pos.y - r * 1.25),
                    PARCHMENT,
                );
            }
            draw_triangle(
                vec2(pos.x, pos.y + r * 0.2),
                vec2(pos.x - r * 0.1, pos.y + r * 0.38),
                vec2(pos.x + r * 0.1, pos.y + r * 0.38),
                INK,
            );
            for i in -1..=1 {
                draw_line(pos.x + i as f32 * r * 0.2, pos.y + r * 0.52, pos.x + i as f32 * r * 0.2, pos.y + r * 0.78, 1.5, INK);
            }
            draw_rectangle(pos.x - r * 0.95, pos.y - r * 0.85, r * 1.9, r * 0.42, INK);
            draw_rectangle(pos.x - r * 0.9, pos.y - r * 0.8, r * 1.8, r * 0.32, metal);
        }
        EnemyKind::ElderBeholder => {
            draw_circle(pos.x, pos.y - r * 0.12, r * 0.52, INK);
            draw_circle(pos.x, pos.y - r * 0.12, r * 0.47, WHITE);
            draw_circle(pos.x + r * 0.05, pos.y - r * 0.10, r * 0.25, Color::new(0.85, 0.20, 0.25, 1.0));
            draw_circle(pos.x + r * 0.05, pos.y - r * 0.10, r * 0.12, INK);
            draw_ellipse(pos.x, pos.y + r * 0.6, r * 0.42, r * 0.12, 0.0, INK);
            for i in -1..=1 {
                let x = pos.x + i as f32 * r * 0.22;
                draw_triangle(vec2(x - r * 0.07, pos.y + r * 0.52), vec2(x + r * 0.07, pos.y + r * 0.52), vec2(x, pos.y + r * 0.70), WHITE);
            }
        }
        _ => {
            for sx in [-1.0, 1.0] {
                let p = pos + vec2(sx * r * 0.33 + r * 0.1, -r * 0.05);
                draw_circle(p.x, p.y, r * 0.24, WHITE);
                draw_circle(p.x + r * 0.06, p.y, r * 0.12, INK);
            }
        }
    }
    match kind {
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
        EnemyKind::SlimeKing => {
            let y = pos.y - r * 0.72 + squish * r;
            for (col, g) in [(INK, 2.0), (GILT, 0.0)] {
                draw_rectangle(pos.x - r * 0.55 - g, y - r * 0.28 - g, r * 1.1 + g * 2.0, r * 0.3 + g * 2.0, col);
                for i in -1..=1 {
                    let x = pos.x + i as f32 * r * 0.42;
                    draw_triangle(
                        vec2(x - r * 0.2 - g, y - r * 0.2),
                        vec2(x + r * 0.2 + g, y - r * 0.2),
                        vec2(x, y - r * 0.78 - g * 1.6),
                        col,
                    );
                }
            }
            draw_circle(pos.x, y - r * 0.13, r * 0.1, Color::new(0.85, 0.2, 0.25, 1.0));
        }
        _ => {}
    }
}

/// `target`: where the unit it is after stands. `speed`: the stage's monster
/// speed. Both only pick the animation and facing.
pub fn draw_enemy(e: &Enemy, target: Option<Vec2>, speed: f32) {
    let r = e.radius();
    let mut pos = e.pos;
    if !crate::monsters::draw_enemy_sprite(e, target, speed) {
        let squish = (e.phase).sin() * if e.kind.is_boss() { 0.04 } else { 0.08 };
        pos.y += squish * r * 2.0;
        draw_monster_shape(e.kind, pos, r, squish, e.flash > 0.0);
    }
    if e.shield > 0.0 {
        draw_ellipse_lines(pos.x, pos.y, r * 1.35, r * 1.2, 0.0, 2.0, Color::new(0.55, 0.75, 1.0, 0.8));
    }
    if e.cursed() {
        draw_circle(pos.x, pos.y - r - 6.0, 3.5, Color::new(0.65, 0.25, 0.85, 1.0));
    }
    if e.stun > 0.0 {
        for i in 0..3 {
            let a = e.stun * 7.0 + i as f32 * 2.09;
            star(pos + vec2(a.cos() * r * 0.8, -r - 4.0 + a.sin() * 3.0), 3.5);
        }
    }
    // Bosses have their bar at the top of the screen.
    if e.hp < e.max_hp && !e.kind.is_boss() {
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
        ProjKind::Fire => {
            for i in 0..4 {
                let q = p.pos - p.dir * (i as f32 * 6.0);
                let k = 1.0 - i as f32 * 0.22;
                draw_circle(q.x, q.y, 6.5 * k, Color::new(1.0, 0.45 + 0.1 * i as f32, 0.12, 0.8 * k));
            }
            draw_circle(p.pos.x, p.pos.y, 3.5, Color::new(1.0, 0.95, 0.6, 1.0));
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
        EffectKind::Burst => {
            let r = FIRE_SPLASH.1 * (0.4 + 0.6 * k);
            draw_ellipse(e.pos.x, e.pos.y, r, r * PERSPECTIVE, 0.0, Color::new(1.0, 0.45, 0.12, 0.30 * a));
            draw_ellipse_lines(e.pos.x, e.pos.y, r, r * PERSPECTIVE, 0.0, 2.0, Color::new(1.0, 0.7, 0.25, a));
        }
        EffectKind::Stomp => {
            let r = BARBARIAN_STUN.1 * k;
            draw_ellipse_lines(e.pos.x, e.pos.y, r, r * PERSPECTIVE, 0.0, 3.0, Color::new(1.0, 0.85, 0.5, 0.7 * a));
        }
        EffectKind::Gaze(to) => {
            let from = crate::monsters::gaze_from(e.pos, *to);
            draw_line(from.x, from.y, to.x, to.y, 7.0, Color::new(0.9, 0.2, 0.3, 0.45 * a));
            draw_line(from.x, from.y, to.x, to.y, 2.5, Color::new(1.0, 0.8, 0.8, a));
        }
        EffectKind::Mend => {
            let r = SKULL_HEAL.1 * (0.3 + 0.7 * k);
            draw_ellipse_lines(e.pos.x, e.pos.y, r, r * PERSPECTIVE, 0.0, 2.5, Color::new(0.45, 1.0, 0.55, a));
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

pub fn draw_spell(k: CardKind, c: Vec2, s: f32) {
    draw_circle(c.x, c.y, s, spell_color(k));
    spell_icon(k, c, s * 0.8);
}

/// A card face. `rect` is the full card.
pub fn draw_card(card: &Card, r: Rect, affordable: bool, selected: bool) {
    let small = r.h < 80.0;
    draw_rectangle(r.x + 3.0, r.y + 3.0, r.w, r.h, Color::new(0.0, 0.0, 0.0, 0.35));
    draw_rectangle(r.x, r.y, r.w, r.h, WOOD);
    draw_rectangle(r.x + 3.0, r.y + 3.0, r.w - 6.0, r.h - 6.0, PARCHMENT);
    let border = if selected { GILT } else { INK };
    draw_rectangle_lines(r.x, r.y, r.w, r.h, if selected { 4.0 } else { 2.0 }, border);

    let name_size = if r.w < 80.0 { 11.0 } else if small { 13.0 } else { 12.0 };
    text_c(card.kind.name(), r.x + r.w / 2.0 + if r.w < 80.0 { 9.0 } else if small { 6.0 } else { 14.0 }, r.y + (if small { 15.0 } else { 17.0 }), name_size, INK);

    let icon_c = vec2(r.x + r.w / 2.0, r.y + r.h * if small { 0.58 } else { 0.45 });
    let s = if small { 12.0 } else { 20.0 };
    if card.kind.is_evolution() {
        draw_circle(icon_c.x, icon_c.y, s * 1.05, Color::new(0.98, 0.78, 0.25, 0.45));
    }
    if !card.kind.is_spell() {
        draw_hero_icon(UnitKind::Hero(card.kind), icon_c, s * 0.8, vec2(0.0, 1.0), 0.0);
        if card.kind.is_evolution() {
            star(vec2(r.x + 10.0, r.y + r.h * 0.62), if small { 5.0 } else { 7.0 });
        }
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
                text_c(&format!("+{CLERIC_DRAW} Arcana/5s"), r.x + r.w / 2.0, r.y + r.h - 9.0, 13.0, INK);
            }
        } else {
            text_wrap(card.kind.blurb(), r.x + r.w / 2.0, r.y + r.h - 32.0, r.w - 8.0, 10.0, INK, false);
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

pub fn fmt_num(x: f32) -> String {
    if (x - x.round()).abs() < 0.01 { format!("{}", x.round() as i32) } else { format!("{x:.1}") }
}
