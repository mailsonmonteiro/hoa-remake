//! REMAKE CHANGE 26: the Alchemist and what it can turn into, the Druid and
//! the Necromancer: flasks and puddles, roots, thorn trees and skeletons.
//! Nothing here draws; src/alchemy_art.rs does. Every number is a START value,
//! kept in step with progression.alchemist_line in hoa_balance.yaml.

use crate::audio::{Sfx, play_at};
use crate::battle::*;
use crate::data::*;
use crate::map::*;
use macroquad::prelude::{Vec2, vec2};

/// A puddle: damage per second, seconds it lasts, reach in px (an ellipse, like ranges).
pub const PUDDLE: (f32, f32, f32) = (4.0, 4.0, 40.0);
/// Share of an Alchemist's extra damage (runes, artifacts, levels) that each
/// second in the puddle gets. The splash gets all of it.
pub const PUDDLE_BONUS: f32 = 0.25;
pub const PUDDLE_TICK: f32 = 0.5;
pub const FLASK_SPEED: f32 = 300.0;
/// Flasks changed by each spell you play, for every Alchemist in the field.
pub const MIX_FLASKS: u8 = 3;
/// Thunder: seconds of stun where the flask lands.
pub const MIX_STUN: f32 = 0.6;
/// Cure: health a second for your units in the puddle.
pub const MIX_HEAL: f32 = 8.0;
/// Endurance: damage a unit's shield takes before its health does.
pub const MIX_GUARD: f32 = 15.0;
/// Eagle Eyes: the puddle reaches this much further (twice the area).
pub const MIX_REACH: f32 = 1.4;

/// Druid: seconds a monster can't walk after a hit (half on a boss).
pub const ROOT: f32 = 1.2;
/// Thorn tree: health, seconds between two, how many one Druid keeps.
pub const TREE: (f32, f32, f32) = (90.0, 10.0, 2.0);
/// Druid near a well: reach in px, Arcana put back every 5 s, most per stage.
pub const REFILL: (f32, f32, f32) = (40.0, 2.0, 40.0);

/// Skeleton: health, damage a second, reach, seconds it lasts, how many one Necromancer keeps.
pub const SKELETON: (f32, f32, f32, f32, f32) = (50.0, 6.0, 40.0, 15.0, 3.0);
/// Extra skeleton health per battle level of its Necromancer.
pub const SKELETON_HP_LEVEL: f32 = 10.0;

/// A flask in the air. It follows its monster, and lands where that last stood.
#[derive(Clone, Debug)]
pub struct Flask {
    pub pos: Vec2,
    pub from: Vec2,
    pub to: Vec2,
    target: u32,
    dmg: f32,
    dps: f32,
    pub mix: Option<CardKind>,
    curse: u32,
}

#[derive(Clone, Debug)]
pub struct Puddle {
    pub pos: Vec2,
    pub reach: f32,
    pub left: f32,
    pub mix: Option<CardKind>,
    dps: f32,
    tick: f32,
}

#[derive(Clone, Debug, Default)]
pub struct Alchemy {
    pub flasks: Vec<Flask>,
    pub puddles: Vec<Puddle>,
    /// The spell in an Alchemist's next flasks: unit, spell, flasks left.
    mixes: Vec<(u32, CardKind, u8)>,
    /// Arcana Druids put back into the wells this stage.
    pub refilled: i32,
}

impl Alchemy {
    /// The spell in this Alchemist's next flask.
    pub fn mix_of(&self, unit: u32) -> Option<CardKind> {
        self.mixes.iter().find(|m| m.0 == unit).map(|m| m.1)
    }

    /// An Alchemist lets go of a flask.
    pub fn throw(&mut self, u: &Unit, e: &Enemy) {
        let mix = self.mix_of(u.id);
        if let Some(m) = self.mixes.iter_mut().find(|m| m.0 == u.id) {
            m.2 -= 1;
        }
        self.mixes.retain(|m| m.2 > 0);
        let dmg = u.dmg.max(0.0);
        let extra = dmg - base_hero(CardKind::Alchemist).dmg;
        let from = u.pos + vec2(0.0, -14.0);
        self.flasks.push(Flask {
            pos: from,
            from,
            to: e.pos,
            target: e.id,
            dmg,
            dps: (PUDDLE.0 + extra * PUDDLE_BONUS).max(0.0),
            mix,
            curse: u.curse_stacks,
        });
    }
}

