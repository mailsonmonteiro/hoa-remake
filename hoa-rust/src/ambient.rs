//! Everything on the map that moves on its own: tree sway, water glints,
//! cloud shadows, chimney smoke, butterflies, birds, pollen and the Arcana
//! wells. It is purely visual: it never reads or changes the battle except
//! for where units stand (to fade trees in front of them) and how much
//! Arcana each well holds (to set its glow).
//!
//! It runs on real time, not battle time, so fast-forward doesn't make the
//! trees whip about. Press M to turn the motion off.

use crate::map::*;
use crate::rng::Rng;
use crate::scenery::Scenery;
use crate::stages::{self, StageMap, Theme};
use macroquad::prelude::*;
use std::cell::RefCell;
use std::f32::consts::TAU;

const MAX_PARTS: usize = 200;

#[derive(Clone, Copy, PartialEq)]
enum PartKind {
    Glint,
    Smoke,
    Mote,
    Spark,
    Pollen,
    /// Swells and pops on slime and tar, drifts up from the void.
    Bubble,
}

struct Part {
    kind: PartKind,
    pos: Vec2,
    vel: Vec2,
    age: f32,
    life: f32,
    size: f32,
}

struct Cloud {
    pos: Vec2,
    blobs: [(Vec2, Vec2); 4],
}

struct Butterfly {
    home: Vec2,
    a: f32,
    b: f32,
    phase: f32,
    color: Color,
}

struct Flock {
    pos: Vec2,
    vel: Vec2,
    birds: Vec<Vec2>,
}

#[derive(Clone, Copy)]
struct Well {
    pos: Vec2,
    /// Arcana left, 0 to 1, as last drawn.
    level: f32,
    last_arcana: i32,
    occupied: bool,
    flash: f32,
    seen: bool,
}

pub struct Ambient {
    land: &'static StageMap,
    look: Look,
    pub on: bool,
    clock: f32,
    dt: f32,
    rng: Rng,
    parts: Vec<Part>,
    clouds: Vec<Cloud>,
    flies: Vec<Butterfly>,
    flock: Option<Flock>,
    bird_wait: f32,
    smoke_wait: f32,
    glint_wait: f32,
    pollen_wait: f32,
    bubble_wait: f32,
    wells: [Well; 3],
    /// Per prop: how see-through it is now (1 = solid) and how hard it shakes.
    alpha: Vec<f32>,
    shake: Vec<f32>,
    scene: Scenery,
}

thread_local! {
    static AMB: RefCell<Option<Ambient>> = const { RefCell::new(None) };
}

fn with<R>(f: impl FnOnce(&mut Ambient) -> R) -> R {
    AMB.with(|cell| f(cell.borrow_mut().get_or_insert_with(|| Ambient::new(stages::first()))))
}

/// The colors of what moves over each land.
struct Look {
    glint: Color,
    bubble: Color,
    pollen: Color,
    /// Shadows of clouds, or pale mist where the colour is light.
    cloud: Color,
    /// How many butterflies there are (they keep to the trees).
    flies: usize,
    birds: bool,
}

impl Look {
    fn of(theme: Theme) -> Look {
        let glint = Color::new(0.88, 0.96, 1.0, 0.55);
        match theme {
            Theme::Slime => Look {
                glint,
                bubble: Color::new(0.86, 1.0, 0.50, 1.0),
                pollen: Color::new(1.0, 0.98, 0.85, 0.55),
                cloud: Color::new(0.0, 0.06, 0.04, 0.08),
                flies: 4,
                birds: true,
            },
            Theme::Skull => Look {
                glint: Color::new(0.75, 0.90, 0.82, 0.40),
                bubble: Color::new(0.55, 0.50, 0.66, 1.0),
                pollen: Color::new(0.90, 0.90, 0.82, 0.40),
                cloud: Color::new(0.85, 0.90, 0.88, 0.075),
                flies: 0,
                birds: true,
            },
            Theme::Beholder => Look {
                glint: Color::new(0.92, 1.0, 1.0, 0.70),
                bubble: Color::new(0.90, 0.60, 1.0, 1.0),
                pollen: Color::new(0.72, 1.0, 1.0, 0.75),
                cloud: Color::new(0.10, 0.02, 0.22, 0.09),
                flies: 0,
                birds: false,
            },
        }
    }
}

