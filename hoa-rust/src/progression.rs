//! What happens between stages (REMAKE CHANGES 5 to 10): artifacts, the
//! Summoner's upgrades, the characters on the map and the witch's pacts.
//! Every number here is also in hoa-source/hoa_balance.yaml under
//! `progression`; tools/check_balance.py compares the two. Numbers marked
//! START are first guesses to tune by playing.

use crate::data::*;
use crate::rng::Rng;

/// START: crystals paid when you turn down all three boss artifacts.
pub const BOSS_SKIP_CRYSTALS: i32 = 150;
/// START: price of an evolution card at the centaur (200 when it changed a card
/// for good, before change 14).
pub const EVOLVE_PRICE: i32 = 120;
/// START: chances (percent) that a box holds 1, 2 or 3 characters. The boxes of
/// one choice never all hold the same number, and the box with more
/// characters has the heavier monsters.
pub const BOX_NPC_PCT: [usize; 3] = [35, 45, 20];
/// START: how many wave tiers a box's monsters can be moved up or down.
pub const BOX_SHIFT: i32 = 2;
/// START: after this many stops in a row without him, the centaur is on a box.
pub const CENTAUR_WAIT: usize = 2;
/// START: the old lady's price for removing a spell, and how much it rises
/// each time in the same run.
pub const REMOVE_PRICE: i32 = 30;
pub const REMOVE_STEP: i32 = 20;
/// START: crystals a pact can pay.
pub const PACT_CRYSTALS: i32 = 150;
/// START: chances (percent) of each kind of prize; the rest are artifacts.
pub const PRIZE_CARD_PCT: usize = 45;
pub const PRIZE_RUNE_PCT: usize = 35;

// -------------------------------------------------------------- artifacts

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Artifact {
    // Sold by the dealer and offered as prizes.
    FullChalice,
    DeepWells,
    WarBanner,
    OakShield,
    HawkCharm,
    SwiftDeck,
    ThornCrown,
    StormFlask,
    MoneyPouch,
    WarmHearth,
    GraveCoin,
    // Slime King.
    RoyalJelly,
    SplitCore,
    KingsCrown,
    // Skull Lord.
    CaptainsBlade,
    Phylactery,
    WarHorn,
}

pub const COMMON: [Artifact; 11] = [
    Artifact::FullChalice,
    Artifact::DeepWells,
    Artifact::WarBanner,
    Artifact::OakShield,
    Artifact::HawkCharm,
    Artifact::SwiftDeck,
    Artifact::ThornCrown,
    Artifact::StormFlask,
    Artifact::MoneyPouch,
    Artifact::WarmHearth,
    Artifact::GraveCoin,
];

impl Artifact {
    pub fn name(self) -> &'static str {
        use Artifact::*;
        match self {
            FullChalice => "Full Chalice",
            DeepWells => "Deep Wells",
            WarBanner => "War Banner",
            OakShield => "Oak Shield",
            HawkCharm => "Hawk Charm",
            SwiftDeck => "Swift Deck",
            ThornCrown => "Thorn Crown",
            StormFlask => "Storm Flask",
            MoneyPouch => "Money Pouch",
            WarmHearth => "Warm Hearth",
            GraveCoin => "Grave Coin",
            RoyalJelly => "Royal Jelly",
            SplitCore => "Split Core",
            KingsCrown => "King's Crown",
            CaptainsBlade => "Captain's Blade",
            Phylactery => "Phylactery",
            WarHorn => "War Horn",
        }
    }

    pub fn text(self) -> &'static str {
        use Artifact::*;
        match self {
            FullChalice => "Start each stage with +30 Arcana",
            DeepWells => "Each Arcana well holds +20",
            WarBanner => "Heroes deal +2 damage",
            OakShield => "Heroes have +30 health",
            HawkCharm => "Heroes have +20 range",
            SwiftDeck => "Draw a card every 8\u{a0}s, not 10",
            ThornCrown => "Monsters that hit your Summoner take 10",
            StormFlask => "Thunder has +1 charge",
            MoneyPouch => "Interest can pay up to 75",
            WarmHearth => "Your Summoner heals 1 per second",
            GraveCoin => "Sacrifices pay +25 Arcana",
            RoyalJelly => "Heroes have +80 health",
            SplitCore => "Your first hero each stage is free",
            KingsCrown => "Each Arcana well holds +40",
            CaptainsBlade => "Heroes deal +5 damage",
            Phylactery => "Once a stage, your Summoner survives death with half health",
            WarHorn => "Heroes wait 20% less between attacks",
        }
    }

    /// START: the dealer's prices. Boss artifacts are never sold.
    pub fn price(self) -> i32 {
        use Artifact::*;
        match self {
            FullChalice => 120,
            DeepWells => 140,
            WarBanner => 150,
            OakShield => 120,
            HawkCharm => 130,
            SwiftDeck => 110,
            ThornCrown => 120,
            StormFlask => 100,
            MoneyPouch => 90,
            WarmHearth => 110,
            GraveCoin => 80,
            _ => 0,
        }
    }
}

