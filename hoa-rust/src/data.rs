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
/// REMAKE CHANGE 7: interest never pays more than this per stage.
pub const INTEREST_CAP: i32 = 50;
/// REMAKE CHANGE 11 (the designer's number): battle fervor. Each unspent Arcana
/// pays this many crystals. Arcana left in the wells still pays 1.
pub const BATTLE_FERVOR: f32 = 1.2;
/// REMAKE CHANGE 12 (the designer's choice): Arcana a Cleric draws from its well
/// every 5 s. The original drew 2.
pub const CLERIC_DRAW: i32 = 5;
/// REMAKE CHANGE 13: the original's mid-battle upgrades, with its numbers (its
/// button is switched off in the 2023 file). Level 1 costs this much Arcana,
/// each next level on the same hero this much more.
pub const UPGRADE_PRICE: i32 = 30;
/// Highest level. The original has no limit for the Cleric and the Summoner;
/// the remake stops everyone here (START).
pub const UPGRADE_MAX: u8 = 3;
/// Every level multiplies max health by this and heals the hero fully.
pub const UPGRADE_HP: f32 = 1.2;
/// REMAKE CHANGE 14: Arcana to play an evolution card on a hero (START).
pub const EVOLVE_ARCANA: i32 = 10;
/// REMAKE CHANGE 15: seconds between two discards (START).
pub const DISCARD_WAIT: f32 = 5.0;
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
    // Evolutions (REMAKE CHANGES 8 and 14): the original's unused heroes. As
    // cards they are played on a base hero in the field, which turns into them.
    Hunter,
    Barbarian,
    FireMage,
    // REMAKE CHANGE 26: a new base hero and its two evolutions.
    Alchemist,
    Druid,
    Necromancer,
    // REMAKE CHANGE 27: another, with two more.
    Jester,
    Pirate,
    Outlaw,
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
            CardKind::Hunter => "Hunter",
            CardKind::Barbarian => "Barbarian",
            CardKind::FireMage => "Fire Mage",
            CardKind::Alchemist => "Alchemist",
            CardKind::Druid => "Druid",
            CardKind::Necromancer => "Necromancer",
            CardKind::Jester => "Jester",
            CardKind::Pirate => "Pirate",
            CardKind::Outlaw => "Outlaw",
        }
    }

    pub fn base_cost(self) -> i32 {
        match self {
            CardKind::Archer | CardKind::Warrior | CardKind::Mage | CardKind::Cleric | CardKind::Alchemist => 50,
            CardKind::Jester => 40,
            k if k.is_evolution() => EVOLVE_ARCANA,
            // Costs 1 "sphere" in the file, paid from a legacy counter, not from
            // Arcana: it's free, but you need at least 1 Arcana to pick it.
            CardKind::Thunder => 0,
            CardKind::Cure | CardKind::Endurance | CardKind::Curse => 20,
            _ => 10,
        }
    }

    pub fn is_hero(self) -> bool {
        self.is_fighter() || self == CardKind::Cleric
    }

    /// Hero cards that attack.
    pub fn is_fighter(self) -> bool {
        !self.evolutions().is_empty()
    }

    /// Cards that turn a hero in the field into a stronger class.
    pub fn is_evolution(self) -> bool {
        self != self.base_form()
    }

    pub fn is_spell(self) -> bool {
        !self.is_hero() && !self.is_evolution()
    }

    /// What this hero can turn into.
    pub fn evolutions(self) -> &'static [CardKind] {
        match self {
            CardKind::Archer => &[CardKind::Hunter],
            CardKind::Warrior => &[CardKind::Barbarian],
            CardKind::Mage => &[CardKind::FireMage],
            CardKind::Alchemist => &[CardKind::Druid, CardKind::Necromancer],
            CardKind::Jester => &[CardKind::Pirate, CardKind::Outlaw],
            _ => &[],
        }
    }

    /// The base hero an evolved hero comes from (itself otherwise).
    pub fn base_form(self) -> CardKind {
        match self {
            CardKind::Hunter => CardKind::Archer,
            CardKind::Barbarian => CardKind::Warrior,
            CardKind::FireMage => CardKind::Mage,
            CardKind::Druid | CardKind::Necromancer => CardKind::Alchemist,
            CardKind::Pirate | CardKind::Outlaw => CardKind::Jester,
            k => k,
        }
    }

    pub fn blurb(self) -> &'static str {
        match self {
            CardKind::Archer => "Homing arrows",
            CardKind::Warrior => "Regenerates 1\u{a0}HP/s",
            CardKind::Mage => "Magic strike",
            CardKind::Cleric => "Stands on a well: +5 Arcana every 5\u{a0}s",
            CardKind::Thunder => "Free: 5 damage around, 3 uses",
            CardKind::Cure => "Restore up to 150 HP",
            CardKind::Endurance => "+100 max HP, heals 1\u{a0}HP/s",
            CardKind::Curse => "-1 damage. Its hits curse an area: +50% taken",
            CardKind::EagleEyes => "+30 range",
            CardKind::Hunter => "Play on an Archer: two arrows, 40% crit x1.5",
            CardKind::Barbarian => "Play on a Warrior: heavy blows, 25% stun",
            CardKind::FireMage => "Play on a Mage: far fire that splashes",
            CardKind::Alchemist => "Flasks leave puddles. Spells mix in",
            CardKind::Druid => "Play on an Alchemist: roots and thorn trees",
            CardKind::Necromancer => "Play on an Alchemist: the dead fight for you",
            CardKind::Jester => "Random blows. Throws the cards you discard",
            CardKind::Pirate => "Play on a Jester: wide shots, and kills pay crystals",
            CardKind::Outlaw => "Play on a Jester: fast stars that steal Arcana",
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
        // Damage, delay, range and hit frame are the original's unused objects;
        // it has no HP for them, so HP (and the Barbarian's regen) are START values.
        CardKind::Hunter => HeroStats { hp: 85.0, dmg: 8.0, delay: 0.9, range: 225.0, regen: 0.0, hit_frame: 12.0 },
        CardKind::Barbarian => HeroStats { hp: 140.0, dmg: 25.0, delay: 0.7, range: 100.0, regen: 1.0, hit_frame: 12.0 },
        CardKind::FireMage => HeroStats { hp: 70.0, dmg: 24.0, delay: 1.6, range: 200.0, regen: 0.0, hit_frame: 20.0 },
        // REMAKE CHANGE 26, START values. The Alchemist's damage is the splash; see alchemy.rs.
        CardKind::Alchemist => HeroStats { hp: 60.0, dmg: 4.0, delay: 2.2, range: 130.0, regen: 0.0, hit_frame: 20.0 },
        CardKind::Druid => HeroStats { hp: 110.0, dmg: 10.0, delay: 1.8, range: 150.0, regen: 0.0, hit_frame: 20.0 },
        CardKind::Necromancer => HeroStats { hp: 90.0, dmg: 20.0, delay: 1.5, range: 130.0, regen: 0.0, hit_frame: 16.0 },
        // REMAKE CHANGE 27, START values. The Jester's damage is the middle of its roll; see jester.rs.
        CardKind::Jester => HeroStats { hp: 80.0, dmg: 9.0, delay: 1.0, range: 80.0, regen: 0.0, hit_frame: 18.0 },
        CardKind::Pirate => HeroStats { hp: 120.0, dmg: 28.0, delay: 1.5, range: 140.0, regen: 0.0, hit_frame: 16.0 },
        CardKind::Outlaw => HeroStats { hp: 90.0, dmg: 17.0, delay: 0.7, range: 190.0, regen: 0.0, hit_frame: 12.0 },
        CardKind::Cleric => HeroStats { hp: 60.0, dmg: 0.0, delay: 5.0, range: 0.0, regen: 0.0, hit_frame: 0.0 },
        _ => HeroStats { hp: 0.0, dmg: 0.0, delay: 1.0, range: 0.0, regen: 0.0, hit_frame: 0.0 },
    }
}

