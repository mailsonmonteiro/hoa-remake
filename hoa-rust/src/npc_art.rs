//! Portraits of the characters and artifact icons, drawn from shapes in the
//! same round style. A character with a picture (src/npc_pics.rs) uses that.

use crate::draw::*;
use crate::progression::{Artifact, Npc, PactReward, SummonerPath};
use macroquad::prelude::*;

const fn rgb(r: f32, g: f32, b: f32) -> Color {
    Color::new(r, g, b, 1.0)
}
const SKIN: Color = rgb(0.96, 0.80, 0.64);
const RED: Color = rgb(0.80, 0.22, 0.22);
const PURPLE: Color = rgb(0.48, 0.26, 0.62);
const STEEL: Color = rgb(0.66, 0.69, 0.75);
const CRYSTAL: Color = rgb(0.6, 0.9, 1.0);

fn disc(c: Vec2, r: f32, col: Color) {
    draw_circle(c.x, c.y, r + (r * 0.08).clamp(1.0, 3.0), INK);
    draw_circle(c.x, c.y, r, col);
}

fn tri(a: Vec2, b: Vec2, c: Vec2, col: Color) {
    let m = (a + b + c) / 3.0;
    let grow = |p: Vec2| p + (p - m).normalize_or_zero() * 3.0;
    let (x, y, z) = (grow(a), grow(b), grow(c));
    draw_triangle(x, y, z, INK);
    draw_triangle(a, b, c, col);
}

fn stick(a: Vec2, b: Vec2, w: f32, col: Color) {
    draw_line(a.x, a.y, b.x, b.y, w + 2.5, INK);
    draw_line(a.x, a.y, b.x, b.y, w, col);
}

fn eyes(p: Vec2, r: f32) {
    for sx in [-1.0, 1.0] {
        draw_circle(p.x + sx * r * 0.34, p.y + r * 0.05, r * 0.2, WHITE);
        draw_circle(p.x + sx * r * 0.34 + r * 0.03, p.y + r * 0.07, r * 0.11, INK);
        draw_circle(p.x + sx * r * 0.34, p.y, r * 0.04, WHITE);
    }
}

fn shade(p: Vec2, r: f32) {
    draw_circle(p.x - r * 0.35, p.y - r * 0.35, r * 0.25, Color::new(1.0, 1.0, 1.0, 0.25));
}

