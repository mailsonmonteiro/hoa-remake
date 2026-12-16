//! Map "Fase 1", taken from the original layout (HoA - 20231109.c3p):
//! the 38 CollisionMap rectangles, the 3 Arcana rings and the 6 checkpoints
//! where monsters appear. Coordinates are the original 800x640 pixels.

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
    /// Layer RoadRiverColision.
    River,
    /// Layer PropsColision (trees, rocks, the cabin and so on).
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

/// The 38 CollisionMap rectangles (x, y, w, h). Angles in the file are 0 or
/// within 0.003 rad of it, so they're treated as axis aligned.
pub fn obstacles() -> Vec<Obstacle> {
    const RIVER: [(f32, f32, f32, f32); 9] = [
        (688.0, 368.0, 189.6, 58.5),
        (496.0, 368.0, 68.1, 58.5),
        (432.0, 368.0, 64.0, 32.0),
        (432.0, 336.0, 32.0, 32.0),
        (464.0, 336.0, 32.0, 32.0),
        (432.0, 160.0, 54.7, 183.9),
        (432.0, -64.0, 48.0, 183.9),
        (564.1, 368.0, 128.0, 58.5),
        (464.0, 400.0, 32.0, 16.0),
    ];
    const PROPS: [(f32, f32, f32, f32); 29] = [
        (576.0, 480.0, 208.0, 48.0),
        (608.0, 528.0, 128.0, 48.0),
        (336.0, 528.0, 96.0, 64.0),
        (480.0, 560.0, 32.0, 32.0),
        (16.0, 528.0, 160.0, 80.0),
        (0.0, 160.0, 48.0, 112.0),
        (48.0, 176.0, 48.0, 144.0),
        (144.0, 432.0, 32.0, 32.0),
        (128.0, 464.0, 16.0, 16.0),
        (112.0, 464.0, 32.0, 32.0),
        (96.0, 480.0, 16.0, 16.0),
        (80.0, 480.0, 16.0, 16.0),
        (32.0, 400.0, 32.0, 32.0),
        (16.0, 432.0, 32.0, 32.0),
        (80.0, 480.0, 32.0, 32.0),
        (48.0, 480.0, 32.0, 32.0),
        (16.0, 464.0, 32.0, 32.0),
        (48.0, 16.0, 64.0, 32.0),
        (80.0, 48.0, 64.0, 16.0),
        (112.0, 32.0, 32.0, 16.0),
        (112.0, 16.0, 32.0, 16.0),
        (160.0, 16.0, 32.0, 32.0),
        (192.0, 0.0, 32.0, 32.0),
        (304.0, 0.0, 112.0, 48.0),
        (656.0, 0.0, 144.0, 80.0),
        (688.0, 80.0, 112.0, 80.0),
        (656.0, 80.0, 32.0, 48.0),
        (480.0, 256.0, 96.0, 64.0),
        (32.0, 64.0, 48.0, 32.0),
    ];
    let mk = |kind, (x, y, w, h): (f32, f32, f32, f32)| Obstacle { kind, rect: Rect::new(x, y, w, h) };
    RIVER
        .iter()
        .map(|&r| mk(ObstacleKind::River, r))
        .chain(PROPS.iter().map(|&r| mk(ObstacleKind::Prop, r)))
        .collect()
}

/// Arcana rings (Sprite4). The Summoner stands on the first one.
pub fn rings() -> [Vec2; 3] {
    [vec2(171.0, 120.0), vec2(96.0, 448.0), vec2(528.0, 336.0)]
}

/// Ring sprite half size (58 x 39), used for clicks.
pub const RING_HALF: Vec2 = Vec2::new(29.0, 19.5);

/// The 6 checkpoints. Each monster appears at a random one.
pub fn spawn_points() -> [Vec2; 6] {
    [
        vec2(1.2, 350.3),
        vec2(531.5, 530.5),
        vec2(752.0, 432.0),
        vec2(229.8, 530.1),
        vec2(766.8, 234.4),
        vec2(606.0, 2.2),
    ]
}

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
    /// A cell is blocked when any CollisionMap rectangle overlaps it.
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
