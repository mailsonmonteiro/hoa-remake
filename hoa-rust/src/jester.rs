//! REMAKE CHANGE 27: the Jester and what it can turn into, the Pirate and the
//! Outlaw: random blows, the thrown card, the blunderbuss and the thief's two pistols.
//! Nothing here draws; src/jester_art.rs does. Every number is a START value,
//! kept in step with progression.jester_line in hoa_balance.yaml.

use crate::audio::{Sfx, play_at};
use crate::battle::*;
use crate::data::*;
use crate::map::*;
use crate::rng::Rng;
use macroquad::prelude::{Vec2, vec2};

/// A Jester's blow is a whole number this far under or over its damage: 9 is 2 to 16.
pub const JESTER_SPREAD: f32 = 7.0;
/// Added to that per battle level (with 2 more damage: 1 at the low end, 3 at the high one).
pub const JESTER_SPREAD_LEVEL: f32 = 1.0;
/// The card thrown on a discard: share of its Arcana cost as damage, and the least it does.
pub const CARD_THROW: (f32, f32) = (0.5, 5.0);
/// Pirate: how wide the shot is, in degrees.
pub const PIRATE_CONE: f32 = 50.0;
/// Crystals for each monster a Pirate kills, and the most in one stage for all of them.
pub const PIRATE_PAY: (i32, i32) = (1, 25);
/// Outlaw: Arcana from the first shot that hits each monster.
pub const OUTLAW_STEAL: i32 = 1;
/// Outlaw: one attack is a shot from each pistol, each with an equal share of
/// its damage: how many, and the seconds between them (0.3 as drawn).
pub const OUTLAW_SHOTS: (f32, f32) = (2.0, 0.3);

/// The left pistol's shot, still to come after the right one's.
#[derive(Clone, Copy, Debug)]
pub struct SecondShot {
    pub wait: f32,
    pub target: u32,
    pub dmg: f32,
}

/// Seconds from the first shot to the second. An Outlaw fast enough to cut its
/// drawn attack short (src/sprites.rs) shoots the second one sooner too.
pub fn shot_gap(delay: f32, hit_frame: f32) -> f32 {
    const DRAWN_AFTER_HIT: f32 = 12.0 / 20.0;
    let room = (ATTACK_END_FRAME - hit_frame) / 60.0 + delay;
    OUTLAW_SHOTS.1 * (room / DRAWN_AFTER_HIT).min(1.0)
}

/// One pistol shot. Only an attack's first one carries the hero's Curse, so an
/// attack still curses once.
pub(crate) fn pistol_shot(from: Vec2, e: &Enemy, dmg: f32, curse: u32) -> Projectile {
    play_at(Sfx::PistolShot, from);
    Projectile {
        kind: ProjKind::Bullet,
        pos: from,
        dir: (e.pos - from).normalize_or_zero(),
        speed: 600.0,
        dmg,
        target: e.id,
        curse,
        done: false,
    }
}

/// What a card does when a Jester throws it.
pub fn throw_damage(c: &Card) -> f32 {
    (c.cost() as f32 * CARD_THROW.0).max(CARD_THROW.1)
}

/// The lowest and highest blow of a unit with this damage and spread.
pub fn blows(dmg: f32, spread: f32) -> (i32, i32) {
    let low = (dmg - spread).round().max(0.0) as i32;
    (low, ((dmg + spread).round() as i32).max(low))
}

pub fn roll(dmg: f32, spread: f32, rng: &mut Rng) -> f32 {
    let (low, high) = blows(dmg, spread);
    (low + rng.below((high - low + 1) as usize) as i32) as f32
}

/// "2 to 16" for a Jester, None for everyone who always hits the same.
pub fn roll_text(kind: CardKind, dmg: f32, spread: f32) -> Option<String> {
    let (low, high) = blows(dmg, spread);
    (kind == CardKind::Jester).then(|| format!("{low} to {high}"))
}

/// True when `p` is inside a Pirate's shot from `from` toward `aim`, on the
/// flattened ground that ranges use.
pub fn in_cone(from: Vec2, aim: Vec2, p: Vec2, range: f32) -> bool {
    let flat = |v: Vec2| vec2(v.x, v.y / PERSPECTIVE).normalize_or_zero();
    let (a, b) = (flat(aim - from), flat(p - from));
    in_range(from, p, range) && (b == Vec2::ZERO || a.dot(b) >= (PIRATE_CONE / 2.0).to_radians().cos())
}

impl Battle {
    /// REMAKE CHANGE 27: one of your Jesters, Pirates or Outlaws throws the
    /// discarded card, the one nearest a monster, at that monster.
    pub(crate) fn throw_card(&mut self, card: &Card) {
        let nearest = self
            .units
            .iter()
            .filter(|u| matches!(u.kind, UnitKind::Hero(k) if k.base_form() == CardKind::Jester))
            .flat_map(|u| self.enemies.iter().filter(|e| e.hp > 0.0).map(move |e| (u, e)))
            .min_by(|a, b| persp_dist(a.0.pos, a.1.pos).total_cmp(&persp_dist(b.0.pos, b.1.pos)));
        let Some((u, e)) = nearest else { return };
        let pos = u.pos + vec2(0.0, -14.0);
        play_at(Sfx::CardThrow, u.pos);
        self.projectiles.push(Projectile {
            kind: ProjKind::Card,
            pos,
            dir: (e.pos - pos).normalize_or_zero(),
            speed: 600.0,
            dmg: throw_damage(card),
            target: e.id,
            curse: u.curse_stacks,
            done: false,
        });
    }
}

/// A Pirate fires: everything in the cone is hit, and what dies pays.
pub fn blast(u: &Unit, aim: Vec2, enemies: &mut [Enemy], effects: &mut Vec<Effect>, plunder: &mut i32) {
    play_at(Sfx::Blunderbuss, u.pos);
    effects.push(Effect { kind: EffectKind::Blast((aim - u.pos).normalize_or_zero(), u.range), pos: u.pos, t: 0.0, dur: 0.3 });
    for e in enemies.iter_mut().filter(|e| e.hp > 0.0 && in_cone(u.pos, aim, e.pos, u.range)) {
        hit_enemy(e, u.dmg.max(0.0));
        if e.hp <= 0.0 && *plunder < PIRATE_PAY.1 {
            *plunder += PIRATE_PAY.0;
            play_at(Sfx::Loot, e.pos);
            effects.push(Effect { kind: EffectKind::Loot(PIRATE_PAY.0), pos: e.pos + vec2(0.0, -14.0), t: 0.0, dur: 1.0 });
        }
    }
}