impl Ambient {
    fn new(land: &'static StageMap) -> Self {
        let scene = Scenery::new(land);
        let look = Look::of(scene.theme);
        let mut rng = Rng::new(0xA11CE);
        let clouds = (0..3)
            .map(|i| {
                let mut blobs = [(Vec2::ZERO, Vec2::ZERO); 4];
                for b in blobs.iter_mut() {
                    *b = (
                        vec2(rng.range(-70.0, 70.0), rng.range(-30.0, 30.0)),
                        vec2(rng.range(60.0, 100.0), rng.range(36.0, 60.0)),
                    );
                }
                Cloud { pos: vec2(i as f32 * 360.0 - 100.0, 90.0 + i as f32 * 170.0), blobs }
            })
            .collect();
        // Butterflies keep to the edges of the woods, away from the lanes.
        let homes: Vec<Vec2> = scene
            .props
            .iter()
            .filter(|p| p.leafy && p.foot.y < FIELD_H - 20.0)
            .map(|p| p.foot)
            .collect();
        let colors = [
            Color::new(1.0, 0.95, 0.6, 1.0),
            Color::new(1.0, 1.0, 1.0, 1.0),
            Color::new(1.0, 0.72, 0.4, 1.0),
            Color::new(0.75, 0.85, 1.0, 1.0),
        ];
        let flies = (0..look.flies)
            .filter_map(|i| {
                if homes.is_empty() {
                    return None;
                }
                let h = homes[(i * 7 + 3) % homes.len()];
                Some(Butterfly {
                    home: h + vec2(18.0, 10.0),
                    a: rng.range(0.35, 0.6),
                    b: rng.range(0.5, 0.9),
                    phase: rng.range(0.0, TAU),
                    color: colors[i % colors.len()],
                })
            })
            .collect();
        let wells = land.wells.map(|pos| Well {
            pos,
            level: 1.0,
            last_arcana: 0,
            occupied: false,
            flash: 0.0,
            seen: false,
        });
        let n = scene.props.len();
        Ambient {
            land,
            look,
            on: true,
            clock: 0.0,
            dt: 0.0,
            rng,
            parts: Vec::new(),
            clouds,
            flies,
            flock: None,
            bird_wait: 8.0,
            smoke_wait: 0.0,
            glint_wait: 0.0,
            pollen_wait: 0.0,
            bubble_wait: 0.0,
            wells,
            alpha: vec![1.0; n],
            shake: vec![0.0; n],
            scene,
        }
    }

    fn spawn(&mut self, kind: PartKind, pos: Vec2, vel: Vec2, life: f32, size: f32) {
        if self.parts.len() < MAX_PARTS {
            self.parts.push(Part { kind, pos, vel, age: 0.0, life, size });
        }
    }