impl Battle {
    /// Every spell card played goes into the next flasks too.
    pub fn mix_spell(&mut self, k: CardKind) {
        for u in self.units.iter().filter(|u| u.kind == UnitKind::Hero(CardKind::Alchemist)) {
            self.alchemy.mixes.retain(|m| m.0 != u.id);
            self.alchemy.mixes.push((u.id, k, MIX_FLASKS));
        }
    }

    pub fn update_alchemy(&mut self, dt: f32) {
        self.fly_flasks(dt);
        self.soak_puddles(dt);
        self.druids(dt);
        self.skeletons(dt);
    }

    fn fly_flasks(&mut self, dt: f32) {
        let Battle { alchemy, enemies, units, effects, .. } = self;
        let Alchemy { flasks, puddles, .. } = alchemy;
        flasks.retain_mut(|f| {
            if let Some(e) = enemies.iter().find(|e| e.id == f.target && e.hp > 0.0) {
                f.to = e.pos;
            }
            let way = f.to - f.pos;
            let step = FLASK_SPEED * dt;
            if way.length() > step.max(4.0) {
                f.pos += way.normalize_or_zero() * step;
                return true;
            }
            let reach = PUDDLE.2 * if f.mix == Some(CardKind::EagleEyes) { MIX_REACH } else { 1.0 };
            for e in enemies.iter_mut().filter(|e| e.hp > 0.0 && in_range(f.to, e.pos, reach)) {
                hit_enemy(e, f.dmg);
                match f.mix {
                    Some(CardKind::Thunder) => {
                        e.stun = e.stun.max(MIX_STUN * if e.kind.is_boss() { BOSS_STUN } else { 1.0 });
                    }
                    Some(CardKind::Curse) => curse_enemy(e, 1),
                    _ => {}
                }
            }
            if f.mix == Some(CardKind::Endurance) {
                for u in units.iter_mut().filter(|u| in_range(f.to, u.pos, reach)) {
                    u.guard = MIX_GUARD;
                }
            }
            play_at(Sfx::FlaskBreak, f.to);
            curse_area(enemies, effects, f.to, f.curse);
            effects.push(Effect { kind: EffectKind::Shatter(f.mix), pos: f.to, t: 0.0, dur: 0.35 });
            puddles.push(Puddle { pos: f.to, reach, left: PUDDLE.1, mix: f.mix, dps: f.dps, tick: PUDDLE_TICK });
            false
        });
    }

    fn soak_puddles(&mut self, dt: f32) {
        let Battle { alchemy, enemies, units, .. } = self;
        for p in alchemy.puddles.iter_mut() {
            p.left -= dt;
            p.tick -= dt;
            if p.tick > 1e-4 {
                continue;
            }
            p.tick += PUDDLE_TICK;
            for e in enemies.iter_mut().filter(|e| e.hp > 0.0 && in_range(p.pos, e.pos, p.reach)) {
                hit_enemy(e, p.dps * PUDDLE_TICK);
            }
            if p.mix == Some(CardKind::Cure) {
                for u in units.iter_mut().filter(|u| u.hp > 0.0 && in_range(p.pos, u.pos, p.reach)) {
                    u.hp = (u.hp + MIX_HEAL * PUDDLE_TICK).min(u.max_hp);
                }
            }
        }
        alchemy.puddles.retain(|p| p.left > 1e-4);
    }

    fn count_allies(&self, kind: AllyKind, owner: u32) -> usize {
        self.units.iter().filter(|u| u.kind == UnitKind::Ally(kind) && u.owner == owner && u.hp > 0.0).count()
    }