pub fn draw_npc(n: Npc, p: Vec2, r: f32) {
    if crate::npc_pics::draw(n, p, r) {
        return;
    }
    draw_ellipse(p.x, p.y + r * 1.05, r * 1.1, r * 0.28, 0.0, Color::new(0.0, 0.0, 0.0, 0.25));
    let v = |x: f32, y: f32| p + vec2(x, y) * r;
    match n {
        Npc::Trainer => {
            // A grizzled fighter: headband, moustache, whistle.
            stick(v(1.05, 0.9), v(1.45, -1.0), r * 0.14, STEEL);
            stick(v(0.95, 0.35), v(1.45, 0.45), r * 0.12, WOOD);
            disc(p, r, SKIN);
            shade(p, r);
            draw_rectangle(p.x - r * 0.93, p.y - r * 0.55, r * 1.86, r * 0.28, INK);
            draw_rectangle(p.x - r * 0.9, p.y - r * 0.51, r * 1.8, r * 0.2, RED);
            stick(v(-0.85, -0.4), v(-1.25, -0.05), r * 0.12, RED);
            eyes(p, r);
            tri(v(0.0, 0.26), v(-0.55, 0.58), v(0.0, 0.5), rgb(0.45, 0.28, 0.16));
            tri(v(0.0, 0.26), v(0.55, 0.58), v(0.0, 0.5), rgb(0.45, 0.28, 0.16));
            disc(v(0.0, 0.92), r * 0.12, GILT);
        }
        Npc::Centaur => {
            // Chiron: horse body behind, laurel, beard, bow.
            let coat = rgb(0.55, 0.34, 0.20);
            draw_ellipse(p.x - r * 0.85, p.y + r * 0.45, r * 0.95 + 2.5, r * 0.52 + 2.5, 0.0, INK);
            draw_ellipse(p.x - r * 0.85, p.y + r * 0.45, r * 0.95, r * 0.52, 0.0, coat);
            for x in [-1.5, -1.1, -0.5] {
                stick(v(x, 0.75), v(x, 1.2), r * 0.17, coat);
            }
            stick(v(-1.7, 0.2), v(-2.05, 0.8), r * 0.18, INK);
            for i in 0..8 {
                let a = -1.3 + i as f32 * 0.33;
                let q = v(0.95 + a.cos() * 0.45, a.sin() * 0.95);
                draw_circle(q.x, q.y, r * 0.07, WOOD);
            }
            draw_line(v(1.07, -0.92).x, v(1.07, -0.92).y, v(1.07, 0.85).x, v(1.07, 0.85).y, 1.5, PARCHMENT);
            disc(p, r * 0.85, SKIN);
            shade(p, r * 0.85);
            for i in 0..5 {
                let q = v(-0.4 + i as f32 * 0.2, 0.52 + if i % 2 == 0 { 0.0 } else { 0.1 });
                draw_circle(q.x, q.y, r * 0.22, rgb(0.72, 0.70, 0.66));
            }
            eyes(v(0.0, -0.08), r * 0.85);
            for i in 0..7 {
                let a = -2.75 + i as f32 * 0.4;
                let q = v(a.cos() * 0.82, a.sin() * 0.72);
                draw_ellipse(q.x, q.y, r * 0.17, r * 0.10, a.to_degrees() + 90.0, rgb(0.42, 0.66, 0.26));
            }
        }
        Npc::Mage => {
            stick(v(1.1, 1.0), v(1.1, -0.9), r * 0.12, WOOD);
            disc(v(1.1, -1.05), r * 0.24, ARCANE);
            disc(p, r, SKIN);
            shade(p, r);
            tri(v(-0.75, 0.35), v(0.75, 0.35), v(0.0, 1.35), WHITE);
            eyes(p, r);
            tri(v(-1.05, -0.38), v(1.05, -0.38), v(0.25, -1.9), rgb(0.22, 0.30, 0.66));
            star(v(0.0, -0.75), r * 0.16);
            star(v(0.25, -1.25), r * 0.10);
        }
        Npc::Dealer => {
            // Hooded trader with a big pack.
            disc(v(0.75, -0.1), r * 0.85, rgb(0.52, 0.36, 0.22));
            disc(v(1.15, -0.75), r * 0.22, GILT);
            stick(v(0.55, -0.85), v(0.35, -1.45), r * 0.1, STEEL);
            disc(p, r, rgb(0.62, 0.50, 0.24));
            shade(p, r);
            draw_ellipse(p.x, p.y + r * 0.1, r * 0.66, r * 0.58, 0.0, rgb(0.14, 0.10, 0.10));
            for sx in [-1.0, 1.0] {
                draw_circle(p.x + sx * r * 0.27, p.y + r * 0.05, r * 0.13, GILT);
                draw_circle(p.x + sx * r * 0.27, p.y + r * 0.05, r * 0.05, WHITE);
            }
            tri(v(-0.45, -0.75), v(0.45, -0.75), v(0.1, -1.35), rgb(0.62, 0.50, 0.24));
        }
        Npc::Witch => {
            disc(p, r, rgb(0.62, 0.80, 0.50));
            shade(p, r);
            for sx in [-1.0, 1.0] {
                stick(v(sx * 0.9, -0.2), v(sx * 1.05, 0.75), r * 0.2, rgb(0.86, 0.45, 0.18));
            }
            eyes(p, r);
            tri(v(-0.1, 0.18), v(0.14, 0.18), v(0.22, 0.52), rgb(0.50, 0.68, 0.40));
            draw_line(v(-0.4, 0.6).x, v(-0.4, 0.6).y, v(0.35, 0.7).x, v(0.35, 0.7).y, 2.5, INK);
            draw_ellipse(p.x, p.y - r * 0.45, r * 1.4 + 2.5, r * 0.25 + 2.5, 0.0, INK);
            draw_ellipse(p.x, p.y - r * 0.45, r * 1.4, r * 0.25, 0.0, rgb(0.25, 0.16, 0.34));
            tri(v(-0.75, -0.5), v(0.75, -0.5), v(-0.35, -1.9), rgb(0.25, 0.16, 0.34));
            draw_rectangle(p.x - r * 0.68, p.y - r * 0.78, r * 1.3, r * 0.2, PURPLE);
        }
        Npc::OldLady => {
            stick(v(-1.1, 1.05), v(-1.1, -0.2), r * 0.11, WOOD);
            stick(v(-1.1, -0.2), v(-0.8, -0.3), r * 0.11, WOOD);
            disc(v(0.0, -1.0), r * 0.38, rgb(0.84, 0.84, 0.86));
            disc(p, r, SKIN);
            draw_ellipse(p.x, p.y - r * 0.68, r * 0.78, r * 0.28, 0.0, rgb(0.84, 0.84, 0.86));
            eyes(p, r);
            for sx in [-1.0, 1.0] {
                draw_circle_lines(p.x + sx * r * 0.34, p.y + r * 0.05, r * 0.27, 2.5, INK);
            }
            draw_line(v(-0.08, 0.05).x, v(-0.08, 0.05).y, v(0.08, 0.05).x, v(0.08, 0.05).y, 2.5, INK);
            draw_line(v(-0.2, 0.55).x, v(-0.2, 0.55).y, v(0.2, 0.55).x, v(0.2, 0.55).y, 2.0, INK);
            tri(v(-0.85, 0.62), v(0.85, 0.62), v(0.0, 1.25), rgb(0.62, 0.32, 0.44));
        }
        Npc::Maiden => {
            // Hooded in pale blue, eyes closed, a candle light at her side.
            let cloak = rgb(0.80, 0.88, 0.97);
            draw_circle(p.x + r * 1.15, p.y - r * 0.15, r * 0.5, Color::new(1.0, 0.85, 0.45, 0.25));
            stick(v(1.15, 0.9), v(1.15, 0.15), r * 0.16, PARCHMENT);
            draw_ellipse(p.x + r * 1.15, p.y - r * 0.08, r * 0.10, r * 0.2, 0.0, rgb(1.0, 0.72, 0.25));
            tri(v(-1.0, 1.05), v(1.0, 1.05), v(0.0, -1.45), cloak);
            disc(p, r * 0.95, cloak);
            draw_ellipse(p.x, p.y + r * 0.1, r * 0.66, r * 0.62, 0.0, SKIN);
            tri(v(-0.5, -0.38), v(0.5, -0.38), v(0.0, -0.05), rgb(0.90, 0.78, 0.45));
            for sx in [-1.0f32, 1.0] {
                for i in 0..5 {
                    let a = 0.5 + i as f32 * 0.45;
                    let q = v(sx * 0.28 + a.cos() * 0.13, 0.12 + a.sin() * 0.09);
                    draw_circle(q.x, q.y, r * 0.035 + 0.6, INK);
                }
            }
            draw_line(v(-0.1, 0.45).x, v(-0.1, 0.45).y, v(0.1, 0.45).x, v(0.1, 0.45).y, 2.0, RED);
            disc(v(0.0, 0.88), r * 0.13, ARCANE);
        }
    }
}