    fn update(&mut self, dt: f32) {
        self.dt = dt;
        for w in self.wells.iter_mut() {
            w.flash = (w.flash - dt * 1.4).max(0.0);
        }
        if !self.on {
            self.parts.clear();
            self.flock = None;
            return;
        }
        self.clock += dt;
        let wind = 4.0 + 2.0 * (self.clock * 0.13).sin();

        // Water glints slide down the river.
        self.glint_wait -= dt;
        while self.glint_wait <= 0.0 && !self.scene.water.is_empty() {
            self.glint_wait += 0.05;
            let (p, flow) = self.scene.water[self.rng.below(self.scene.water.len())];
            let speed = self.rng.range(14.0, 24.0);
            let life = self.rng.range(0.9, 1.8);
            let size = self.rng.range(3.0, 7.0);
            self.spawn(PartKind::Glint, p, flow * speed, life, size);
        }
        // Bubbles on slime and tar, sparks out of the void.
        if !self.scene.pools.is_empty() {
            self.bubble_wait -= dt;
            if self.bubble_wait <= 0.0 {
                self.bubble_wait = 60.0 / self.scene.pools.len().clamp(60, 600) as f32 * self.rng.range(0.6, 1.4);
                let p = self.scene.pools[self.rng.below(self.scene.pools.len())];
                let up = if self.scene.theme == Theme::Beholder { -7.0 } else { 0.0 };
                let life = self.rng.range(1.2, 2.2);
                let size = self.rng.range(2.0, 4.2);
                self.spawn(PartKind::Bubble, p, vec2(0.0, up), life, size);
            }
        }
        // Chimney smoke.
        if !self.scene.chimneys.is_empty() {
            self.smoke_wait -= dt;
            if self.smoke_wait <= 0.0 {
                let ch = self.scene.chimneys[self.rng.below(self.scene.chimneys.len())];
                self.smoke_wait = self.rng.range(0.35, 0.6);
                let vel = vec2(wind + self.rng.range(-1.5, 1.5), -self.rng.range(11.0, 15.0));
                let life = self.rng.range(3.0, 4.2);
                let jitter = self.rng.range(-1.5, 1.5);
                self.spawn(PartKind::Smoke, ch + vec2(jitter, 0.0), vel, life, 2.5);
            }
        }
        // Motes rise from the wells, more when they hold more Arcana.
        for i in 0..3 {
            let w = self.wells[i];
            let rate = 0.4 + 2.2 * w.level;
            if w.level > 0.02 && self.rng.chance(rate * dt) {
                let a = self.rng.range(0.0, TAU);
                let d = self.rng.range(0.1, 0.8);
                let p = w.pos + vec2(a.cos() * RING_HALF.x * d, a.sin() * RING_HALF.y * d);
                let vel = vec2(self.rng.range(-3.0, 3.0), -self.rng.range(9.0, 16.0));
                let life = self.rng.range(1.8, 3.2);
                let size = self.rng.range(0.9, 1.8);
                self.spawn(PartKind::Mote, p, vel, life, size);
            }
        }
        // Pollen drifting on the wind.
        self.pollen_wait -= dt;
        if self.pollen_wait <= 0.0 {
            self.pollen_wait = self.rng.range(0.6, 1.2);
            let p = vec2(self.rng.range(-20.0, 700.0), self.rng.range(20.0, FIELD_H - 20.0));
            let vel = vec2(wind * 2.0, self.rng.range(-2.0, 2.0));
            let life = self.rng.range(5.0, 8.0);
            let size = self.rng.range(0.8, 1.3);
            self.spawn(PartKind::Pollen, p, vel, life, size);
        }
        for p in self.parts.iter_mut() {
            p.age += dt;
            p.pos += p.vel * dt;
            match p.kind {
                PartKind::Smoke => {
                    p.size += dt * 2.2;
                    p.vel.y *= 1.0 - dt * 0.15;
                }
                PartKind::Pollen => {
                    p.pos.y += (p.age * 1.7 + p.life).sin() * dt * 6.0;
                }
                PartKind::Spark => {
                    p.vel *= 1.0 - dt * 2.5;
                }
                _ => {}
            }
        }
        self.parts.retain(|p| p.age < p.life);

        // Cloud shadows drift right and wrap around.
        for c in self.clouds.iter_mut() {
            c.pos.x += dt * (6.0 + wind * 0.5);
            if c.pos.x > VIEW_W + 220.0 {
                c.pos.x = -220.0;
                c.pos.y = self.rng.range(40.0, FIELD_H - 40.0);
            }
        }
        // Now and then a few birds cross the sky.
        self.bird_wait -= dt;
        if self.look.birds && self.flock.is_none() && self.bird_wait <= 0.0 {
            self.bird_wait = self.rng.range(25.0, 40.0);
            let from_left = self.rng.chance(0.5);
            let y = self.rng.range(60.0, 420.0);
            let pos = vec2(if from_left { -40.0 } else { VIEW_W + 40.0 }, y);
            let vel = vec2(if from_left { 1.0 } else { -1.0 } * 75.0, self.rng.range(-18.0, 18.0));
            let n = 3 + self.rng.below(3);
            let birds = (0..n)
                .map(|k| {
                    let side = if k % 2 == 0 { 1.0 } else { -1.0 };
                    vec2(-(k as f32 * 9.0) * vel.x.signum(), side * k as f32 * 6.0 + self.rng.range(-2.0, 2.0))
                })
                .collect();
            self.flock = Some(Flock { pos, vel, birds });
        }
        if let Some(f) = self.flock.as_mut() {
            f.pos += f.vel * dt;
            if f.pos.x < -120.0 || f.pos.x > VIEW_W + 120.0 {
                self.flock = None;
            }
        }
        for s in self.shake.iter_mut() {
            *s = (*s - dt * 1.5).max(0.0);
        }
    }

    fn prop_angle(&self, i: usize) -> f32 {
        let p = &self.scene.props[i];
        let amp = p.sway;
        if amp == 0.0 || !self.on {
            return 0.0;
        }
        let gust = 0.75 + 0.25 * (self.clock * 0.31 + p.foot.x * 0.004).sin();
        amp * gust * (self.clock * p.speed + p.phase).sin() + self.shake[i] * amp * 1.6 * (self.clock * 19.0 + p.phase).sin()
    }

