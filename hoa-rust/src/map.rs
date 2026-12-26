//! The field's measures, the walking grid and the paths over it. What stands
//! where comes from the stage files (stages.rs); the original Fase 1 layout
//! (HoA - 20231109.c3p) is assets/stages/meadow_ford.json. Coordinates are the
//! original 800x640 pixels.

use macroquad::prelude::{Rect, Vec2, vec2};
use std::cmp::Ordering;
use std::collections::BinaryHeap;

pub const VIEW_W: f32 = 800.0;
pub const VIEW_H: f32 = 640.0;
/// Width of the field (the whole map).
pub const FIELD_W: f32 = 800.0;
/// The card bar line: heroes can't be summoned at y >= 530.
pub const FIELD_H: f32 = 530.0;
/// Thunder can't target a monster below this line.
pub const SPELL_LIMIT_Y: f32 = 500.0;
/// Vertical squash of the camera: ranges are ellipses (ry = 0.75 rx).
pub const PERSPECTIVE: f32 = 0.75;
/// Pathfinding cell size, as in the original (16 px, no border).
pub const CELL: f32 = 16.0;
pub const GW: usize = 50;
pub const GH: usize = 40;
pub const INF: f32 = f32::MAX;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ObstacleKind {
    /// Water, pools and rock: part of the land itself.
    River,
    /// Woods, stones, the cabin and so on, standing on it.
    Prop,
}

#[derive(Clone, Copy, Debug)]
pub struct Obstacle {
    pub kind: ObstacleKind,
    pub rect: Rect,
}

impl Obstacle {
    pub fn contains(&self, p: Vec2) -> bool {
        let r = self.rect;
        p.x >= r.x && p.x < r.x + r.w && p.y >= r.y && p.y < r.y + r.h
    }
}

/// Ring sprite half size (58 x 39), used for clicks.
pub const RING_HALF: Vec2 = Vec2::new(29.0, 19.5);

/// Distance with y stretched by 1/0.75, used for the minimum gap between units.
pub fn persp_gap(a: Vec2, b: Vec2) -> f32 {
    vec2(a.x - b.x, (a.y - b.y) / PERSPECTIVE).length()
}

/// Distance with y squashed by 0.75, used for monster melee reach.
pub fn persp_dist(a: Vec2, b: Vec2) -> f32 {
    vec2(a.x - b.x, (a.y - b.y) * PERSPECTIVE).length()
}

/// Is `p` inside the range ellipse (rx = range, ry = range * 0.75) around `c`?
pub fn in_range(c: Vec2, p: Vec2, range: f32) -> bool {
    if range <= 0.0 {
        return false;
    }
    let dx = (p.x - c.x) / range;
    let dy = (p.y - c.y) / (range * PERSPECTIVE);
    dx * dx + dy * dy <= 1.0
}

pub struct Grid {
    pub blocked: Vec<bool>,
}

impl Grid {
    /// A cell is blocked when any obstacle overlaps it.
    pub fn new(obs: &[Obstacle]) -> Self {
        let mut blocked = vec![false; GW * GH];
        for cy in 0..GH {
            for cx in 0..GW {
                let (x, y) = (cx as f32 * CELL, cy as f32 * CELL);
                blocked[cy * GW + cx] = obs.iter().any(|o| {
                    let r = o.rect;
                    let ox = (x + CELL).min(r.x + r.w) - x.max(r.x);
                    let oy = (y + CELL).min(r.y + r.h) - y.max(r.y);
                    ox > 0.5 && oy > 0.5
                });
            }
        }
        Grid { blocked }
    }

    pub fn center(cx: i32, cy: i32) -> Vec2 {
        vec2((cx as f32 + 0.5) * CELL, (cy as f32 + 0.5) * CELL)
    }

    pub fn cell_of(p: Vec2) -> (i32, i32) {
        (
            ((p.x / CELL).floor() as i32).clamp(0, GW as i32 - 1),
            ((p.y / CELL).floor() as i32).clamp(0, GH as i32 - 1),
        )
    }

    pub fn idx(cx: i32, cy: i32) -> usize {
        cy as usize * GW + cx as usize
    }

    pub fn in_bounds(cx: i32, cy: i32) -> bool {
        cx >= 0 && cy >= 0 && cx < GW as i32 && cy < GH as i32
    }

    pub fn is_blocked(&self, cx: i32, cy: i32) -> bool {
        !Self::in_bounds(cx, cy) || self.blocked[Self::idx(cx, cy)]
    }

    pub fn blocked_at(&self, p: Vec2) -> bool {
        if p.x < 0.0 || p.y < 0.0 || p.x >= VIEW_W || p.y >= VIEW_H {
            return true;
        }
        let (cx, cy) = Self::cell_of(p);
        self.is_blocked(cx, cy)
    }

    /// Can a monster step from (cx,cy) by (dx,dy)? Diagonals may not cut corners.
    pub fn can_step(&self, cx: i32, cy: i32, dx: i32, dy: i32) -> bool {
        if self.is_blocked(cx + dx, cy + dy) {
            return false;
        }
        if dx != 0 && dy != 0 {
            return !self.is_blocked(cx + dx, cy) && !self.is_blocked(cx, cy + dy);
        }
        true
    }

    /// Distance (in cells) from every cell to `target`, walking around the
    /// collision map. Units never move, so each unit gets one field.
    pub fn flow_field(&self, target: Vec2) -> Vec<f32> {
        #[derive(PartialEq)]
        struct Node(f32, usize);
        impl Eq for Node {}
        impl PartialOrd for Node {
            fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
                Some(self.cmp(o))
            }
        }
        impl Ord for Node {
            fn cmp(&self, o: &Self) -> Ordering {
                o.0.partial_cmp(&self.0).unwrap_or(Ordering::Equal)
            }
        }

        let mut dist = vec![INF; GW * GH];
        let mut heap = BinaryHeap::new();
        let (cx, cy) = Self::cell_of(target);
        let i = Self::idx(cx, cy);
        dist[i] = 0.0;
        heap.push(Node(0.0, i));
        while let Some(Node(d, i)) = heap.pop() {
            if d > dist[i] {
                continue;
            }
            let (cx, cy) = ((i % GW) as i32, (i / GW) as i32);
            for (dx, dy) in NEIGHBOURS {
                if !self.can_step(cx, cy, dx, dy) {
                    continue;
                }
                let step = if dx != 0 && dy != 0 { 1.4142 } else { 1.0 };
                let j = Self::idx(cx + dx, cy + dy);
                let nd = d + step;
                if nd < dist[j] {
                    dist[j] = nd;
                    heap.push(Node(nd, j));
                }
            }
        }
        dist
    }
}

pub const NEIGHBOURS: [(i32, i32); 8] =
    [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)];
