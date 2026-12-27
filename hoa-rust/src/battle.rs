//! One stage: the board, units, slimes, the hand and Arcana.
//! Nothing here draws; main.rs and draw.rs read this state.
//! Rules follow the balancing file hoa-source/hoa_balance.yaml (the original
//! taxonomy with the remake's changes marked REMAKE).

use crate::audio::{Sfx, play, play_at};
use crate::alchemy::Alchemy;
use crate::jester::{JESTER_SPREAD, JESTER_SPREAD_LEVEL, OUTLAW_SHOTS, OUTLAW_STEAL, SecondShot, pistol_shot, shot_gap};
use crate::data::*;
use crate::map::*;
use crate::stages::{MAX_SPAWNS, StageMap};
use crate::progression::{Mods, StagePlan};
use crate::rng::Rng;
use macroquad::prelude::{Vec2, vec2};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum UnitKind {
    Summoner,
    Hero(CardKind),
    /// REMAKE CHANGE 26: a thorn tree or a skeleton. It has no card, and can't
    /// be levelled, sacrificed or given a spell.
    Ally(AllyKind),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum AllyKind {
    Tree,
    Skeleton,
}

#[derive(Clone, Debug)]
pub struct Unit {
    pub id: u32,
    pub kind: UnitKind,
    pub pos: Vec2,
    pub hp: f32,
    pub max_hp: f32,
    pub dmg: f32,
    /// CD_Max in seconds.
    pub delay: f32,
    pub range: f32,
    pub regen: f32,
    pub hit_frame: f32,
    /// CD: counts down between attacks.
    pub cooldown: f32,
    /// Seconds into the attack animation, while attacking.
    pub anim: Option<f32>,
    hit_done: bool,
    pub target: Option<u32>,
    pub ring: Option<usize>,
    pub work_timer: f32,
    /// Seconds since this unit last collected Arcana from its well, None until
    /// it has. The Cleric's jump peaks when it is set (looks and sound only).
    pub since_collect: Option<f32>,
    regen_timer: f32,
    /// Curse cards on this unit; each hit lowers the target's resistance by 0.5 per card.
    pub curse_stacks: u32,
    pub flash: f32,
    pub facing: Vec2,
    pub buffs: Vec<CardKind>,
    /// The card it was summoned with: its runes and artifacts carry over to
    /// the hero it evolves into.
    pub card: Option<Card>,
    /// Battle levels bought with Arcana, 0 to UPGRADE_MAX. They end with the unit.
    pub level: u8,
    /// A Hunter's critical multiplier and a Barbarian's stun, which levels raise.
    pub crit_x: f32,
    pub stun_s: f32,
    /// Jester: how far a blow can fall under or over `dmg` (change 27).
    pub spread: f32,
    /// Outlaw: the left pistol's shot, while it is still to come (change 27).
    pub(crate) second_shot: Option<SecondShot>,
    /// Damage an Endurance flask's shield still takes for it (change 26).
    pub guard: f32,
    /// Trees and skeletons: seconds left, and whose they are.
    pub life: f32,
    pub owner: u32,
    /// Druid: seconds to its next tree. Skeleton: to its next blow.
    pub ally_timer: f32,
}

impl Unit {
    pub fn radius(&self) -> f32 {
        match self.kind {
            UnitKind::Summoner => 15.0,
            UnitKind::Hero(_) => 12.0,
            UnitKind::Ally(_) => 9.0,
        }
    }
    pub fn is_summoner(&self) -> bool {
        self.kind == UnitKind::Summoner
    }
    /// True once the unit has landed at least one attack (for drawing only).
    pub fn has_attacked(&self) -> bool {
        self.hit_done
    }
    pub fn is_ally(&self) -> bool {
        matches!(self.kind, UnitKind::Ally(_))
    }
    pub fn is_worker(&self) -> bool {
        self.kind == UnitKind::Hero(CardKind::Cleric)
    }
    /// Damage per second against one monster, arrows and critical hits aside.
    pub fn dps(&self) -> f32 {
        self.dmg.max(0.0) / (self.delay + ATTACK_END_FRAME / 60.0)
    }
    /// REMAKE CHANGE 14: turns a base hero into its evolution, fully healed.
    /// Runes, artifacts, weapon spells and battle levels all count for the new
    /// class, and it never ends up with less health, damage, range or damage
    /// per second than it had.
    pub fn evolve(&mut self, to: CardKind) -> bool {
        let UnitKind::Hero(from) = self.kind else { return false };
        if !from.evolutions().contains(&to) {
            return false;
        }
        let old = self.clone();
        let mut card = self.card.clone().unwrap_or(Card::new(from));
        card.kind = to;
        let s = card.hero_stats();
        let count = |k: CardKind| old.buffs.iter().filter(|b| **b == k).count() as f32;
        self.kind = UnitKind::Hero(to);
        self.card = Some(card);
        self.max_hp = s.hp + 100.0 * count(CardKind::Endurance);
        self.dmg = s.dmg - count(CardKind::Curse);
        self.range = s.range + 30.0 * count(CardKind::EagleEyes);
        self.delay = s.delay;
        for _ in 0..self.level {
            self.gain_level();
        }
        self.max_hp = self.max_hp.max(old.max_hp);
        self.dmg = self.dmg.max(old.dmg);
        self.range = self.range.max(old.range);
        self.regen = (s.regen + count(CardKind::Endurance)).max(old.regen);
        if self.dps() < old.dps() {
            self.delay = (self.dmg / old.dps() - ATTACK_END_FRAME / 60.0).max(0.0);
        }
        self.hp = self.max_hp;
        self.hit_frame = s.hit_frame;
        self.spread = 0.0;
        // It strikes at once, like a hero just summoned.
        self.cooldown = 0.0;
        self.anim = None;
        self.hit_done = false;
        true
    }
    /// Arcana for the next battle level, or None at the last one.
    pub fn upgrade_price(&self) -> Option<i32> {
        (self.level < UPGRADE_MAX && !self.is_ally()).then(|| UPGRADE_PRICE * (self.level as i32 + 1))
    }
    /// One battle level: more health, a full heal, and the class's own gains.
    pub fn level_up(&mut self) {
        self.level += 1;
        self.gain_level();
        self.hp = self.max_hp;
    }
    fn gain_level(&mut self) {
        self.max_hp *= UPGRADE_HP;
        let UnitKind::Hero(k) = self.kind else { return };
        if let Some(g) = level_gain(k) {
            self.dmg = (self.dmg + g.dmg_add) * g.dmg_x;
            self.range *= g.range_x;
            self.delay *= g.delay_x;
            self.stun_s += g.stun_add;
            self.crit_x *= g.crit_x;
        }
        if k == CardKind::Jester {
            self.spread += JESTER_SPREAD_LEVEL;
        }
    }
}

#[derive(Clone, Debug)]
pub struct Enemy {
    pub id: u32,
    pub kind: EnemyKind,
    pub pos: Vec2,
    pub hp: f32,
    pub max_hp: f32,
    pub cooldown: f32,
    /// RES_BONUS: Curse makes it negative, so the slime takes more damage.
    pub res_bonus: f32,
    /// Distance walked so far (heroes shoot the one that has come farthest).
    pub travelled: f32,
    pub target: Option<u32>,
    pub flash: f32,
    pub phase: f32,
    pub attacking: bool,
    /// Seconds left of a Barbarian's stun.
    pub stun: f32,
    /// Seconds a Druid's roots still hold it: it can hit but not walk.
    pub root: f32,
    /// An Outlaw has already stolen from it.
    pub robbed: bool,
    /// Share of damage an Elder Beholder nearby takes off.
    pub shield: f32,
    /// Boss skills: quarters of health lost (Slime King), heal timer (Skull Lord).
    quarters: u8,
    skill_cd: f32,
}

impl Enemy {
    pub fn new(id: u32, kind: EnemyKind, pos: Vec2, phase: f32) -> Self {
        let hp = kind.stats().hp;
        Enemy {
            id,
            kind,
            pos,
            hp,
            max_hp: hp,
            cooldown: 0.0,
            res_bonus: 0.0,
            travelled: 0.0,
            target: None,
            flash: 0.0,
            phase,
            attacking: false,
            stun: 0.0,
            root: 0.0,
            robbed: false,
            shield: 0.0,
            quarters: 0,
            skill_cd: SKULL_HEAL.2,
        }
    }
    pub fn radius(&self) -> f32 {
        self.kind.stats().radius
    }
    pub fn cursed(&self) -> bool {
        self.res_bonus < 0.0
    }
    /// Quarters of its health a Slime King has lost (for drawing only).
    pub fn quarters_lost(&self) -> u8 {
        self.quarters
    }
    /// Seconds to a Skull Lord's next heal (for drawing only).
    pub fn skill_timer(&self) -> f32 {
        self.skill_cd
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ProjKind {
    Arrow,
    Fire,
    /// Change 27: an Outlaw's bullet, and the card a Jester throws.
    Bullet,
    Card,
}

#[derive(Clone, Debug)]
pub struct Projectile {
    pub kind: ProjKind,
    pub pos: Vec2,
    pub dir: Vec2,
    pub speed: f32,
    pub dmg: f32,
    pub target: u32,
    pub curse: u32,
    pub done: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum EffectKind {
    Slash,
    Pentagram,
    CurseArea,
    Thunder,
    Heal,
    Buff(CardKind),
    Puff(f32),
    Text(String),
    Sacrifice,
    Summon,
    /// Fire Mage splash.
    Burst,
    /// Barbarian stun.
    Stomp,
    /// Elder Beholder's gaze, from `pos` to here.
    Gaze(Vec2),
    /// Skull Lord's heal.
    Mend,
    /// Change 26: a flask breaking, a tree growing, a skeleton rising.
    Shatter(Option<CardKind>),
    Grow,
    Rise,
    /// Change 27: a Pirate's shot (direction, range), and what a kill pays.
    Blast(Vec2, f32),
    Loot(i32),
}

#[derive(Clone, Debug)]
pub struct Effect {
    pub kind: EffectKind,
    pub pos: Vec2,
    pub t: f32,
    pub dur: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    Won,
    Lost,
}

#[derive(Clone, Debug)]
pub struct Ring {
    pub pos: Vec2,
    pub arcana: i32,
}

/// A spawner row that has been called and is still spawning.
#[derive(Clone, Debug)]
struct ActiveRow {
    monster: EnemyKind,
    left: u16,
    interval: f32,
    cd: f32,
}

pub struct Battle {
    /// The land it's fought on.
    pub map: &'static StageMap,
    pub units: Vec<Unit>,
    pub enemies: Vec<Enemy>,
    pub projectiles: Vec<Projectile>,
    pub effects: Vec<Effect>,
    pub alchemy: Alchemy,
    pub rings: Vec<Ring>,
    pub arcana: i32,
    pub hand: Vec<Card>,
    pub deck: Vec<Card>,
    pub draw_timer: f32,
    /// Seconds until another card can be discarded.
    pub discard_wait: f32,
    /// Number of waves picked for this stage (one per tier).
    pub wave_count: usize,
    /// Every spawner row of the picked waves, in order, tagged with its wave.
    rows: Vec<(usize, Row)>,
    pub next_row: usize,
    /// Seconds until the next row is called.
    pub call_next: f32,
    active: Vec<ActiveRow>,
    /// The game is frozen until the player starts the first wave.
    pub started: bool,
    pub total_enemies: usize,
    pub spawned: usize,
    /// How many monsters came from each checkpoint (the boxes on the map
    /// after the stage point at the busiest ones).
    pub spawned_at: [usize; MAX_SPAWNS],
    /// The boss of this stage, until it walks in.
    pub boss_waiting: Option<EnemyKind>,
    pub mods: Mods,
    /// Split Core: the next hero costs nothing.
    pub hero_free: bool,
    second_life: bool,
    pub kills: usize,
    /// Crystals the Pirates made this stage, paid when it is cleared.
    pub plunder: i32,
    pub arcana_spent: i32,
    pub grid: Grid,
    pub obstacles: Vec<Obstacle>,
    /// One path field per unit (units never move).
    flows: Vec<(u32, Vec<f32>)>,
    pub outcome: Option<Outcome>,
    rng: Rng,
    next_id: u32,
    pub time: f32,
}

impl Battle {
    /// A battle on the original map.
    #[cfg(test)]
    pub fn new(deck: &[Card], plan: &StagePlan, mods: &Mods, seed: u64) -> Self {
        Self::on(crate::stages::first(), deck, plan, mods, seed)
    }

    pub fn on(map: &'static StageMap, deck: &[Card], plan: &StagePlan, mods: &Mods, seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let mut deck: Vec<Card> = deck.to_vec();
        for c in deck.iter_mut() {
            if c.kind == CardKind::Thunder {
                c.charges = mods.thunder_charges;
            }
            // Artifacts work on the cards of this stage only, so the hand
            // shows the numbers a hero will really have.
            if c.kind.is_hero() {
                c.dmg_bonus += mods.hero_dmg;
                c.hp_bonus += mods.hero_hp;
                c.range_bonus += mods.hero_range;
                c.haste = mods.hero_delay;
            }
        }
        rng.shuffle(&mut deck[..]);
        let hand = opening_hand(&mut deck);
        let mut rings: Vec<Ring> = map.wells.iter().map(|&pos| Ring { pos, arcana: mods.ring_arcana }).collect();
        rings[0].arcana += mods.summoner_ring_bonus;
        let rows = plan.rows.clone();
        let total_enemies = rows.iter().map(|(_, r)| r.count as usize).sum::<usize>() + plan.boss.is_some() as usize;
        let obstacles = map.obstacles.clone();
        let grid = map.grid();
        let mut b = Battle {
            map,
            units: Vec::new(),
            enemies: Vec::new(),
            projectiles: Vec::new(),
            effects: Vec::new(),
            alchemy: Alchemy::default(),
            rings,
            arcana: mods.start_arcana,
            hand,
            deck,
            draw_timer: mods.draw_every,
            discard_wait: 0.0,
            wave_count: plan.wave_count,
            rows,
            next_row: 0,
            call_next: 0.0,
            active: Vec::new(),
            started: false,
            total_enemies,
            spawned: 0,
            spawned_at: [0; MAX_SPAWNS],
            boss_waiting: plan.boss,
            hero_free: mods.first_hero_free,
            second_life: mods.second_life,
            mods: mods.clone(),
            kills: 0,
            plunder: 0,
            arcana_spent: 0,
            grid,
            obstacles,
            flows: Vec::new(),
            outcome: None,
            rng,
            next_id: 1,
            time: 0.0,
        };
        let pos = b.rings[0].pos;
        b.add_unit(UnitKind::Summoner, pos, mods.summoner, Some(0));
        // The Summoner starts with a full cooldown; summoned heroes start at 0.
        b.units[0].cooldown = mods.summoner.delay;
        b.units[0].hp *= mods.summoner_start;
        b
    }

    fn new_id(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id
    }

    fn add_unit(&mut self, kind: UnitKind, pos: Vec2, s: HeroStats, ring: Option<usize>) {
        let id = self.new_id();
        let work = match kind {
            UnitKind::Hero(CardKind::Cleric) => s.delay,
            _ => 5.0,
        };
        self.units.push(Unit {
            id,
            kind,
            pos,
            hp: s.hp,
            max_hp: s.hp,
            dmg: s.dmg,
            delay: s.delay,
            range: s.range,
            regen: s.regen,
            hit_frame: s.hit_frame,
            cooldown: 0.0,
            anim: None,
            hit_done: false,
            target: None,
            ring,
            work_timer: work,
            since_collect: None,
            regen_timer: 1.0,
            curse_stacks: 0,
            flash: 0.0,
            facing: vec2(0.0, 1.0),
            buffs: Vec::new(),
            card: None,
            level: 0,
            crit_x: HUNTER_CRIT.1,
            stun_s: BARBARIAN_STUN.2,
            spread: if kind == UnitKind::Hero(CardKind::Jester) { JESTER_SPREAD } else { 0.0 },
            second_shot: None,
            guard: 0.0,
            life: f32::INFINITY,
            owner: 0,
            ally_timer: 0.0,
        });
        let field = self.grid.flow_field(pos);
        self.flows.push((id, field));
    }

    pub fn add_ally(&mut self, kind: AllyKind, pos: Vec2, hp: f32, life: f32, owner: u32) {
        let s = HeroStats { hp, dmg: 0.0, delay: 1.0, range: 0.0, regen: 0.0, hit_frame: 0.0 };
        self.add_unit(UnitKind::Ally(kind), pos, s, None);
        if let Some(u) = self.units.last_mut() {
            u.life = life;
            u.owner = owner;
        }
    }

    pub fn summoner(&self) -> Option<&Unit> {
        self.units.iter().find(|u| u.is_summoner())
    }

    pub fn waves_total(&self) -> usize {
        self.wave_count
    }

    /// Which wave the last called row belongs to (1-based, 0 before the start).
    pub fn current_wave(&self) -> usize {
        if self.next_row == 0 { 0 } else { self.rows[self.next_row - 1].0 + 1 }
    }

    pub fn rows_left(&self) -> usize {
        self.rows.len() - self.next_row
    }

    pub fn ring_arcana_left(&self) -> i32 {
        self.rings.iter().map(|r| r.arcana).sum()
    }

    pub fn ring_occupied(&self, i: usize) -> bool {
        let p = self.rings[i].pos;
        self.units.iter().any(|u| u.ring == Some(i) || (!u.is_ally() && persp_gap(u.pos, p) < MIN_UNIT_GAP))
    }

    pub fn fx(&mut self, kind: EffectKind, pos: Vec2, dur: f32) {
        self.effects.push(Effect { kind, pos, t: 0.0, dur });
    }

    /// The "next wave" button: the game runs from here, and row 1 starts at once.
    pub fn start(&mut self) {
        if !self.started {
            self.started = true;
            play(Sfx::WaveStart);
            self.call_next = 0.0;
        }
    }

    // ---------------------------------------------------------------- cards

    /// Where a hero card would land, or why it can't.
    pub fn hero_spot(&self, card: &Card, pos: Vec2) -> Result<Vec2, &'static str> {
        if card.kind == CardKind::Cleric {
            for (i, r) in self.rings.iter().enumerate() {
                let d = pos - r.pos;
                if d.x.abs() <= RING_HALF.x && d.y.abs() <= RING_HALF.y {
                    if self.ring_occupied(i) {
                        return Err("That well is taken");
                    }
                    return Ok(r.pos);
                }
            }
            return Err("A Cleric must stand on an empty Arcana well");
        }
        if pos.y >= FIELD_H || pos.y < 0.0 || pos.x < 0.0 || pos.x >= FIELD_W {
            return Err("Place heroes on the field");
        }
        if self.obstacles.iter().any(|o| o.contains(pos)) {
            return Err("Can't place there");
        }
        if self.units.iter().any(|u| !u.is_ally() && persp_gap(u.pos, pos) < MIN_UNIT_GAP) {
            return Err("Too close to another unit");
        }
        Ok(pos)
    }

    /// The unit a weapon spell would hit (any unit, the Summoner too).
    pub fn spell_target(&self, pos: Vec2) -> Option<usize> {
        let mut best = None;
        let mut bd = 26.0;
        for (i, u) in self.units.iter().enumerate().filter(|(_, u)| !u.is_ally()) {
            let d = u.pos.distance(pos);
            if d < bd {
                bd = d;
                best = Some(i);
            }
        }
        best
    }

    /// The heroes in the field an evolution card fits.
    pub fn evolvable(&self, card: CardKind) -> impl Iterator<Item = usize> + '_ {
        let base = UnitKind::Hero(card.base_form());
        self.units.iter().enumerate().filter(move |(_, u)| card.is_evolution() && u.kind == base).map(|(i, _)| i)
    }

    /// The one an evolution card would change at `pos`.
    pub fn evolve_target(&self, card: CardKind, pos: Vec2) -> Option<usize> {
        self.evolvable(card)
            .map(|i| (i, self.units[i].pos.distance(pos)))
            .filter(|(_, d)| *d < 26.0)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }

    /// The monster Thunder would strike: one under the cursor, above y 500.
    pub fn thunder_target(&self, pos: Vec2) -> Option<usize> {
        if pos.y > SPELL_LIMIT_Y {
            return None;
        }
        let mut best = None;
        let mut bd = f32::MAX;
        for (i, e) in self.enemies.iter().enumerate() {
            let d = e.pos.distance(pos);
            if d <= e.radius() + 10.0 && d < bd {
                bd = d;
                best = Some(i);
            }
        }
        best
    }

    /// What a card costs right now (Split Core makes the first hero free).
    pub fn cost_of(&self, card: &Card) -> i32 {
        if self.hero_free && card.kind.is_hero() { 0 } else { card.cost() }
    }

    pub fn can_afford(&self, card: &Card) -> bool {
        // Thunder is free but still needs at least 1 Arcana to pick.
        self.arcana >= self.cost_of(card).max(if card.kind.is_hero() { 0 } else { 1 })
    }

    pub fn play_card(&mut self, idx: usize, pos: Vec2) -> Result<(), String> {
        if idx >= self.hand.len() || self.outcome.is_some() {
            return Err("No card".into());
        }
        let card = self.hand[idx].clone();
        let cost = self.cost_of(&card);
        if !self.can_afford(&card) {
            return Err("Not enough Arcana".into());
        }
        match card.kind {
            k if k.is_hero() => {
                let spot = self.hero_spot(&card, pos).map_err(|e| e.to_string())?;
                let ring = if k == CardKind::Cleric {
                    self.rings.iter().position(|r| r.pos == spot)
                } else {
                    None
                };
                self.add_unit(UnitKind::Hero(k), spot, card.hero_stats(), ring);
                if let Some(u) = self.units.last_mut() {
                    u.card = Some(card.clone());
                }
                self.hero_free = false;
                self.fx(EffectKind::Summon, spot, 0.5);
                play_at(Sfx::HeroPlaced, spot);
                self.hand.remove(idx);
            }
            k if k.is_evolution() => {
                let Some(ui) = self.evolve_target(k, pos) else {
                    let base = k.base_form();
                    return Err(if self.evolvable(k).next().is_some() {
                        format!("Play it on {} {}", if matches!(base, CardKind::Archer | CardKind::Alchemist) { "an" } else { "a" }, base.name())
                    } else {
                        format!("No {} in the field. The card stays in your hand.", base.name())
                    });
                };
                self.units[ui].evolve(k);
                let p = self.units[ui].pos;
                self.fx(EffectKind::Summon, p, 0.5);
                self.fx(EffectKind::Buff(k), p, 0.7);
                play_at(Sfx::Evolve, p);
                self.fx(EffectKind::Text(k.name().into()), p + vec2(0.0, -24.0), 1.2);
                self.hand.remove(idx);
            }
            CardKind::Thunder => {
                let Some(ti) = self.thunder_target(pos) else {
                    return Err(if pos.y > SPELL_LIMIT_Y {
                        "Cast Thunder higher on the field".into()
                    } else {
                        "Cast Thunder on a monster".into()
                    });
                };
                // 5 magic damage to every monster within 100 px of the one
                // clicked, and one extra 5 to the clicked monster.
                let center = self.enemies[ti].pos;
                for e in self.enemies.iter_mut() {
                    if e.pos.distance(center) <= 100.0 {
                        hit_enemy(e, 5.0);
                    }
                }
                hit_enemy(&mut self.enemies[ti], 5.0);
                self.fx(EffectKind::Thunder, center, 0.45);
                play_at(Sfx::Thunder, center);
                let c = &mut self.hand[idx];
                c.charges = c.charges.saturating_sub(1);
                if c.charges == 0 {
                    self.hand.remove(idx);
                }
            }
            k => {
                let Some(ui) = self.spell_target(pos) else {
                    return Err("Cast it on one of your units".into());
                };
                let u = &mut self.units[ui];
                match k {
                    // +50, then the event also calls Cure(100): up to 150 in all.
                    CardKind::Cure => {
                        u.hp = (u.hp + 50.0).min(u.max_hp);
                        u.hp = (u.hp + 100.0).min(u.max_hp);
                    }
                    // Max HP +100 and regen +1/s; current HP stays as it is.
                    CardKind::Endurance => {
                        u.max_hp += 100.0;
                        u.regen += 1.0;
                    }
                    CardKind::Curse => {
                        u.dmg -= 1.0;
                        u.curse_stacks += 1;
                    }
                    CardKind::EagleEyes => {
                        u.range += 30.0;
                    }
                    _ => {}
                }
                u.buffs.push(k);
                let p = u.pos;
                play_at(Sfx::Spell, p);
                self.fx(if k == CardKind::Cure { EffectKind::Heal } else { EffectKind::Buff(k) }, p, 0.7);
                self.hand.remove(idx);
            }
        }
        if card.kind.is_spell() {
            self.mix_spell(card.kind);
        }
        self.arcana -= cost;
        self.arcana_spent += cost;
        Ok(())
    }

    pub fn can_discard(&self) -> bool {
        self.outcome.is_none() && self.discard_wait <= 0.0 && !self.deck.is_empty()
    }

    /// REMAKE CHANGE 15: the card goes under the deck and the top card takes
    /// its place in the hand. The 10 s draw goes on as usual.
    pub fn discard(&mut self, idx: usize) -> bool {
        if idx >= self.hand.len() || !self.can_discard() {
            return false;
        }
        // Draw first, so the same card can't come straight back. The deck is
        // drawn from the end, so its bottom is the start.
        let Some(new) = self.deck.pop() else { return false };
        let old = std::mem::replace(&mut self.hand[idx], new);
        self.discard_wait = DISCARD_WAIT;
        play(Sfx::CardDiscard);
        self.throw_card(&old);
        self.deck.insert(0, old);
        true
    }

    /// The hero under `pos` (not the Summoner).
    pub fn hero_at(&self, pos: Vec2) -> Option<usize> {
        self.units
            .iter()
            .enumerate()
            .filter(|(_, u)| !u.is_summoner() && !u.is_ally() && u.pos.distance(pos) <= u.radius() + 6.0)
            .min_by(|a, b| a.1.pos.distance(pos).total_cmp(&b.1.pos.distance(pos)))
            .map(|(i, _)| i)
    }

    /// The unit under `pos`, the Summoner too (it can also be upgraded).
    pub fn unit_at(&self, pos: Vec2) -> Option<usize> {
        self.hero_at(pos).or_else(|| {
            self.units.iter().position(|u| u.is_summoner() && u.pos.distance(pos) <= u.radius() + 6.0)
        })
    }

    pub fn can_upgrade(&self, unit_idx: usize) -> bool {
        self.outcome.is_none()
            && self.units.get(unit_idx).and_then(|u| u.upgrade_price()).is_some_and(|p| self.arcana >= p)
    }

    /// REMAKE CHANGE 13: pay Arcana to raise a unit one level, for this battle.
    pub fn upgrade(&mut self, unit_idx: usize) -> bool {
        if !self.can_upgrade(unit_idx) {
            return false;
        }
        let u = &mut self.units[unit_idx];
        let price = u.upgrade_price().unwrap_or(0);
        u.level_up();
        let (pos, level) = (u.pos, u.level);
        self.arcana -= price;
        self.arcana_spent += price;
        self.fx(EffectKind::Heal, pos, 0.7);
        play_at(Sfx::LevelUp, pos);
        self.fx(EffectKind::Text(format!("Level {level}")), pos + vec2(0.0, -24.0), 1.0);
        true
    }

    /// Sacrifice a hero (not the Summoner) for +50 Arcana.
    pub fn sacrifice(&mut self, unit_idx: usize) {
        if unit_idx >= self.units.len() || self.units[unit_idx].is_summoner() || self.units[unit_idx].is_ally() {
            return;
        }
        let u = self.units.remove(unit_idx);
        self.flows.retain(|(id, _)| *id != u.id);
        let pay = self.mods.sacrifice;
        self.arcana += pay;
        self.fx(EffectKind::Sacrifice, u.pos, 0.7);
        play_at(Sfx::HeroLost, u.pos);
        self.fx(EffectKind::Text(format!("+{pay}")), u.pos, 1.0);
    }

    // --------------------------------------------------------------- update

    pub fn update(&mut self, dt: f32) {
        if self.outcome.is_some() || !self.started {
            self.tick_effects(dt);
            return;
        }
        self.time += dt;
        self.discard_wait = (self.discard_wait - dt).max(0.0);

        // Draw a card every 10 s. With a full hand the timer waits at 0.
        if self.draw_timer > 0.0 {
            self.draw_timer -= dt;
        }
        if self.draw_timer <= 0.0 && self.hand.len() < HAND_MAX && !self.deck.is_empty() {
            if let Some(c) = self.deck.pop() {
                self.hand.push(c);
                play(Sfx::CardDraw);
            }
            self.draw_timer = self.mods.draw_every;
        }

        self.update_spawners(dt);
        self.update_units(dt);
        self.update_enemies(dt);
        self.boss_skills(dt);
        self.update_projectiles(dt);
        self.update_alchemy(dt);
        self.cleanup();
        self.tick_effects(dt);

        if self.outcome.is_none()
            && self.next_row >= self.rows.len()
            && self.active.is_empty()
            && self.boss_waiting.is_none()
            && self.enemies.is_empty()
        {
            self.outcome = Some(Outcome::Won);
            play(Sfx::StageClear);
        }
    }

    /// Rows run one after another: a row is called when CallNext reaches 0,
    /// then CallNext restarts at that row's gap. Called rows spawn on their own
    /// timers, so long rows overlap the next one.
    fn update_spawners(&mut self, dt: f32) {
        self.call_next -= dt;
        if self.call_next <= 0.0 && self.next_row < self.rows.len() {
            let (wave, r) = self.rows[self.next_row];
            if self.next_row > 0 && self.rows[self.next_row - 1].0 != wave {
                play(Sfx::WaveStart);
            }
            self.next_row += 1;
            self.active.push(ActiveRow { monster: r.monster, left: r.count, interval: r.interval, cd: r.delay });
            self.call_next = r.call_next;
        }
        let mut spawns = Vec::new();
        for a in self.active.iter_mut() {
            a.cd -= dt;
            if a.cd <= 0.0 && a.left > 0 {
                spawns.push(a.monster);
                a.left -= 1;
                a.cd = a.interval;
            }
        }
        self.active.retain(|a| a.left > 0);
        for kind in spawns {
            self.spawn(kind);
        }
        // The boss walks in once the last group of the last wave is out.
        if self.next_row >= self.rows.len() && self.active.is_empty() {
            if let Some(boss) = self.boss_waiting.take() {
                let pos = self.spawn(boss);
                let at = vec2(pos.x.clamp(120.0, FIELD_W - 120.0), pos.y.clamp(70.0, FIELD_H - 60.0));
                self.fx(EffectKind::Text(format!("The {} is here", boss.name())), at, 3.0);
                play_at(Sfx::BossArrives, at);
            }
        }
    }

    /// Brings in one monster at a random checkpoint.
    fn spawn(&mut self, kind: EnemyKind) -> Vec2 {
        let points = &self.map.spawns;
        let at = self.rng.below(points.len());
        let pos = points[at];
        let id = self.new_id();
        let phase = self.rng.range(0.0, 6.28);
        self.enemies.push(Enemy::new(id, kind, pos, phase));
        self.spawned += 1;
        self.spawned_at[at] += 1;
        pos
    }

    fn boss_skills(&mut self, dt: f32) {
        // Slime King: 4 Babies for every quarter of its health lost.
        let mut babies: Vec<Vec2> = Vec::new();
        for e in self.enemies.iter_mut().filter(|e| e.kind == EnemyKind::SlimeKing && e.hp > 0.0) {
            let lost = ((1.0 - e.hp / e.max_hp) * 4.0).floor() as u8;
            while e.quarters < lost.min(3) {
                e.quarters += 1;
                play_at(Sfx::BossSkill, e.pos);
                for i in 0..SLIME_KING_BABIES {
                    let a = i as f32 / SLIME_KING_BABIES as f32 * std::f32::consts::TAU + 0.6;
                    let p = e.pos + vec2(a.cos() * 30.0, a.sin() * 22.0);
                    babies.push(if self.grid.blocked_at(p) { e.pos } else { p });
                }
            }
        }
        for p in babies {
            let id = self.new_id();
            let phase = self.rng.range(0.0, 6.28);
            self.enemies.push(Enemy::new(id, EnemyKind::Baby, p, phase));
        }
        // Skull Lord: heals every monster near it, itself too.
        let mut mends = Vec::new();
        for e in self.enemies.iter_mut().filter(|e| e.kind == EnemyKind::SkullLord && e.hp > 0.0) {
            e.skill_cd -= dt;
            if e.skill_cd <= 0.0 {
                e.skill_cd += SKULL_HEAL.2;
                mends.push(e.pos);
            }
        }
        for c in mends {
            for e in self.enemies.iter_mut() {
                if e.hp > 0.0 && in_range(c, e.pos, SKULL_HEAL.1) {
                    e.hp = (e.hp + SKULL_HEAL.0).min(e.max_hp);
                }
            }
            self.fx(EffectKind::Mend, c, 0.6);
            play_at(Sfx::BossSkill, c);
        }
        // Elder Beholder: monsters near it take less damage (not itself).
        let eyes: Vec<Vec2> =
            self.enemies.iter().filter(|e| e.kind == EnemyKind::ElderBeholder && e.hp > 0.0).map(|e| e.pos).collect();
        for e in self.enemies.iter_mut() {
            let near = e.kind != EnemyKind::ElderBeholder && eyes.iter().any(|c| in_range(*c, e.pos, BEHOLDER_SHIELD.1));
            e.shield = if near { BEHOLDER_SHIELD.0 } else { 0.0 };
        }
    }

    fn tick_effects(&mut self, dt: f32) {
        for e in self.effects.iter_mut() {
            e.t += dt;
        }
        self.effects.retain(|e| e.t < e.dur);
    }

    fn update_units(&mut self, dt: f32) {
        let Battle { units, enemies, projectiles, effects, rings, arcana, rng, mods, alchemy, plunder, .. } = self;
        for u in units.iter_mut() {
            u.flash = (u.flash - dt).max(0.0);

            // Regen ticks once a second.
            if u.regen > 0.0 {
                u.regen_timer -= dt;
                if u.regen_timer <= 0.0 {
                    u.regen_timer += 1.0;
                    u.hp = (u.hp + u.regen).min(u.max_hp);
                }
            }

            // Ring draws: Summoner 5 every 5 s, Cleric CLERIC_DRAW every 5 s.
            let draws = match u.kind {
                UnitKind::Summoner => mods.summoner_draw,
                UnitKind::Hero(CardKind::Cleric) => CLERIC_DRAW,
                _ => 0,
            };
            if draws > 0 {
                if let Some(r) = u.ring {
                    u.work_timer -= dt;
                    u.since_collect = u.since_collect.map(|t| t + dt);
                    if u.work_timer <= 0.0 {
                        let late = -u.work_timer;
                        u.work_timer += 5.0;
                        let take = draws.min(rings[r].arcana);
                        if take > 0 {
                            rings[r].arcana -= take;
                            *arcana += take;
                            play_at(Sfx::Arcana, u.pos);
                            // The moment of collection: the Cleric is at the top of its jump.
                            u.since_collect = Some(late);
                            effects.push(Effect {
                                kind: EffectKind::Text(format!("+{take}")),
                                pos: u.pos + vec2(0.0, -22.0),
                                t: 0.0,
                                dur: 1.0,
                            });
                        }
                    }
                }
            }

            if u.is_worker() || u.range <= 0.0 {
                continue;
            }

            // An Outlaw's second shot flies at the monster the first one was
            // for, and is lost if that one has died.
            if let Some(s) = u.second_shot.as_mut() {
                s.wait -= dt;
                if s.wait <= 0.0 {
                    let s = *s;
                    u.second_shot = None;
                    if let Some(e) = enemies.iter().find(|e| e.id == s.target && e.hp > 0.0) {
                        projectiles.push(pistol_shot(u.pos + vec2(0.0, -6.0), e, s.dmg, 0));
                    }
                }
            }

            // Attack animation: the hit lands at the unit's hit frame, and the
            // cooldown restarts at frame 29.
            if let Some(t) = u.anim.as_mut() {
                *t += dt;
                let frame = *t * 60.0;
                if !u.hit_done && frame >= u.hit_frame {
                    u.hit_done = true;
                    let mut curse_at: Option<Vec2> = None;
                    let mut stomp = false;
                    let mut shot_at: Option<Vec2> = None;
                    if let Some(e) = u.target.and_then(|id| enemies.iter_mut().find(|e| e.id == id && e.hp > 0.0)) {
                        let dmg = u.dmg.max(0.0);
                        match u.kind {
                            UnitKind::Hero(CardKind::Archer) => {
                                play_at(Sfx::BowShot, u.pos);
                                let from = u.pos + vec2(0.0, -10.0);
                                projectiles.push(Projectile {
                                    kind: ProjKind::Arrow,
                                    pos: from,
                                    dir: (e.pos - from).normalize_or_zero(),
                                    speed: 600.0,
                                    dmg,
                                    target: e.id,
                                    curse: u.curse_stacks,
                                    done: false,
                                });
                            }
                            // Two arrows, each with its own chance of a critical hit.
                            UnitKind::Hero(CardKind::Hunter) => {
                                play_at(Sfx::BowShot, u.pos);
                                let from = u.pos + vec2(0.0, -10.0);
                                let dir = (e.pos - from).normalize_or_zero();
                                for i in 0..2 {
                                    let crit = if rng.chance(HUNTER_CRIT.0) { u.crit_x } else { 1.0 };
                                    projectiles.push(Projectile {
                                        kind: ProjKind::Arrow,
                                        pos: from - dir * (i as f32 * 30.0),
                                        dir,
                                        speed: 600.0,
                                        dmg: dmg * crit,
                                        target: e.id,
                                        curse: u.curse_stacks,
                                        done: false,
                                    });
                                }
                            }
                            UnitKind::Hero(CardKind::FireMage) => {
                                play_at(Sfx::FireCast, u.pos);
                                let from = u.pos + vec2(0.0, -14.0);
                                projectiles.push(Projectile {
                                    kind: ProjKind::Fire,
                                    pos: from,
                                    dir: (e.pos - from).normalize_or_zero(),
                                    speed: 600.0,
                                    dmg,
                                    target: e.id,
                                    curse: u.curse_stacks,
                                    done: false,
                                });
                            }
                            UnitKind::Hero(CardKind::Barbarian) => {
                                hit_enemy(e, dmg);
                                play_at(Sfx::HeavyHit, e.pos);
                                curse_at = Some(e.pos);
                                stomp = rng.chance(BARBARIAN_STUN.0);
                                effects.push(Effect { kind: EffectKind::Puff(16.0), pos: e.pos, t: 0.0, dur: 0.3 });
                            }
                            UnitKind::Hero(CardKind::Alchemist) => {
                                play_at(Sfx::FlaskThrow, u.pos);
                                alchemy.throw(u, e);
                            }
                            UnitKind::Hero(CardKind::Druid) => {
                                hit_enemy(e, dmg);
                                e.root = e.root.max(crate::alchemy::ROOT * if e.kind.is_boss() { BOSS_STUN } else { 1.0 });
                                curse_at = Some(e.pos);
                                play_at(Sfx::Roots, e.pos);
                            }
                            UnitKind::Hero(CardKind::Jester) => {
                                hit_enemy(e, crate::jester::roll(dmg, u.spread, rng));
                                play_at(Sfx::MalletHit, e.pos);
                                curse_at = Some(e.pos);
                                effects.push(Effect { kind: EffectKind::Puff(9.0), pos: e.pos, t: 0.0, dur: 0.25 });
                            }
                            UnitKind::Hero(CardKind::Pirate) => {
                                shot_at = Some(e.pos);
                                curse_at = Some(e.pos);
                            }
                            UnitKind::Hero(CardKind::Outlaw) => {
                                // The right pistol now, the left one a moment later.
                                let dmg = dmg / OUTLAW_SHOTS.0;
                                projectiles.push(pistol_shot(u.pos + vec2(0.0, -12.0), e, dmg, u.curse_stacks));
                                u.second_shot = Some(SecondShot { wait: shot_gap(u.delay, u.hit_frame), target: e.id, dmg });
                            }
                            UnitKind::Hero(CardKind::Mage) => {
                                hit_enemy(e, dmg);
                                play_at(Sfx::MageCast, e.pos);
                                curse_at = Some(e.pos);
                                effects.push(Effect { kind: EffectKind::Pentagram, pos: e.pos, t: 0.0, dur: 0.35 });
                            }
                            _ => {
                                hit_enemy(e, dmg);
                                play_at(if u.is_summoner() { Sfx::SummonerCast } else { Sfx::SwordHit }, e.pos);
                                curse_at = Some(e.pos);
                                effects.push(Effect { kind: EffectKind::Slash, pos: e.pos, t: 0.0, dur: 0.2 });
                            }
                        }
                    }
                    if let Some(aim) = shot_at {
                        crate::jester::blast(u, aim, enemies, effects, plunder);
                    }
                    if let Some(c) = curse_at {
                        curse_area(enemies, effects, c, u.curse_stacks);
                    }
                    if stomp {
                        for e in enemies.iter_mut().filter(|e| in_range(u.pos, e.pos, BARBARIAN_STUN.1)) {
                            let t = u.stun_s * if e.kind.is_boss() { BOSS_STUN } else { 1.0 };
                            e.stun = e.stun.max(t);
                        }
                        play_at(Sfx::Stomp, u.pos);
                        effects.push(Effect { kind: EffectKind::Stomp, pos: u.pos, t: 0.0, dur: 0.5 });
                    }
                }
                if frame >= ATTACK_END_FRAME {
                    u.anim = None;
                    u.cooldown = u.delay;
                }
                continue;
            }

            if u.cooldown > 0.0 {
                u.cooldown -= dt;
            }
            if u.cooldown > 0.0 {
                continue;
            }
            // Keep the current target while it stays in range, else retarget:
            // first monsters attacking this unit, then any in range; among
            // those, the one that has walked the farthest.
            let keep = u
                .target
                .and_then(|id| enemies.iter().find(|e| e.id == id && e.hp > 0.0))
                .map(|e| in_range(u.pos, e.pos, u.range))
                .unwrap_or(false);
            if !keep {
                let pick = |mine: bool| {
                    enemies
                        .iter()
                        .filter(|e| e.hp > 0.0 && in_range(u.pos, e.pos, u.range))
                        .filter(|e| !mine || e.target == Some(u.id))
                        .max_by(|a, b| a.travelled.total_cmp(&b.travelled))
                        .map(|e| e.id)
                };
                u.target = pick(true).or_else(|| pick(false));
            }
            let Some(tid) = u.target else { continue };
            if let Some(e) = enemies.iter().find(|e| e.id == tid) {
                let dir = (e.pos - u.pos).normalize_or_zero();
                if dir != Vec2::ZERO {
                    u.facing = dir;
                }
            }
            u.anim = Some(0.0);
            u.hit_done = false;
        }
    }

    fn update_enemies(&mut self, dt: f32) {
        let Battle { units, enemies, grid, flows, effects, mods, .. } = self;
        let summoner = units.iter().find(|u| u.is_summoner()).map(|u| u.id);
        let field = |id: u32| flows.iter().find(|(i, _)| *i == id).map(|(_, f)| f);
        for e in enemies.iter_mut() {
            let s = e.kind.stats();
            if e.cooldown > 0.0 {
                e.cooldown -= dt;
            }
            e.flash = (e.flash - dt).max(0.0);
            e.root = (e.root - dt).max(0.0);
            if e.stun > 0.0 {
                e.stun -= dt;
                continue;
            }
            e.phase += dt * 6.0;

            // Target: the nearest unit, re-checked every tick. If there's no
            // path to it, walk to the Summoner instead.
            let Some(nearest) = units
                .iter()
                .min_by(|a, b| a.pos.distance(e.pos).total_cmp(&b.pos.distance(e.pos)))
                .map(|u| u.id)
            else {
                continue;
            };
            let (cx, cy) = Grid::cell_of(e.pos);
            let reachable = |id: u32| field(id).map(|f| f[Grid::idx(cx, cy)] < INF).unwrap_or(false);
            let tid = if reachable(nearest) { nearest } else { summoner.unwrap_or(nearest) };
            e.target = Some(tid);
            let Some(t) = units.iter_mut().find(|u| u.id == tid) else { continue };

            // Bosses use the heroes' ellipse, so whoever they can hit in a
            // straight line up or down can also hit back.
            let close = if e.kind.is_boss() {
                in_range(e.pos, t.pos, e.kind.reach())
            } else {
                persp_dist(e.pos, t.pos) <= e.kind.reach()
            };
            if close {
                e.attacking = true;
                if e.cooldown <= 0.0 {
                    e.cooldown = ENEMY_ATTACK_DELAY;
                    let kept = t.guard.min(s.dmg);
                    t.guard -= kept;
                    t.hp -= s.dmg - kept;
                    t.flash = 0.15;
                    play_at(if e.kind.is_boss() { Sfx::BossAttack } else { Sfx::SlimeHit }, t.pos);
                    if e.kind == EnemyKind::ElderBeholder {
                        effects.push(Effect { kind: EffectKind::Gaze(t.pos), pos: e.pos, t: 0.0, dur: 0.35 });
                    }
                    if t.is_summoner() && mods.thorns > 0.0 {
                        hit_enemy(e, mods.thorns);
                    }
                }
                continue;
            }
            e.attacking = false;
            if e.root > 0.0 {
                continue;
            }

            // Walk down the target's path field; go straight once close.
            let tpos = t.pos;
            let goal = match field(tid) {
                Some(f) => {
                    let here = f[Grid::idx(cx, cy)];
                    if here <= 1.5 {
                        tpos
                    } else {
                        let mut best = here;
                        let mut goal = tpos;
                        for (dx, dy) in NEIGHBOURS {
                            if !grid.can_step(cx, cy, dx, dy) {
                                continue;
                            }
                            let d = f[Grid::idx(cx + dx, cy + dy)];
                            if d < best {
                                best = d;
                                goal = Grid::center(cx + dx, cy + dy);
                            }
                        }
                        goal
                    }
                }
                None => tpos,
            };
            let dir = (goal - e.pos).normalize_or_zero();
            let step = dir * s.speed * mods.monster_speed * dt;
            let next = e.pos + step;
            let before = e.pos;
            if !grid.blocked_at(next) || grid.blocked_at(e.pos) {
                e.pos = next;
            } else if !grid.blocked_at(e.pos + vec2(step.x, 0.0)) {
                e.pos.x += step.x;
            } else if !grid.blocked_at(e.pos + vec2(0.0, step.y)) {
                e.pos.y += step.y;
            }
            e.travelled += e.pos.distance(before);
        }

        // Light spacing so slimes don't sit exactly on top of each other.
        let n = enemies.len();
        for i in 0..n {
            for j in (i + 1)..n {
                let (a, b) = (enemies[i].pos, enemies[j].pos);
                let min = (enemies[i].radius() + enemies[j].radius()) * 0.5;
                let d = a.distance(b);
                if d < min && d > 0.001 {
                    let push = (a - b) / d * (min - d) * 0.25;
                    let pi = enemies[i].pos + push;
                    let pj = enemies[j].pos - push;
                    // Small ones make way for a boss, not the other way round.
                    if !grid.blocked_at(pi) && !enemies[i].kind.is_boss() {
                        enemies[i].pos = pi;
                    }
                    if !grid.blocked_at(pj) && !enemies[j].kind.is_boss() {
                        enemies[j].pos = pj;
                    }
                }
            }
        }
    }

    fn update_projectiles(&mut self, dt: f32) {
        let Battle { projectiles, enemies, effects, arcana, .. } = self;
        for p in projectiles.iter_mut() {
            // Homing arrow at 600 px/s; it vanishes if its target dies.
            let Some(e) = enemies.iter_mut().find(|e| e.id == p.target && e.hp > 0.0) else {
                p.done = true;
                continue;
            };
            let to = e.pos - p.pos;
            let step = p.speed * dt;
            if persp_dist(p.pos, e.pos) <= step.max(6.0) {
                hit_enemy(e, p.dmg);
                let c = e.pos;
                play_at(if p.kind == ProjKind::Fire { Sfx::FireHit } else { Sfx::ArrowHit }, c);
                if p.kind == ProjKind::Bullet && !e.robbed {
                    e.robbed = true;
                    *arcana += OUTLAW_STEAL;
                    effects.push(Effect { kind: EffectKind::Text(format!("+{OUTLAW_STEAL}")), pos: c + vec2(0.0, -16.0), t: 0.0, dur: 0.8 });
                }
                let id = e.id;
                if p.kind == ProjKind::Fire {
                    for o in enemies.iter_mut() {
                        if o.id != id && o.hp > 0.0 && in_range(c, o.pos, FIRE_SPLASH.1) {
                            hit_enemy(o, p.dmg * FIRE_SPLASH.0);
                        }
                    }
                    effects.push(Effect { kind: EffectKind::Burst, pos: c, t: 0.0, dur: 0.3 });
                }
                curse_area(enemies, effects, c, p.curse);
                p.done = true;
                continue;
            }
            p.dir = to.normalize_or_zero();
            p.pos += p.dir * step;
        }
        projectiles.retain(|p| !p.done);
    }

    pub(crate) fn cleanup(&mut self) {
        let mut gained = 0;
        let mut puffs = Vec::new();
        let mut bones = Vec::new();
        self.enemies.retain(|e| {
            if e.hp <= 0.0 {
                gained += e.kind.stats().reward;
                puffs.push((e.pos, e.radius()));
                play_at(if e.kind.is_boss() { Sfx::BossDeath } else { Sfx::SlimeDeath }, e.pos);
                if !e.kind.is_boss() {
                    bones.push(e.pos);
                }
                false
            } else {
                true
            }
        });
        self.kills += puffs.len();
        self.arcana += gained;
        for (p, r) in puffs {
            self.fx(EffectKind::Puff(r), p, 0.4);
        }
        for p in bones {
            self.raise_dead(p);
        }
        if self.second_life {
            if let Some(u) = self.units.iter_mut().find(|u| u.is_summoner() && u.hp <= 0.0) {
                u.hp = u.max_hp * 0.5;
                let p = u.pos;
                self.second_life = false;
                self.fx(EffectKind::Text("Phylactery".into()), p, 1.5);
                self.fx(EffectKind::Sacrifice, p, 0.9);
            }
        }
        if self.units.iter().any(|u| u.is_summoner() && u.hp <= 0.0) {
            self.outcome = Some(Outcome::Lost);
            play(Sfx::Defeat);
            return;
        }
        let mut dead = Vec::new();
        self.units.retain(|u| {
            if u.hp <= 0.0 {
                dead.push((u.id, u.pos, u.is_ally()));
                false
            } else {
                true
            }
        });
        for (id, p, ally) in dead {
            self.flows.retain(|(i, _)| *i != id);
            self.fx(EffectKind::Puff(14.0), p, 0.5);
            if !ally {
                play_at(Sfx::HeroLost, p);
            }
        }
    }
}

/// REMAKE CHANGE (see CHANGES_FROM_ORIGINAL.md): the opening hand holds only
/// character cards (Archer, Warrior, Mage, Cleric), like Monster Train. It
/// takes the first hero cards of the shuffled deck, up to 5. If the deck has
/// fewer heroes, the hand is just those heroes, never topped up with spells.
/// Everything else stays in the deck, in its shuffled order.
pub fn opening_hand(deck: &mut Vec<Card>) -> Vec<Card> {
    let mut hand = Vec::new();
    // The deck is drawn from the end, so look from the end too.
    let mut i = deck.len();
    while i > 0 && hand.len() < HAND_START {
        i -= 1;
        if deck[i].kind.is_hero() {
            hand.push(deck.remove(i));
        }
    }
    hand
}

/// Damage = dmg * (1 - RES - RES_BONUS). Curse makes RES_BONUS negative.
pub fn hit_enemy(e: &mut Enemy, dmg: f32) {
    let mult = 1.0 - e.kind.stats().res - e.res_bonus;
    e.hp -= dmg * mult * (1.0 - e.shield);
    e.flash = 0.12;
}

/// Each Curse card on the attacker lowers the target's resistance by 0.5,
/// with no expiry and no cap, except on a boss (BOSS_CURSE_CAP).
pub fn curse_enemy(e: &mut Enemy, stacks: u32) {
    e.res_bonus -= 0.5 * stacks as f32;
    if e.kind.is_boss() {
        e.res_bonus = e.res_bonus.max(-BOSS_CURSE_CAP);
    }
}

/// REMAKE CHANGE 2 (see CHANGES_FROM_ORIGINAL.md): in the original, Curse only
/// marks the monster that was hit. Here every living monster within
/// CURSE_RADIUS of that monster is cursed, the hit one included.
pub fn curse_area(enemies: &mut [Enemy], effects: &mut Vec<Effect>, center: Vec2, stacks: u32) {
    if stacks == 0 {
        return;
    }
    for e in enemies.iter_mut() {
        if e.hp > 0.0 && in_range(center, e.pos, CURSE_RADIUS) {
            curse_enemy(e, stacks);
        }
    }
    play_at(Sfx::Curse, center);
    effects.push(Effect { kind: EffectKind::CurseArea, pos: center, t: 0.0, dur: 0.4 });
}