/// Hunter: chance and multiplier of a critical arrow, and the gap between its two arrows.
pub const HUNTER_CRIT: (f32, f32) = (0.4, 1.5);
/// Barbarian: chance per hit, reach in px and seconds of the stun.
pub const BARBARIAN_STUN: (f32, f32, f32) = (0.25, 300.0, 1.5);
/// Fire Mage: share of the damage that splashes, and how far (START value).
pub const FIRE_SPLASH: (f32, f32) = (0.25, 60.0);

/// What one battle level adds to a hero's attack, on top of its health.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct LevelGain {
    pub dmg_add: f32,
    pub dmg_x: f32,
    pub range_x: f32,
    pub delay_x: f32,
    /// Seconds added to a Barbarian's stun.
    pub stun_add: f32,
    /// Multiplies a Hunter's critical hits.
    pub crit_x: f32,
}

/// The original's gains per level. The Cleric and the Summoner (None) only
/// gain health.
pub fn level_gain(kind: CardKind) -> Option<LevelGain> {
    let g = |dmg_add, dmg_x, range_x, delay_x, stun_add, crit_x| {
        Some(LevelGain { dmg_add, dmg_x, range_x, delay_x, stun_add, crit_x })
    };
    match kind {
        CardKind::Archer => g(1.0, 1.0, 1.25, 0.9325, 0.0, 1.0),
        CardKind::Warrior => g(2.0, 1.0, 1.0, 0.865, 0.0, 1.0),
        CardKind::Mage => g(2.0, 1.0, 1.0675, 0.9325, 0.0, 1.0),
        CardKind::Hunter => g(0.0, 1.0675, 1.135, 0.9325, 0.0, 1.1),
        CardKind::Barbarian => g(0.0, 1.135, 1.0, 0.865, 0.5, 1.0),
        CardKind::FireMage => g(0.0, 1.135, 1.0675, 0.9325, 0.0, 1.0),
        CardKind::Alchemist => g(1.0, 1.0, 1.0, 0.9325, 0.0, 1.0),
        CardKind::Druid => g(2.0, 1.0, 1.0675, 1.0, 0.0, 1.0),
        CardKind::Necromancer => g(0.0, 1.135, 1.0, 1.0, 0.0, 1.0),
        // Its roll widens too: JESTER_SPREAD_LEVEL.
        CardKind::Jester => g(2.0, 1.0, 1.0, 1.0, 0.0, 1.0),
        CardKind::Pirate => g(0.0, 1.135, 1.0, 1.0, 0.0, 1.0),
        CardKind::Outlaw => g(0.0, 1.0, 1.0675, 0.9325, 0.0, 1.0),
        _ => None,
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
    /// Multiplies the attack cooldown (War Horn).
    pub haste: f32,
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
            haste: 1.0,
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
            delay: (b.delay - self.speed_bonus).max(0.0) * self.haste,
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
                kind.is_fighter()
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
        RuneStat::Health | RuneStat::Cost => "hero",
        _ => "fighting hero",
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
    // Bosses (REMAKE CHANGE 5), built from the original's unused monsters.
    SlimeKing,
    SkullLord,
    ElderBeholder,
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
            EnemyKind::SlimeKing => EnemyStats { hp: 650.0, speed: 20.0, dmg: 10.0, reward: 50, radius: 22.0, res: 0.0 },
            EnemyKind::SkullLord => EnemyStats { hp: 2200.0, speed: 50.0, dmg: 20.0, reward: 50, radius: 20.0, res: 0.10 },
            EnemyKind::ElderBeholder => EnemyStats { hp: 5000.0, speed: 35.0, dmg: 25.0, reward: 50, radius: 24.0, res: 0.10 },
        }
    }

    pub fn is_boss(self) -> bool {
        matches!(self, EnemyKind::SlimeKing | EnemyKind::SkullLord | EnemyKind::ElderBeholder)
    }

    /// How close it must be to hit (the Beholder gazes from afar).
    pub fn reach(self) -> f32 {
        match self {
            EnemyKind::SlimeKing | EnemyKind::SkullLord => 38.0,
            EnemyKind::ElderBeholder => 75.0,
            _ => MONSTER_RANGE,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            EnemyKind::Baby => "Slime Baby",
            EnemyKind::Fighter => "Slime Fighter",
            EnemyKind::Demon => "Slime Demon",
            EnemyKind::SlimeKing => "Slime King",
            EnemyKind::SkullLord => "Skull Lord",
            EnemyKind::ElderBeholder => "Elder Beholder",
        }
    }
}

