//! Paints a stage's ground for the stage builder with the game's own code.
//! The page writes a stage into `input()` and calls `paint()`; it also works
//! on stages that aren't finished yet, which the game itself would refuse.
#![allow(dead_code)]

#[path = "../../../../src/data.rs"]
mod data;
#[path = "../../../../src/ground.rs"]
mod ground;
#[path = "../../../../src/json.rs"]
mod json;
#[path = "../../../../src/map.rs"]
mod map;
#[path = "../../../../src/prop_art.rs"]
mod prop_art;
#[path = "../../../../src/rng.rs"]
mod rng;
#[path = "../../../../src/stages.rs"]
mod stages;

#[path = "../../../../src/waves_table.rs"]
mod waves_table;

use macroquad::prelude::{Rect, vec2};
use map::*;
use stages::{StageMap, Theme};
use std::cell::RefCell;

const CELLS: usize = GW * GH;
/// Theme, three wells as i16 x and y, id length, id, letters, woods.
const HEAD: usize = 1 + 12 + 1 + 64;

thread_local! {
    static INPUT: RefCell<Vec<u8>> = RefCell::new(vec![0; HEAD + CELLS * 2]);
    static OUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

#[unsafe(no_mangle)]
pub extern "C" fn input() -> *mut u8 {
    INPUT.with(|v| v.borrow_mut().as_mut_ptr())
}

/// Returns where the picture is: ground::W x ground::H pixels, RGBA.
#[unsafe(no_mangle)]
pub extern "C" fn paint() -> *const u8 {
    let map = INPUT.with(|v| {
        let v = v.borrow();
        let at = |i: usize| i16::from_le_bytes([v[1 + i * 2], v[2 + i * 2]]) as f32;
        let id = String::from_utf8_lossy(&v[14..14 + (v[13] as usize).min(64)]).into_owned();
        let woods = &v[HEAD + CELLS..];
        let mut obstacles = Vec::new();
        for cy in 0..GH {
            let mut cx = 0;
            while cx < GW {
                let from = cx;
                while cx < GW && woods[cy * GW + cx] != 0 {
                    cx += 1;
                }
                if cx > from {
                    let rect = Rect::new(from as f32 * CELL, cy as f32 * CELL, (cx - from) as f32 * CELL, CELL);
                    obstacles.push(Obstacle { kind: ObstacleKind::Prop, rect });
                }
                cx += 1;
            }
        }
        StageMap {
            id,
            name: String::new(),
            theme: Theme::ALL[(v[0] as usize).min(2)],
            painted: false,
            wells: [vec2(at(0), at(1)), vec2(at(2), at(3)), vec2(at(4), at(5))],
            spawns: Vec::new(),
            terrain: v[HEAD..HEAD + CELLS].to_vec(),
            obstacles,
            props: Vec::new(),
        }
    });
    OUT.with(|o| {
        *o.borrow_mut() = ground::paint(&map);
        o.borrow().as_ptr()
    })
}

/// What the game says about a whole stage file (for test.mjs): 0 when it takes
/// it, 1 when it doesn't. The text is `len` bytes at `room(len)`.
#[unsafe(no_mangle)]
pub extern "C" fn refuses(len: usize) -> u32 {
    OUT.with(|o| StageMap::parse(&String::from_utf8_lossy(&o.borrow()[..len])).is_err() as u32)
}

#[unsafe(no_mangle)]
pub extern "C" fn room(len: usize) -> *mut u8 {
    OUT.with(|o| {
        *o.borrow_mut() = vec![0; len];
        o.borrow_mut().as_mut_ptr()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn width() -> usize {
    ground::W
}

#[unsafe(no_mangle)]
pub extern "C" fn height() -> usize {
    ground::H
}