/// The three artifacts a boss leaves behind. The last boss ends the run.
pub fn boss_artifacts(boss: EnemyKind) -> Vec<Artifact> {
    match boss {
        EnemyKind::SlimeKing => vec![Artifact::RoyalJelly, Artifact::SplitCore, Artifact::KingsCrown],
        EnemyKind::SkullLord => vec![Artifact::CaptainsBlade, Artifact::Phylactery, Artifact::WarHorn],
        _ => Vec::new(),
    }
}

// --------------------------------------------------- the maiden's upgrades

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SummonerPath {
    Vigor,
    Wellspring,
    Might,
}

impl SummonerPath {
    pub const ALL: [SummonerPath; 3] = [SummonerPath::Vigor, SummonerPath::Wellspring, SummonerPath::Might];

    pub fn name(self) -> &'static str {
        match self {
            SummonerPath::Vigor => "Vigor",
            SummonerPath::Wellspring => "Wellspring",
            SummonerPath::Might => "Might",
        }
    }

    pub fn text(self) -> &'static str {
        match self {
            SummonerPath::Vigor => "+100 health",
            SummonerPath::Wellspring => "Draws +3 Arcana each time, and its well holds +30",
            SummonerPath::Might => "+5 damage and +20 range",
        }
    }
}

// ----------------------------------------------------------- the witch

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Curse {
    Swarm,
    Frailty,
    DryWells,
    QuickFoes,
    HeavyHand,
}

impl Curse {
    pub const ALL: [Curse; 5] = [Curse::Swarm, Curse::Frailty, Curse::DryWells, Curse::QuickFoes, Curse::HeavyHand];

    pub fn name(self) -> &'static str {
        match self {
            Curse::Swarm => "Swarm",
            Curse::Frailty => "Frailty",
            Curse::DryWells => "Dry wells",
            Curse::QuickFoes => "Quick foes",
            Curse::HeavyHand => "Heavy hand",
        }
    }

    pub fn text(self) -> &'static str {
        match self {
            Curse::Swarm => "Every wave is 3 tiers higher",
            Curse::Frailty => "Your Summoner starts at half health",
            Curse::DryWells => "The Arcana wells start half empty",
            Curse::QuickFoes => "Monsters walk 25% faster",
            Curse::HeavyHand => "You draw a card every 15\u{a0}s",
        }
    }
}

/// The original's "Challenge +3", for one stage only.
pub const SWARM_SHIFT: i32 = 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PactReward {
    Crystals,
    Artifacts,
    GreatRunes,
}