fn plus(c: Vec2, r: f32, col: Color) {
    draw_rectangle(c.x - r * 0.18, c.y - r * 0.55, r * 0.36, r * 1.1, col);
    draw_rectangle(c.x - r * 0.55, c.y - r * 0.18, r * 1.1, r * 0.36, col);
}

fn well(c: Vec2, r: f32, drops: i32) {
    draw_ellipse(c.x, c.y + r * 0.3, r * 0.75 + 2.0, r * 0.4 + 2.0, 0.0, INK);
    draw_ellipse(c.x, c.y + r * 0.3, r * 0.75, r * 0.4, 0.0, ARCANE);
    draw_ellipse(c.x, c.y + r * 0.3, r * 0.45, r * 0.2, 0.0, CRYSTAL);
    for i in 0..drops {
        let x = c.x + (i as f32 - (drops - 1) as f32 / 2.0) * r * 0.4;
        gem(vec2(x, c.y - r * 0.35), r * 0.24, CRYSTAL);
    }
}

pub fn gem(c: Vec2, r: f32, col: Color) {
    let (t, b, l, q) = (c + vec2(0.0, -r), c + vec2(0.0, r), c + vec2(-r * 0.7, 0.0), c + vec2(r * 0.7, 0.0));
    draw_triangle(t + vec2(0.0, -1.5), l + vec2(-1.5, 0.0), q + vec2(1.5, 0.0), INK);
    draw_triangle(b + vec2(0.0, 1.5), l + vec2(-1.5, 0.0), q + vec2(1.5, 0.0), INK);
    draw_triangle(t, l, q, col);
    draw_triangle(b, l, q, Color::new(col.r * 0.65, col.g * 0.7, col.b * 0.9, 1.0));
}