    fn draw_ground(&self) {
        self.scene.draw_ground();
        if self.on {
            for p in self.parts.iter().filter(|p| p.kind == PartKind::Glint) {
                let k = p.age / p.life;
                let a = (k * std::f32::consts::PI).sin() * self.look.glint.a;
                let dir = p.vel.normalize_or_zero();
                let tail = p.pos - dir * p.size;
                draw_line(tail.x, tail.y, p.pos.x, p.pos.y, 1.4, Color { a, ..self.look.glint });
            }
            for p in self.parts.iter().filter(|p| p.kind == PartKind::Bubble) {
                let k = p.age / p.life;
                let c = self.look.bubble;
                if self.scene.theme == Theme::Beholder {
                    let a = (k * std::f32::consts::PI).sin();
                    self.scene.soft_at(p.pos, vec2(p.size, p.size) * 1.8, Color { a: a * 0.6, ..c });
                    draw_circle(p.pos.x, p.pos.y, p.size * 0.28, Color::new(1.0, 1.0, 1.0, a));
                } else if k < 0.85 {
                    let r = p.size * (k / 0.85).sqrt();
                    draw_ellipse(p.pos.x, p.pos.y, r, r * 0.8, 0.0, Color { a: 0.35, ..c });
                    draw_ellipse_lines(p.pos.x, p.pos.y, r, r * 0.8, 0.0, 1.0, Color { a: 0.75, ..c });
                    draw_circle(p.pos.x - r * 0.3, p.pos.y - r * 0.3, r * 0.2, Color::new(1.0, 1.0, 1.0, 0.8));
                } else {
                    // It pops.
                    let t = (k - 0.85) / 0.15;
                    let r = p.size * (1.0 + t * 0.9);
                    draw_ellipse_lines(p.pos.x, p.pos.y, r, r * 0.8, 0.0, 1.0, Color { a: 0.8 * (1.0 - t), ..c });
                }
            }
        }
        self.scene.draw_shadows();
    }