impl PactReward {
    pub fn text(self) -> String {
        match self {
            PactReward::Crystals => format!("{PACT_CRYSTALS} crystals"),
            PactReward::Artifacts => "Pick 1 of 3 artifacts".into(),
            PactReward::GreatRunes => "Pick 1 of 3 Runes II".into(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Pact {
    pub curse: Curse,
    pub reward: PactReward,
}

// ------------------------------------------------------------ characters

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Npc {
    Trainer,
    Centaur,
    Mage,
    Dealer,
    Witch,
    OldLady,
    /// Only before stage 1 and after a boss, never on a box.
    Maiden,
}

impl Npc {
    pub const STOPS: [Npc; 6] = [Npc::Trainer, Npc::Centaur, Npc::Mage, Npc::Dealer, Npc::Witch, Npc::OldLady];

    pub fn name(self) -> &'static str {
        match self {
            Npc::Trainer => "Trainer",
            Npc::Centaur => "Chiron",
            Npc::Mage => "Mage",
            // Working name: the doc leaves it for the designer to pick.
            Npc::Dealer => "Dealer",
            Npc::Witch => "Witch",
            Npc::OldLady => "Old lady",
            Npc::Maiden => "Maiden",
        }
    }

    /// Those with SHOP_SHOWS things to sell.
    pub fn is_shop(self) -> bool {
        matches!(self, Npc::Trainer | Npc::Centaur | Npc::Mage | Npc::Dealer)
    }

    /// Two or three words for the map box.
    pub fn trade(self) -> &'static str {
        match self {
            Npc::Trainer => "hero cards",
            Npc::Centaur => "evolution cards",
            Npc::Mage => "spell cards",
            Npc::Dealer => "artifacts",
            Npc::Witch => "risky pacts",
            Npc::OldLady => "removes spells",
            Npc::Maiden => "Summoner upgrades",
        }
    }

    pub fn greeting(self) -> &'static str {
        match self {
            Npc::Trainer => "Fresh recruits, ready to fight. Who do you need?",
            Npc::Centaur => "I have taught heroes before. Take my lessons into battle.",
            Npc::Mage => "Careful with these. Some of them bite.",
            Npc::Dealer => "Each of these outlived its owner. A fair price, no questions.",
            Npc::Witch => "A small curse for your next fight. Survive it and I pay well.",
            Npc::OldLady => "Too many spells weigh on you, dear. I can take one away.",
            Npc::Maiden => "Kneel, Summoner. Let me turn Arcana into strength.",
        }
    }
}

/// START: prices of cards at the trainer and the mage. The original sells
/// Archer, Warrior, Mage and Thunder for 120, Endurance and Curse for 40.
pub fn card_price(k: CardKind) -> i32 {
    match k {
        CardKind::Archer | CardKind::Warrior | CardKind::Mage | CardKind::Alchemist | CardKind::Jester | CardKind::Thunder => 120,
        CardKind::Cleric => 80,
        CardKind::Endurance | CardKind::Curse | CardKind::Cure => 40,
        CardKind::EagleEyes => 30,
        CardKind::Hunter | CardKind::Barbarian | CardKind::FireMage | CardKind::Druid | CardKind::Necromancer => EVOLVE_PRICE,
        CardKind::Pirate | CardKind::Outlaw => EVOLVE_PRICE,
    }
}

/// REMAKE CHANGE 28 (the designer's number): places in every shop. A new card or
/// artifact only has to join one of the lists below (or COMMON) to be sold.
pub const SHOP_SHOWS: usize = 9;

/// Goods for `places` places: every different one once, then second copies, and
/// so on (START). When there are more than fit, those `wanted` go first and the
/// rest is chance. Each round keeps the order of `goods`, wanted ones first.
pub fn stock<T: Copy>(goods: &[T], places: usize, wanted: impl Fn(&T) -> bool, rng: &mut Rng) -> Vec<T> {
    let mut out = Vec::new();
    while !goods.is_empty() && out.len() < places {
        let mut v: Vec<usize> = (0..goods.len()).collect();
        rng.shuffle(&mut v);
        v.sort_by_key(|&i| !wanted(&goods[i]));
        v.truncate(places - out.len());
        v.sort_by_key(|&i| (!wanted(&goods[i]), i));
        out.extend(v.into_iter().map(|i| goods[i]));
    }
    out
}

pub const TRAINER_CARDS: &[CardKind] =
    &[CardKind::Archer, CardKind::Warrior, CardKind::Mage, CardKind::Alchemist, CardKind::Jester, CardKind::Cleric];
/// Chiron puts those that fit your deck first.
pub const CENTAUR_CARDS: &[CardKind] = &[
    CardKind::Hunter,
    CardKind::Barbarian,
    CardKind::FireMage,
    CardKind::Druid,
    CardKind::Necromancer,
    CardKind::Pirate,
    CardKind::Outlaw,
];
pub const MAGE_CARDS: &[CardKind] =
    &[CardKind::Thunder, CardKind::Cure, CardKind::Endurance, CardKind::Curse, CardKind::EagleEyes];

// ---------------------------------------------------------------- prizes

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Prize {
    Card(CardKind),
    Rune { tier: u8, stat: RuneStat },
    Artifact(Artifact),
}

impl Prize {
    pub fn title(self) -> String {
        match self {
            Prize::Card(k) => format!("{} card", k.name()),
            Prize::Rune { tier, stat } => format!("{} Rune {}", stat.name(), if tier == 1 { "I" } else { "II" }),
            Prize::Artifact(a) => a.name().to_string(),
        }
    }
}

const PRIZE_CARDS: [CardKind; 9] = [
    CardKind::Archer,
    CardKind::Warrior,
    CardKind::Mage,
    CardKind::Alchemist,
    CardKind::Jester,
    CardKind::Cleric,
    CardKind::Thunder,
    CardKind::Endurance,
    CardKind::Curse,
];

/// START: chance (percent) that a prize rune is a Rune II, by the stage just
/// cleared (1-based). Always after a boss.
pub fn great_rune_pct(cleared: usize) -> usize {
    if boss_of(cleared - 1).is_some() {
        100
    } else if cleared >= 5 {
        50
    } else {
        25
    }
}

/// Artifacts not owned yet that the dealer or a prize can offer, shuffled.
pub fn fresh_artifacts(owned: &[Artifact], rng: &mut Rng) -> Vec<Artifact> {
    let mut v: Vec<Artifact> = COMMON.iter().copied().filter(|a| !owned.contains(a)).collect();
    rng.shuffle(&mut v);
    v
}

/// Three different prizes for clearing stage `cleared` (1-based).
pub fn roll_prizes(cleared: usize, owned: &[Artifact], rng: &mut Rng) -> Vec<Prize> {
    let mut out: Vec<Prize> = Vec::new();
    while out.len() < 3 {
        let roll = rng.below(100);
        let p = if roll < PRIZE_CARD_PCT {
            Prize::Card(PRIZE_CARDS[rng.below(PRIZE_CARDS.len())])
        } else if roll < PRIZE_CARD_PCT + PRIZE_RUNE_PCT {
            let tier = if rng.below(100) < great_rune_pct(cleared) { 2 } else { 1 };
            Prize::Rune { tier, stat: RuneStat::ALL[rng.below(5)] }
        } else {
            match fresh_artifacts(owned, rng).first() {
                Some(&a) => Prize::Artifact(a),
                None => continue,
            }
        };
        if !out.contains(&p) {
            out.push(p);
        }
    }
    out
}

// ------------------------------------------------------ what a stage gets

/// The monsters of one stage, rolled before you see its box on the map.
#[derive(Clone, Debug)]
pub struct StagePlan {
    pub rows: Vec<(usize, Row)>,
    pub wave_count: usize,
    pub boss: Option<EnemyKind>,
}

impl StagePlan {
    pub fn roll(stage: usize, shift: i32, rng: &mut Rng) -> StagePlan {
        let tiers = STAGES[stage];
        StagePlan { rows: pick_waves(tiers, shift, rng), wave_count: tiers.len(), boss: boss_of(stage) }
    }