pub fn draw_artifact(a: Artifact, c: Vec2, r: f32) {
    use Artifact::*;
    let boss = a.price() == 0;
    let v = |x: f32, y: f32| c + vec2(x, y) * r;
    draw_circle(c.x, c.y, r + 2.0, INK);
    draw_circle(c.x, c.y, r, if boss { GILT } else { rgb(0.62, 0.54, 0.44) });
    draw_circle(c.x, c.y, r * 0.86, if boss { rgb(0.42, 0.20, 0.30) } else { rgb(0.30, 0.26, 0.30) });
    match a {
        FullChalice => {
            stick(v(0.0, 0.05), v(0.0, 0.5), r * 0.14, GILT);
            draw_ellipse(c.x, c.y + r * 0.52, r * 0.34, r * 0.1, 0.0, GILT);
            draw_triangle(v(-0.45, -0.4), v(0.45, -0.4), v(0.0, 0.3), GILT);
            draw_ellipse(c.x, c.y - r * 0.4, r * 0.45, r * 0.14, 0.0, ARCANE);
        }
        DeepWells => well(c, r * 0.8, 1),
        KingsCrown => {
            draw_rectangle(c.x - r * 0.5, c.y + r * 0.1, r, r * 0.32, GILT);
            for i in -1..=1 {
                let x = i as f32 * 0.38;
                draw_triangle(v(x - 0.18, 0.15), v(x + 0.18, 0.15), v(x, -0.5), GILT);
                draw_circle(v(x, -0.5).x, v(x, -0.5).y, r * 0.1, ARCANE);
            }
        }
        WarBanner => {
            stick(v(-0.4, 0.65), v(-0.4, -0.65), r * 0.1, WOOD);
            draw_triangle(v(-0.35, -0.6), v(-0.35, 0.15), v(0.65, -0.22), RED);
        }
        OakShield => {
            draw_circle(c.x, c.y, r * 0.58, rgb(0.55, 0.36, 0.2));
            draw_circle_lines(c.x, c.y, r * 0.58, 2.0, STEEL);
            draw_circle(c.x, c.y, r * 0.17, STEEL);
        }
        HawkCharm => {
            draw_ellipse(c.x, c.y, r * 0.62, r * 0.36, 0.0, WHITE);
            draw_circle(c.x, c.y, r * 0.3, GILT);
            draw_circle(c.x, c.y, r * 0.14, INK);
        }
        SwiftDeck => {
            for (i, x) in [-0.28, 0.0, 0.28].iter().enumerate() {
                draw_rectangle(c.x + r * (x - 0.22), c.y - r * 0.45 + i as f32 * r * 0.07, r * 0.44, r * 0.7, INK);
                draw_rectangle(c.x + r * (x - 0.18), c.y - r * 0.41 + i as f32 * r * 0.07, r * 0.36, r * 0.62, PARCHMENT);
            }
        }
        ThornCrown => {
            draw_circle_lines(c.x, c.y, r * 0.42, 3.0, rgb(0.45, 0.62, 0.3));
            for i in 0..8 {
                let d = Vec2::from_angle(i as f32 * 0.785);
                let q = c + d * r * 0.42;
                let n = vec2(-d.y, d.x) * r * 0.1;
                draw_triangle(q + n, q - n, c + d * r * 0.75, rgb(0.62, 0.80, 0.4));
            }
        }
        StormFlask => {
            draw_rectangle(c.x - r * 0.13, c.y - r * 0.6, r * 0.26, r * 0.4, CRYSTAL);
            draw_circle(c.x, c.y + r * 0.15, r * 0.45, CRYSTAL);
            let y = Color::new(0.95, 0.75, 0.1, 1.0);
            draw_line(v(0.12, -0.15).x, v(0.12, -0.15).y, v(-0.12, 0.18).x, v(-0.12, 0.18).y, 3.0, y);
            draw_line(v(-0.12, 0.18).x, v(-0.12, 0.18).y, v(0.12, 0.18).x, v(0.12, 0.18).y, 3.0, y);
            draw_line(v(0.12, 0.18).x, v(0.12, 0.18).y, v(-0.08, 0.5).x, v(-0.08, 0.5).y, 3.0, y);
        }
        MoneyPouch => {
            draw_circle(c.x, c.y + r * 0.15, r * 0.48, rgb(0.62, 0.42, 0.24));
            draw_triangle(v(-0.3, -0.55), v(0.3, -0.55), v(0.0, -0.1), rgb(0.62, 0.42, 0.24));
            gem(v(0.0, 0.17), r * 0.26, CRYSTAL);
        }
        WarmHearth => {
            draw_triangle(v(-0.42, 0.4), v(0.42, 0.4), v(0.0, -0.65), rgb(1.0, 0.5, 0.15));
            draw_circle(c.x, c.y + r * 0.28, r * 0.42, rgb(1.0, 0.5, 0.15));
            draw_circle(c.x, c.y + r * 0.36, r * 0.24, rgb(1.0, 0.85, 0.35));
        }
        GraveCoin => {
            draw_circle(c.x, c.y, r * 0.55, GILT);
            draw_circle(c.x, c.y - r * 0.05, r * 0.3, INK);
            draw_rectangle(c.x - r * 0.15, c.y + r * 0.1, r * 0.3, r * 0.22, INK);
            for sx in [-1.0, 1.0] {
                draw_circle(c.x + sx * r * 0.12, c.y - r * 0.05, r * 0.08, GILT);
            }
        }
        RoyalJelly => {
            draw_ellipse(c.x, c.y + r * 0.1, r * 0.6, r * 0.45, 0.0, rgb(0.55, 0.88, 0.32));
            draw_circle(c.x - r * 0.22, c.y - r * 0.08, r * 0.13, Color::new(1.0, 1.0, 1.0, 0.6));
            plus(v(0.1, 0.12), r * 0.42, WHITE);
        }
        SplitCore => {
            gem(v(-0.22, 0.0), r * 0.5, CRYSTAL);
            gem(v(0.28, 0.08), r * 0.38, rgb(0.62, 0.95, 0.45));
        }
        CaptainsBlade => {
            stick(v(-0.35, 0.45), v(0.45, -0.55), r * 0.18, STEEL);
            stick(v(-0.42, 0.1), v(-0.02, 0.45), r * 0.12, GILT);
        }
        Phylactery => {
            draw_rectangle(c.x - r * 0.3, c.y - r * 0.4, r * 0.6, r * 0.9, STEEL);
            draw_rectangle(c.x - r * 0.2, c.y - r * 0.28, r * 0.4, r * 0.66, INK);
            draw_circle(c.x, c.y + r * 0.05, r * 0.17, rgb(0.4, 1.0, 0.6));
            draw_circle_lines(c.x, c.y - r * 0.5, r * 0.14, 2.0, STEEL);
        }
        WarHorn => {
            for i in 0..8 {
                let k = i as f32 / 7.0;
                let q = v(-0.5 + k * 0.95, 0.3 - (k * 2.2).sin() * 0.45 + k * 0.1);
                draw_circle(q.x, q.y, r * (0.08 + 0.2 * k), PARCHMENT);
            }
            draw_circle(v(0.47, -0.02).x, v(0.47, -0.02).y, r * 0.17, INK);
        }
    }
}