    fn draw_well(&mut self, i: usize, arcana: i32, max: i32, occupied: bool, highlight: bool) {
        let level = (arcana as f32 / max.max(1) as f32).clamp(0.0, 1.0);
        let pos;
        {
            let w = &mut self.wells[i];
            if w.seen && arcana < w.last_arcana {
                w.flash = w.flash.max(0.6);
            }
            let summoned = w.seen && occupied && !w.occupied;
            if summoned {
                w.flash = 1.0;
            }
            w.seen = true;
            w.last_arcana = arcana;
            w.occupied = occupied;
            w.level = level;
            pos = w.pos;
            if summoned && self.on {
                for k in 0..18 {
                    let a = k as f32 / 18.0 * TAU;
                    let vel = vec2(a.cos() * 55.0, a.sin() * 40.0 - 10.0);
                    self.parts.push(Part { kind: PartKind::Spark, pos, vel, age: 0.0, life: 0.8, size: 1.6 });
                }
            }
        }
        let w = self.wells[i];
        let t = self.clock;
        let breath = 0.5 + 0.5 * (t * 1.6 + i as f32 * 2.1).sin();
        let (rx, ry) = (RING_HALF.x, RING_HALF.y);
        let s = &self.scene;
        // An emptied well goes dark: shade the painted glow.
        if level < 1.0 {
            s.soft_at(pos, vec2(rx * 1.5, ry * 1.5), Color::new(0.08, 0.20, 0.10, 0.75 * (1.0 - level)));
        }
        // Pale light breathing over the glowing ground.
        s.soft_at(pos, vec2(rx * 2.1 + breath * 4.0, ry * 2.1 + breath * 3.0), Color::new(0.80, 0.92, 1.0, (0.10 + 0.20 * level) * (0.7 + 0.3 * breath)));
        s.soft_at(pos, vec2(rx * 0.9, ry * 0.9), Color::new(1.0, 1.0, 1.0, 0.05 + 0.22 * level * breath));
        // A slow swirl in the light.
        for arm in 0..3 {
            for d in 0..7 {
                let k = d as f32 / 7.0;
                let ang = t * 0.7 + arm as f32 * TAU / 3.0 + k * 2.4;
                let rad = 0.12 + 0.62 * k;
                let p = pos + vec2(ang.cos() * rx * rad, ang.sin() * ry * rad);
                draw_circle(p.x, p.y, 1.1, Color::new(1.0, 1.0, 1.0, 0.45 * level * (1.0 - k)));
            }
        }
        // Runes around the rim light up one after another.
        let lit = ((t * 1.4) as usize + i * 4) % 12;
        let lit_k = (t * 1.4).fract();
        for k in 0..12 {
            let ang = k as f32 * TAU / 12.0 + t * 0.12;
            let p = pos + vec2(ang.cos() * rx * 0.86, ang.sin() * ry * 0.86);
            let tan = vec2(-ang.sin() * rx, ang.cos() * ry).normalize_or_zero() * 2.2;
            let glow = if k == lit { 1.0 - lit_k } else if (k + 1) % 12 == lit { 0.4 } else { 0.0 };
            let a = (0.22 + 0.6 * glow) * (0.25 + 0.75 * level);
            let c = Color::new(1.0, 0.94, 0.72, a);
            draw_line(p.x - tan.x, p.y - tan.y, p.x + tan.x, p.y + tan.y, 1.3, c);
        }
        // The painted crystals around the well catch the light.
        const CRYSTALS: [(f32, f32); 7] =
            [(-24.0, -21.0), (3.0, -26.0), (24.0, -21.0), (36.0, -5.0), (25.0, 9.0), (-16.0, 12.0), (-32.0, 1.0)];
        for (k, &(dx, dy)) in CRYSTALS.iter().enumerate() {
            let tw = (t * 1.9 + k as f32 * 1.7 + i as f32 * 0.9).sin();
            if tw > 0.75 && level > 0.05 {
                let a = (tw - 0.75) / 0.25 * (0.4 + 0.6 * level);
                let p = pos + vec2(dx, dy);
                let r = 2.0 + 2.5 * a;
                let c = Color::new(1.0, 1.0, 1.0, a);
                draw_line(p.x - r, p.y, p.x + r, p.y, 1.0, c);
                draw_line(p.x, p.y - r, p.x, p.y + r, 1.0, c);
                draw_circle(p.x, p.y, 1.2, c);
            }
        }
        // A burst when a hero is summoned on it or draws Arcana from it.
        if w.flash > 0.0 {
            let k = 1.0 - w.flash;
            let r = 1.0 + k * 1.2;
            draw_ellipse_lines(pos.x, pos.y, rx * r, ry * r, 0.0, 2.0, Color::new(0.85, 0.95, 1.0, w.flash));
            s.soft_at(pos, vec2(rx * 1.6, ry * 1.6), Color::new(0.9, 0.97, 1.0, 0.35 * w.flash));
        }
        if highlight {
            let pulse = (t * 5.0).sin() * 1.5;
            draw_ellipse_lines(pos.x, pos.y, rx + 6.0 + pulse, ry + 5.0 + pulse, 0.0, 2.5, WHITE);
        }
    }

    fn draw_sky(&self) {
        let s = &self.scene;
        if !self.on {
            return;
        }
        for p in &self.parts {
            let k = p.age / p.life;
            match p.kind {
                PartKind::Smoke => {
                    let a = 0.32 * (1.0 - k) * (k * 8.0).min(1.0);
                    s.soft_at(p.pos, vec2(p.size, p.size) * 1.6, Color::new(0.88, 0.88, 0.9, a));
                }
                PartKind::Mote => {
                    let a = (k * std::f32::consts::PI).sin() * 0.85;
                    s.soft_at(p.pos, vec2(p.size, p.size) * 3.0, Color::new(0.75, 0.9, 1.0, a * 0.5));
                    draw_circle(p.pos.x, p.pos.y, p.size * 0.6, Color::new(1.0, 1.0, 1.0, a));
                }
                PartKind::Spark => {
                    let a = 1.0 - k;
                    draw_circle(p.pos.x, p.pos.y, p.size, Color::new(0.9, 0.97, 1.0, a));
                }
                PartKind::Pollen => {
                    let a = (k * std::f32::consts::PI).sin() * self.look.pollen.a;
                    draw_circle(p.pos.x, p.pos.y, p.size, Color { a, ..self.look.pollen });
                }
                PartKind::Glint | PartKind::Bubble => {}
            }
        }
        for f in &self.flies {
            let t = self.clock + f.phase;
            let p = f.home + vec2((t * f.a).sin() * 28.0 + (t * 1.3).sin() * 5.0, (t * f.b).cos() * 14.0 - 12.0 + (t * 2.1).sin() * 3.0);
            let flap = (t * 16.0).sin().abs();
            let c = f.color;
            draw_ellipse(p.x - 1.6 * flap, p.y, 2.0 * flap + 0.4, 1.8, 0.0, c);
            draw_ellipse(p.x + 1.6 * flap, p.y, 2.0 * flap + 0.4, 1.8, 0.0, c);
            draw_circle(p.x, p.y, 0.6, Color::new(0.2, 0.15, 0.1, 1.0));
        }
        if let Some(fl) = &self.flock {
            for (k, b) in fl.birds.iter().enumerate() {
                let p = fl.pos + *b;
                let flap = (self.clock * 11.0 + k as f32 * 1.3).sin() * 3.0;
                // Shadow on the ground far below.
                let sh = p + vec2(26.0, 70.0);
                draw_line(sh.x - 4.0, sh.y - flap * 0.5, sh.x, sh.y, 1.5, Color::new(0.0, 0.1, 0.0, 0.12));
                draw_line(sh.x, sh.y, sh.x + 4.0, sh.y - flap * 0.5, 1.5, Color::new(0.0, 0.1, 0.0, 0.12));
                let c = Color::new(0.16, 0.13, 0.13, 0.9);
                draw_line(p.x - 5.0, p.y - flap, p.x, p.y, 1.6, c);
                draw_line(p.x, p.y, p.x + 5.0, p.y - flap, 1.6, c);
            }
        }
        for c in &self.clouds {
            for (off, r) in &c.blobs {
                s.soft_at(c.pos + *off, *r, self.look.cloud);
            }
        }
    }

