//! Game data taken from the original Construct 3 project (HoA - 20231109.c3p).
//! Where the remake had to choose a default, the comment says "DEFAULT".

use crate::rng::Rng;
pub use crate::waves_table::{MAX_TIER, Row, TIERS};

pub const STARTING_ARCANA: i32 = 100;
pub const RING_ARCANA: i32 = 100;
pub const HAND_START: usize = 5;
pub const HAND_MAX: usize = 7;
pub const DRAW_EVERY: f32 = 10.0;
pub const SACRIFICE_ARCANA: i32 = 50;
pub const MIN_UNIT_GAP: f32 = 25.0;
pub const ENEMY_ATTACK_DELAY: f32 = 2.0;
pub const INTEREST: f32 = 0.20;
pub const REROLL_COST: i32 = 10;
/// The only "next stage" button in the original adds 3 to the challenge level.
pub const CHALLENGE_STEP: u32 = 3;
/// Attack animation: the cooldown restarts at frame 29 (60 frames per second).
pub const ATTACK_END_FRAME: f32 = 29.0;
pub const MONSTER_RANGE: f32 = 30.0;
/// REMAKE CHANGE 2: a cursed hero's hit curses every monster within this
/// radius (an ellipse, like ranges) around the monster it hits.
pub const CURSE_RADIUS: f32 = 60.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum CardKind {
    Archer,
    Warrior,
    Mage,
    Cleric,
    Thunder,
    Cure,
    Endurance,
    Curse,
    EagleEyes,
}

impl CardKind {
    pub fn name(self) -> &'static str {
        match self {
            CardKind::Archer => "Archer",
            CardKind::Warrior => "Warrior",
            CardKind::Mage => "Mage",
            CardKind::Cleric => "Cleric",
            CardKind::Thunder => "Thunder",
            CardKind::Cure => "Cure",
            CardKind::Endurance => "Endurance",
            CardKind::Curse => "Curse",
            CardKind::EagleEyes => "Eagle Eyes",
        }
    }

    pub fn base_cost(self) -> i32 {
        match self {
            CardKind::Archer | CardKind::Warrior | CardKind::Mage | CardKind::Cleric => 50,
            // Costs 1 "sphere" in the file, paid from a legacy counter, not from
            // Arcana: it's free, but you need at least 1 Arcana to pick it.
            CardKind::Thunder => 0,
            CardKind::Cure | CardKind::Endurance | CardKind::Curse => 20,
            CardKind::EagleEyes => 10,
        }
    }

    pub fn is_hero(self) -> bool {
        matches!(self, CardKind::Archer | CardKind::Warrior | CardKind::Mage | CardKind::Cleric)
    }

    pub fn blurb(self) -> &'static str {
        match self {
            CardKind::Archer => "Homing arrows",
            CardKind::Warrior => "Regenerates 1 HP/s",
            CardKind::Mage => "Magic strike",
            CardKind::Cleric => "On a golden ring: +2 Arcana / 5s",
            CardKind::Thunder => "Free. 3 charges: 5 dmg in 100",
            CardKind::Cure => "Restore up to 150 HP",
            CardKind::Endurance => "+100 max HP, +1 regen",
            CardKind::Curse => "-1 dmg, hits curse an area: +50% dmg taken",
            CardKind::EagleEyes => "+30 range",
        }
    }
}

pub fn starting_deck() -> Vec<Card> {
    use CardKind::*;
    [Archer, Warrior, Mage, Thunder, Thunder, Cleric, Cure, Endurance, Curse, EagleEyes]
        .into_iter()
        .map(Card::new)
        .collect()
}

#[derive(Clone, Copy, Debug)]
pub struct HeroStats {
    pub hp: f32,
    pub dmg: f32,
    pub delay: f32,
    pub range: f32,
    pub regen: f32,
    /// Attack animation frame (60 fps) where the hit or projectile happens.
    pub hit_frame: f32,
}

