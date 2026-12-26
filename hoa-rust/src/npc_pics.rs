//! The seven characters on the map as pictures (change 23, looks only).
//!
//! tools/import_npcs.py cuts the drawings to size into assets/npcs/ and
//! writes src/npc_table.rs. A character with no picture there keeps the
//! drawing made from shapes in src/npc_art.rs.
//!
//! Everyone stands on the same ground line and has the same round body size;
//! hats, staffs and a horse's back may stick out, up to the room each place
//! on the screens has (`fit`).

use crate::npc_table::NPC_PICS;
use crate::progression::Npc;
use macroquad::prelude::*;
use std::cell::RefCell;

pub struct NpcPic {
    pub npc: Npc,
    /// The same picture twice: big for its own screen, small for the boxes
    /// and tabs, so neither is shrunk far (that would make it grainy).
    pub large: &'static [u8],
    pub small: &'static [u8],
    /// Everything below is a share of the picture's height.
    /// Width of the picture.
    pub width: f32,
    /// The point on the ground between the feet.
    pub foot: [f32; 2],
    /// Radius of the round body.
    pub body: f32,
}

/// Room around the point a character is drawn at, in body radii.
const UP: f32 = 1.85;
const DOWN: f32 = 1.12;
const SIDE: f32 = 1.85;
/// Up to this body radius the small picture is used.
const SMALL_R: f32 = 16.0;

thread_local! {
    static TEX: RefCell<Option<Vec<[Option<Texture2D>; 2]>>> = const { RefCell::new(None) };
}

/// Drawn height of a picture for a body radius of `r`: the body gets that
/// radius unless something tall or wide wouldn't fit.
fn fit(pic: &NpcPic, r: f32) -> f32 {
    let up = (UP + DOWN) * r / pic.foot[1].max(0.01);
    let half = pic.foot[0].max(pic.width - pic.foot[0]).max(0.01);
    (r / pic.body.max(0.01)).min(up).min(SIDE * r / half)
}

/// A slow breath: how much taller and wider the picture is at time `t`.
/// Each character is at another point of it, so a group doesn't move as one.
fn breath(n: Npc, t: f32) -> Vec2 {
    let s = (t * 2.2 + n as usize as f32 * 1.7).sin();
    vec2(1.0 - 0.010 * s, 1.0 + 0.018 * s)
}

/// Draws the character's picture. False if there is none.
pub fn draw(n: Npc, p: Vec2, r: f32) -> bool {
    let Some(i) = NPC_PICS.iter().position(|q| q.npc == n) else { return false };
    let pic = &NPC_PICS[i];
    TEX.with(|cell| {
        let mut slot = cell.borrow_mut();
        let all = slot.get_or_insert_with(|| {
            NPC_PICS.iter().map(|q| [crate::sprites::load_png(q.small), crate::sprites::load_png(q.large)]).collect()
        });
        let Some(tex) = &all[i][usize::from(r > SMALL_R)] else { return false };
        let h = fit(pic, r);
        let ground = p + vec2(0.0, DOWN * r);
        draw_ellipse(ground.x, ground.y - r * 0.04, pic.body * h * 1.05, r * 0.2, 0.0, Color::new(0.0, 0.0, 0.0, 0.25));
        let size = vec2(pic.width, 1.0) * h * breath(n, get_time() as f32);
        let at = ground - vec2(pic.foot[0] / pic.width * size.x, pic.foot[1] * size.y);
        draw_texture_ex(tex, at.x, at.y, WHITE, DrawTextureParams { dest_size: Some(size), ..Default::default() });
        true
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_picture_stays_in_its_room() {
        for q in NPC_PICS {
            let h = fit(q, 14.0);
            assert!(q.foot[1] * h <= (UP + DOWN) * 14.0 + 0.01, "{:?} is too tall", q.npc);
            assert!(q.foot[0] * h <= SIDE * 14.0 + 0.01 && (q.width - q.foot[0]) * h <= SIDE * 14.0 + 0.01, "{:?} is too wide", q.npc);
            // Nobody ends up tiny next to the others.
            assert!(q.body * h >= 14.0 * 0.6, "{:?} has a small body: {}", q.npc, q.body * h / 14.0);
        }
    }

    #[test]
    fn a_picture_for_everyone_or_for_nobody_twice() {
        for (i, q) in NPC_PICS.iter().enumerate() {
            assert!(!NPC_PICS[..i].iter().any(|o| o.npc == q.npc), "{:?} is in the table twice", q.npc);
        }
    }

    #[test]
    fn breathing_is_small() {
        for i in 0..200 {
            let b = breath(Npc::Witch, i as f32 * 0.05);
            assert!((b.x - 1.0).abs() < 0.02 && (b.y - 1.0).abs() < 0.02);
        }
    }
}