    /// Fades a prop when a unit stands behind it, and shakes bushes and
    /// trees that a monster brushes past.
    fn update_cover(&mut self, actors: &[(Vec2, f32, bool)]) {
        let dt = self.dt;
        for i in 0..self.scene.props.len() {
            let foot = self.scene.props[i].foot;
            let cover = self.scene.cover_rect(i);
            let behind = actors.iter().any(|&(p, r, _)| {
                p.y + r * 0.8 < foot.y
                    && p.x + r > cover.x
                    && p.x - r < cover.x + cover.w
                    && p.y + r > cover.y
                    && p.y - r < cover.y + cover.h
            });
            let target = if behind { 0.45 } else { 1.0 };
            self.alpha[i] += (target - self.alpha[i]) * (dt * 10.0).min(1.0);
            if self.on {
                let brushed = actors.iter().any(|&(p, r, monster)| monster && p.distance(foot) < r + 14.0);
                if brushed {
                    self.shake[i] = 1.0;
                }
            }
        }
    }
}

// ------------------------------------------------------------- public API

/// Moves everything one frame on. Call once per frame, before drawing.
pub fn tick(dt: f32) {
    with(|a| a.update(dt));
}

/// Shows another stage's land. Does nothing when it's already the one.
pub fn set_land(land: &'static StageMap) {
    AMB.with(|cell| {
        let mut slot = cell.borrow_mut();
        if slot.as_ref().is_some_and(|a| std::ptr::eq(a.land, land)) {
            return;
        }
        let on = slot.as_ref().is_none_or(|a| a.on);
        *slot = Some(Ambient { on, ..Ambient::new(land) });
    });
}

/// Turns the map's motion on or off. Returns the new state.
pub fn toggle() -> bool {
    with(|a| {
        a.on = !a.on;
        a.on
    })
}

/// Ground, water glints and the props' ground shadows.
pub fn draw_ground() {
    with(|a| a.draw_ground());
}

pub fn draw_well(i: usize, arcana: i32, max: i32, occupied: bool, highlight: bool) {
    with(|a| a.draw_well(i, arcana, max, occupied, highlight));
}

pub fn prop_count() -> usize {
    with(|a| a.scene.props.len())
}

/// Where each prop's foot is, for sorting it with the units.
pub fn prop_foot_y(i: usize) -> f32 {
    with(|a| a.scene.props[i].foot.y)
}

/// `actors`: position, radius and whether it's a monster, for every unit
/// and monster on the field.
pub fn update_cover(actors: &[(Vec2, f32, bool)]) {
    with(|a| a.update_cover(actors));
}

pub fn draw_prop(i: usize) {
    with(|a| a.scene.draw_prop(i, a.prop_angle(i), a.alpha[i]));
}

/// Every prop at once, in depth order, for screens without units.
pub fn draw_all_props() {
    with(|a| {
        for i in 0..a.scene.props.len() {
            a.scene.draw_prop(i, a.prop_angle(i), 1.0);
        }
    });
}

/// Smoke, motes, pollen, butterflies, birds and cloud shadows, above
/// everything on the field.
pub fn draw_sky() {
    with(|a| a.draw_sky());
}
