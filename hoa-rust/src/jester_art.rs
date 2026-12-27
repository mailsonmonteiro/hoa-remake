//! How change 27 looks away from the heroes: the thrown card (the back of the
//! designer's own cards), the Pirate's pellets, the Outlaw's bullet and the
//! crystals a kill pays. The three heroes are in hero_sheets.rs, the bullet
//! and the pellet in hoa-art/sheets-jester. Looks only; the rules are in jester.rs.

use crate::alchemy_art::Strip;
use crate::battle::*;
use crate::data::*;
use crate::draw::*;
use crate::jester::PIRATE_CONE;
use crate::map::PERSPECTIVE;
use macroquad::prelude::*;

static BULLET: Strip = Strip { png: include_bytes!("../assets/jester/bullet.png"), frames: 1, cell: [64.0, 64.0], foot: [32.0, 32.0] };
static PELLET: Strip = Strip { png: include_bytes!("../assets/jester/pellet.png"), frames: 1, cell: [64.0, 64.0], foot: [32.0, 32.0] };

pub fn body(k: CardKind) -> Option<Color> {
    Some(match k {
        CardKind::Jester => Color::new(0.86, 0.22, 0.50, 1.0),
        CardKind::Pirate => Color::new(0.75, 0.15, 0.18, 1.0),
        CardKind::Outlaw => Color::new(0.76, 0.68, 0.56, 1.0),
        _ => return None,
    })
}

/// True when the projectile is one of this line's.
pub fn draw_projectile(p: &Projectile, time: f32) -> bool {
    match p.kind {
        ProjKind::Bullet => {
            let tail = p.pos - p.dir * 26.0;
            draw_line(tail.x, tail.y, p.pos.x, p.pos.y, 2.0, Color::new(1.0, 0.98, 0.88, 0.45));
            BULLET.draw(0, p.pos, 0.7, p.dir.y.atan2(p.dir.x), WHITE);
        }
        ProjKind::Card => crate::ui::spin("card_back", p.pos, 20.0, time * 16.0),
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
                draw_triangle(e.pos, edge(s, reach), edge(t, reach), Color::new(1.0, 0.72, 0.30, 0.26 * a));
            }
            for i in 0..9 {
                let q = edge(((i * 5) % 9) as f32 / 8.0, reach * (0.72 + 0.035 * i as f32)) - vec2(0.0, 7.0 * a);
                PELLET.draw(0, q, 0.34, 0.0, Color::new(1.0, 1.0, 1.0, (a * 2.0).min(1.0)));
            }
        }
        EffectKind::Loot(n) => {
            let y = e.pos.y - k * 20.0;
            let c = |r, g, b| Color::new(r, g, b, (a * 2.0).min(1.0));
            crate::npc_art::gem(vec2(e.pos.x - 8.0, y - 5.0), 5.5, c(0.6, 0.9, 1.0));
            text_outline(&format!("+{n}"), e.pos.x + 8.0, y, 15.0, c(1.0, 0.88, 0.45));
        }
        _ => return false,
    }
    true
}