    /// Monsters by kind, boss last.
    pub fn counts(&self) -> Vec<(EnemyKind, usize)> {
        let mut out = Vec::new();
        for k in [EnemyKind::Baby, EnemyKind::Fighter, EnemyKind::Demon] {
            let n: usize = self.rows.iter().filter(|(_, r)| r.monster == k).map(|(_, r)| r.count as usize).sum();
            if n > 0 {
                out.push((k, n));
            }
        }
        if let Some(b) = self.boss {
            out.push((b, 1));
        }
        out
    }

    pub fn total_hp(&self) -> f32 {
        self.counts().iter().map(|(k, n)| k.stats().hp * *n as f32).sum()
    }
}

/// Everything artifacts, Summoner upgrades and a pact change about a battle.
#[derive(Clone, Debug)]
pub struct Mods {
    pub start_arcana: i32,
    pub ring_arcana: i32,
    pub summoner: HeroStats,
    /// Share of its health the Summoner starts with.
    pub summoner_start: f32,
    pub summoner_draw: i32,
    pub summoner_ring_bonus: i32,
    pub hero_dmg: f32,
    pub hero_hp: f32,
    pub hero_range: f32,
    pub hero_delay: f32,
    pub draw_every: f32,
    pub thorns: f32,
    pub sacrifice: i32,
    pub thunder_charges: u8,
    pub first_hero_free: bool,
    pub second_life: bool,
    pub monster_speed: f32,
}

impl Default for Mods {
    fn default() -> Self {
        Mods {
            start_arcana: STARTING_ARCANA,
            ring_arcana: RING_ARCANA,
            summoner: SUMMONER,
            summoner_start: 1.0,
            summoner_draw: 5,
            summoner_ring_bonus: 0,
            hero_dmg: 0.0,
            hero_hp: 0.0,
            hero_range: 0.0,
            hero_delay: 1.0,
            draw_every: DRAW_EVERY,
            thorns: 0.0,
            sacrifice: SACRIFICE_ARCANA,
            thunder_charges: 3,
            first_hero_free: false,
            second_life: false,
            monster_speed: 1.0,
        }
    }
}

impl Mods {
    pub fn new(artifacts: &[Artifact], paths: &[SummonerPath], pact: Option<Pact>) -> Mods {
        let mut m = Mods::default();
        for p in paths {
            match p {
                SummonerPath::Vigor => m.summoner.hp += 100.0,
                SummonerPath::Wellspring => {
                    m.summoner_draw += 3;
                    m.summoner_ring_bonus += 30;
                }
                SummonerPath::Might => {
                    m.summoner.dmg += 5.0;
                    m.summoner.range += 20.0;
                }
            }
        }
        for a in artifacts {
            use Artifact::*;
            match a {
                FullChalice => m.start_arcana += 30,
                DeepWells => m.ring_arcana += 20,
                WarBanner => m.hero_dmg += 2.0,
                OakShield => m.hero_hp += 30.0,
                HawkCharm => m.hero_range += 20.0,
                SwiftDeck => m.draw_every -= 2.0,
                ThornCrown => m.thorns += 10.0,
                StormFlask => m.thunder_charges += 1,
                MoneyPouch => {} // see interest_cap
                WarmHearth => m.summoner.regen += 1.0,
                GraveCoin => m.sacrifice += 25,
                // No healing here: a Cleric that heals 1 a second can hold a
                // lone Slime Baby forever, and the stage would never end.
                RoyalJelly => m.hero_hp += 80.0,
                SplitCore => m.first_hero_free = true,
                KingsCrown => m.ring_arcana += 40,
                CaptainsBlade => m.hero_dmg += 5.0,
                Phylactery => m.second_life = true,
                WarHorn => m.hero_delay *= 0.8,
            }
        }
        match pact.map(|p| p.curse) {
            Some(Curse::Frailty) => m.summoner_start = 0.5,
            Some(Curse::DryWells) => {
                m.ring_arcana /= 2;
                m.summoner_ring_bonus /= 2;
            }
            Some(Curse::QuickFoes) => m.monster_speed = 1.25,
            Some(Curse::HeavyHand) => m.draw_every += 5.0,
            // Swarm changes the plan, not the battle.
            Some(Curse::Swarm) | None => {}
        }
        m
    }
}

pub fn interest_cap(artifacts: &[Artifact]) -> i32 {
    INTEREST_CAP + if artifacts.contains(&Artifact::MoneyPouch) { 25 } else { 0 }
}