    fn druids(&mut self, dt: f32) {
        let mut grow = Vec::new();
        for i in 0..self.units.len() {
            if self.units[i].kind != UnitKind::Hero(CardKind::Druid) {
                continue;
            }
            let (id, pos) = (self.units[i].id, self.units[i].pos);
            // Arcana back into the well beside it.
            if let Some(r) = self.rings.iter().position(|r| in_range(pos, r.pos, REFILL.0)) {
                self.units[i].work_timer -= dt;
                if self.units[i].work_timer <= 0.0 {
                    self.units[i].work_timer += 5.0;
                    let full = self.mods.ring_arcana + if r == 0 { self.mods.summoner_ring_bonus } else { 0 };
                    let put = (REFILL.1 as i32)
                        .min(full - self.rings[r].arcana)
                        .min(REFILL.2 as i32 - self.alchemy.refilled);
                    if put > 0 {
                        self.rings[r].arcana += put;
                        self.alchemy.refilled += put;
                        let at = self.rings[r].pos;
                        self.fx(EffectKind::Text(format!("well +{put}")), at + vec2(0.0, -10.0), 1.0);
                    }
                }
            }
            // A thorn tree between it and the nearest monster.
            let u = &mut self.units[i];
            u.ally_timer = (u.ally_timer - dt).max(0.0);
            if u.ally_timer > 0.0 || self.count_allies(AllyKind::Tree, id) >= TREE.2 as usize {
                continue;
            }
            let near = self.enemies.iter().filter(|e| e.hp > 0.0).min_by(|a, b| a.pos.distance(pos).total_cmp(&b.pos.distance(pos)));
            let Some(e) = near.filter(|e| in_range(pos, e.pos, self.units[i].range)) else { continue };
            let way = (e.pos - pos).normalize_or(vec2(1.0, 0.0));
            let far = (e.pos.distance(pos) * 0.6).clamp(34.0, 70.0);
            // Straight ahead, or a little to either side when that spot is taken.
            let spot = [0.0f32, 0.5, -0.5, 1.0, -1.0]
                .iter()
                .map(|a| pos + Vec2::from_angle(*a).rotate(way) * far)
                .find(|p| self.open_ground(*p));
            if let Some(p) = spot {
                self.units[i].ally_timer = TREE.1;
                grow.push((id, p));
            }
        }
        for (owner, p) in grow {
            self.add_ally(AllyKind::Tree, p, TREE.0, f32::INFINITY, owner);
            self.fx(EffectKind::Grow, p, 0.5);
            play_at(Sfx::TreeGrows, p);
        }
    }

    /// Nobody stands here, and a monster could.
    fn open_ground(&self, p: Vec2) -> bool {
        p.x > 8.0
            && p.y > 8.0
            && p.x < FIELD_W - 8.0
            && p.y < FIELD_H - 8.0
            && !self.grid.blocked_at(p)
            && !self.units.iter().any(|u| persp_gap(u.pos, p) < MIN_UNIT_GAP)
    }

    /// A monster just died here: the first Necromancer near it with room for
    /// one more skeleton raises it.
    pub fn raise_dead(&mut self, at: Vec2) {
        let who = self
            .units
            .iter()
            .find(|u| {
                u.kind == UnitKind::Hero(CardKind::Necromancer)
                    && in_range(u.pos, at, u.range)
                    && self.count_allies(AllyKind::Skeleton, u.id) < SKELETON.4 as usize
            })
            .map(|u| (u.id, u.level));
        let Some((owner, level)) = who else { return };
        self.add_ally(AllyKind::Skeleton, at, SKELETON.0 + SKELETON_HP_LEVEL * level as f32, SKELETON.3, owner);
        self.fx(EffectKind::Rise, at, 0.5);
        play_at(Sfx::DeadRise, at);
    }

    fn skeletons(&mut self, dt: f32) {
        let Battle { units, enemies, effects, .. } = self;
        for u in units.iter_mut().filter(|u| u.kind == UnitKind::Ally(AllyKind::Skeleton)) {
            u.life -= dt;
            if u.life <= 0.0 {
                u.hp = 0.0;
                continue;
            }
            u.ally_timer -= dt;
            if u.ally_timer > 0.0 {
                continue;
            }
            let near = enemies
                .iter_mut()
                .filter(|e| e.hp > 0.0 && in_range(u.pos, e.pos, SKELETON.2))
                .min_by(|a, b| a.pos.distance(u.pos).total_cmp(&b.pos.distance(u.pos)));
            match near {
                Some(e) => {
                    u.ally_timer = 1.0;
                    u.facing = (e.pos - u.pos).normalize_or_zero();
                    hit_enemy(e, SKELETON.1);
                    play_at(Sfx::ArrowHit, e.pos);
                    effects.push(Effect { kind: EffectKind::Slash, pos: e.pos, t: 0.0, dur: 0.2 });
                }
                None => u.ally_timer = 0.0,
            }
        }
    }
}