/// Slime King: every quarter of its health lost, it spits out this many Babies.
pub const SLIME_KING_BABIES: usize = 3;
/// Skull Lord: heals every monster near it (the original Skull Archer's skill):
/// HP, reach, every so many seconds.
pub const SKULL_HEAL: (f32, f32, f32) = (5.0, 100.0, 2.0);
/// Elder Beholder: monsters near it take 25% less damage (the original Blue
/// Beholder's skill): share, reach.
pub const BEHOLDER_SHIELD: (f32, f32) = (0.25, 100.0);
/// Curse can lower a boss's resistance by at most this much (START value).
pub const BOSS_CURSE_CAP: f32 = 1.0;
/// A stun lasts this share of its time on a boss (START value).
pub const BOSS_STUN: f32 = 0.5;

/// Wave difficulty tiers per stage, from the project file.
/// DEFAULT: stages 8 and 9 are new for the remake (the file has 7).
pub const STAGES: [&[u32]; 9] = [
    &[3, 5, 7],
    &[5, 7, 9, 11],
    &[7, 10, 13, 16],
    &[9, 12, 15, 18],
    &[11, 15, 19, 23],
    &[15, 20, 25, 30],
    &[18, 23, 28, 33, 40],
    &[22, 28, 34, 40, 46],
    &[24, 30, 36, 41, 48],
];

/// REMAKE CHANGE 5: the boss that ends a stage (0-based), if any.
pub fn boss_of(stage: usize) -> Option<EnemyKind> {
    match stage {
        2 => Some(EnemyKind::SlimeKing),
        5 => Some(EnemyKind::SkullLord),
        8 => Some(EnemyKind::ElderBeholder),
        _ => None,
    }
}

/// Pick one random wave of each tier (tier + shift, kept within the table)
/// and return the spawner rows in order, each tagged with its wave.
pub fn pick_waves(tiers: &[u32], shift: i32, rng: &mut Rng) -> Vec<(usize, Row)> {
    let mut rows = Vec::new();
    for (wi, &t) in tiers.iter().enumerate() {
        let tier = (t as i32 + shift).clamp(1, MAX_TIER as i32) as usize;
        let list = TIERS[tier];
        let w = &list[rng.below(list.len())];
        for r in w.rows {
            rows.push((wi, *r));
        }
    }
    rows
}