pub const SUMMONER: HeroStats = HeroStats { hp: 200.0, dmg: 5.0, delay: 0.4, range: 80.0, regen: 0.0, hit_frame: 26.0 };

pub fn base_hero(kind: CardKind) -> HeroStats {
    match kind {
        CardKind::Archer => HeroStats { hp: 70.0, dmg: 7.0, delay: 1.15, range: 140.0, regen: 0.0, hit_frame: 19.0 },
        CardKind::Warrior => HeroStats { hp: 100.0, dmg: 5.0, delay: 0.45, range: 70.0, regen: 1.0, hit_frame: 23.0 },
        CardKind::Mage => HeroStats { hp: 55.0, dmg: 14.0, delay: 1.75, range: 110.0, regen: 0.0, hit_frame: 25.0 },
        CardKind::Cleric => HeroStats { hp: 60.0, dmg: 0.0, delay: 5.0, range: 0.0, regen: 0.0, hit_frame: 0.0 },
        _ => HeroStats { hp: 0.0, dmg: 0.0, delay: 1.0, range: 0.0, regen: 0.0, hit_frame: 0.0 },
    }
}

/// One card instance in the deck. Runes upgrade a single instance.
#[derive(Clone, Debug)]
pub struct Card {
    pub kind: CardKind,
    pub dmg_bonus: f32,
    pub range_bonus: f32,
    pub hp_bonus: f32,
    /// Seconds taken off the attack cooldown (speed runes: 0.2 / 0.4).
    pub speed_bonus: f32,
    pub cost_delta: i32,
    pub runes: u8,
    /// Thunder charges left in this stage.
    pub charges: u8,
}

impl Card {
    pub fn new(kind: CardKind) -> Self {
        Card {
            kind,
            dmg_bonus: 0.0,
            range_bonus: 0.0,
            hp_bonus: 0.0,
            speed_bonus: 0.0,
            cost_delta: 0,
            runes: 0,
            charges: if kind == CardKind::Thunder { 3 } else { 0 },
        }
    }

    pub fn cost(&self) -> i32 {
        (self.kind.base_cost() + self.cost_delta).max(0)
    }