pub fn draw_path(p: SummonerPath, c: Vec2, r: f32) {
    draw_circle(c.x, c.y, r + 2.0, INK);
    draw_circle(c.x, c.y, r, rgb(0.20, 0.30, 0.48));
    match p {
        SummonerPath::Vigor => {
            for sx in [-1.0, 1.0] {
                draw_circle(c.x + sx * r * 0.24, c.y - r * 0.15, r * 0.3, RED);
            }
            draw_triangle(c + vec2(-0.5, 0.0) * r, c + vec2(0.5, 0.0) * r, c + vec2(0.0, 0.6) * r, RED);
        }
        SummonerPath::Wellspring => well(c, r * 0.85, 3),
        SummonerPath::Might => {
            stick(c + vec2(0.0, 0.55) * r, c + vec2(0.0, -0.65) * r, r * 0.2, CRYSTAL);
            stick(c + vec2(-0.32, 0.2) * r, c + vec2(0.32, 0.2) * r, r * 0.12, GILT);
        }
    }
}

pub fn draw_reward(w: PactReward, c: Vec2, r: f32) {
    match w {
        PactReward::Crystals => {
            gem(c + vec2(-0.45, 0.2) * r, r * 0.6, CRYSTAL);
            gem(c + vec2(0.45, 0.2) * r, r * 0.6, CRYSTAL);
            gem(c + vec2(0.0, -0.2) * r, r * 0.8, CRYSTAL);
        }
        PactReward::Artifacts => {
            for (i, a) in [Artifact::OakShield, Artifact::WarBanner, Artifact::FullChalice].iter().enumerate() {
                draw_artifact(*a, c + vec2((i as f32 - 1.0) * r * 1.0, 0.0), r * 0.55);
            }
        }
        PactReward::GreatRunes => {
            for i in 0..3 {
                gem(c + vec2((i as f32 - 1.0) * r * 0.8, 0.0), r * 0.65, rgb(0.8, 0.6, 1.0));
            }
        }
    }
}