    pub fn hero_stats(&self) -> HeroStats {
        let b = base_hero(self.kind);
        HeroStats {
            hp: b.hp + self.hp_bonus,
            dmg: if b.dmg > 0.0 { b.dmg + self.dmg_bonus } else { 0.0 },
            // initializeTower: CD_Max = cd_max - bonus_speed (seconds).
            delay: (b.delay - self.speed_bonus).max(0.0),
            range: if b.range > 0.0 { b.range + self.range_bonus } else { 0.0 },
            regen: b.regen,
            hit_frame: b.hit_frame,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RuneStat {
    Damage,
    Range,
    Health,
    AttackSpeed,
    Cost,
}

impl RuneStat {
    pub const ALL: [RuneStat; 5] =
        [RuneStat::Damage, RuneStat::Range, RuneStat::Health, RuneStat::AttackSpeed, RuneStat::Cost];

    pub fn name(self) -> &'static str {
        match self {
            RuneStat::Damage => "Damage",
            RuneStat::Range => "Range",
            RuneStat::Health => "Health",
            RuneStat::AttackSpeed => "Speed",
            RuneStat::Cost => "Arcana",
        }
    }

    /// Which cards a rune can go on. Damage, range and speed need a hero that attacks.
    pub fn fits(self, kind: CardKind) -> bool {
        match self {
            RuneStat::Damage | RuneStat::Range | RuneStat::AttackSpeed => {
                matches!(kind, CardKind::Archer | CardKind::Warrior | CardKind::Mage)
            }
            RuneStat::Health | RuneStat::Cost => kind.is_hero(),
        }
    }
}

/// Rune text for the shop: what it does and which cards take it.
pub fn rune_text(tier: u8, stat: RuneStat) -> (String, String) {
    let t2 = tier == 2;
    let gain = match stat {
        RuneStat::Damage => format!("Damage +{}", if t2 { 10 } else { 5 }),
        RuneStat::Range => format!("Range +{}", if t2 { 75 } else { 50 }),
        RuneStat::Health => format!("Health +{}", if t2 { 75 } else { 50 }),
        RuneStat::AttackSpeed => format!("Cooldown -{}s", if t2 { "0.4" } else { "0.2" }),
        RuneStat::Cost => format!("Cost -{}", if t2 { 20 } else { 10 }),
    };
    let fits = match stat {
        RuneStat::Health | RuneStat::Cost => "Heroes, Cleric",
        _ => "Archer, Warrior, Mage",
    };
    (gain, fits.to_string())
}

/// Apply a rune to a card (upgrades.js). Runes have no drawbacks and stack
/// without limit on that deck card for the rest of the run.
pub fn apply_rune(card: &mut Card, tier: u8, stat: RuneStat) {
    let t2 = tier == 2;
    match stat {
        RuneStat::Damage => card.dmg_bonus += if t2 { 10.0 } else { 5.0 },
        RuneStat::Range => card.range_bonus += if t2 { 75.0 } else { 50.0 },
        RuneStat::Health => card.hp_bonus += if t2 { 75.0 } else { 50.0 },
        RuneStat::AttackSpeed => card.speed_bonus += if t2 { 0.4 } else { 0.2 },
        RuneStat::Cost => card.cost_delta -= if t2 { 20 } else { 10 },
    }
    card.runes += 1;
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EnemyKind {
    Baby,
    Fighter,
    Demon,
}

#[derive(Clone, Copy, Debug)]
pub struct EnemyStats {
    pub hp: f32,
    pub speed: f32,
    pub dmg: f32,
    pub reward: i32,
    pub radius: f32,
    /// Resistance to every damage type, as a fraction.
    pub res: f32,
}

impl EnemyKind {
    /// Values from the slime objects on the map layout (not monsters.csv).
    /// DEFAULT: the Demon's resistances are 10 in the file, which the damage
    /// formula would turn into negative damage; the remake reads them as 10%.
    pub fn stats(self) -> EnemyStats {
        match self {
            EnemyKind::Baby => EnemyStats { hp: 24.0, speed: 100.0, dmg: 2.0, reward: 1, radius: 8.0, res: 0.0 },
            EnemyKind::Fighter => EnemyStats { hp: 100.0, speed: 100.0, dmg: 4.0, reward: 3, radius: 12.0, res: 0.0 },
            EnemyKind::Demon => EnemyStats { hp: 250.0, speed: 100.0, dmg: 10.0, reward: 5, radius: 16.0, res: 0.10 },
        }
    }
}

/// Wave difficulty tiers per stage, from the project file.
/// DEFAULT: stage 8 is new for the remake (the file has 7).
pub const STAGES: [&[u32]; 8] = [
    &[3, 5, 7],
    &[5, 7, 9, 11],
    &[7, 10, 13, 16],
    &[9, 12, 15, 18],
    &[11, 15, 19, 23],
    &[15, 20, 25, 30],
    &[18, 23, 28, 33, 40],
    &[22, 28, 34, 40, 46],
];

/// Pick one random wave of each tier (tier + challenge, kept within the
/// table) and return the spawner rows in order, each tagged with its wave.
pub fn pick_waves(tiers: &[u32], challenge: u32, rng: &mut Rng) -> Vec<(usize, Row)> {
    let mut rows = Vec::new();
    for (wi, &t) in tiers.iter().enumerate() {
        let tier = (t + challenge).clamp(1, MAX_TIER) as usize;
        let list = TIERS[tier];
        let w = &list[rng.below(list.len())];
        for r in w.rows {
            rows.push((wi, *r));
        }
    }
    rows
}
