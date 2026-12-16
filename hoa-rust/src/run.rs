//! A whole run: 8 stages (the original has 7; stage 8 is the remake's), crystals, the between-stage shop and the score.

use crate::battle::{Battle, Outcome};
use crate::data::*;
use crate::rng::Rng;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Offer {
    Rune { tier: u8, stat: RuneStat },
    NewCard(CardKind),
}

impl Offer {
    pub fn price(self) -> i32 {
        match self {
            Offer::Rune { tier: 1, .. } => 50,
            Offer::Rune { .. } => 100,
            Offer::NewCard(CardKind::Endurance | CardKind::Curse) => 40,
            Offer::NewCard(_) => 120,
        }
    }

    pub fn title(self) -> String {
        match self {
            Offer::Rune { tier, stat } => format!("{} Rune {}", stat.name(), if tier == 1 { "I" } else { "II" }),
            Offer::NewCard(k) => format!("{} card", k.name()),
        }
    }

    pub fn random(rng: &mut Rng) -> Offer {
        let i = rng.below(16);
        match i {
            0..=4 => Offer::Rune { tier: 1, stat: RuneStat::ALL[i] },
            5..=9 => Offer::Rune { tier: 2, stat: RuneStat::ALL[i - 5] },
            10 => Offer::NewCard(CardKind::Archer),
            11 => Offer::NewCard(CardKind::Warrior),
            12 => Offer::NewCard(CardKind::Mage),
            13 => Offer::NewCard(CardKind::Thunder),
            14 => Offer::NewCard(CardKind::Endurance),
            _ => Offer::NewCard(CardKind::Curse),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Slot {
    pub offer: Option<Offer>,
    pub locked: bool,
}

#[derive(Clone, Debug, Default)]
pub struct StageSummary {
    pub stage: usize,
    pub interest: i32,
    pub crystallized: i32,
    pub uncollected: i32,
    pub challenge_bonus: i32,
    pub total: i32,
    pub kills: usize,
    pub spent: i32,
}

pub struct Run {
    pub seed: u64,
    pub rng: Rng,
    pub deck: Vec<Card>,
    pub crystals: i32,
    /// Score: every crystal gained over the run.
    pub collected: i32,
    pub stage: usize,
    pub challenge: u32,
    pub shop: [Slot; 5],
    pub summary: StageSummary,
    pub battle: Option<Battle>,
    pub result: Option<Outcome>,
}

impl Run {
    pub fn new(seed: u64) -> Self {
        let mut r = Run {
            seed,
            rng: Rng::new(seed),
            deck: starting_deck(),
            crystals: 0,
            collected: 0,
            stage: 0,
            challenge: 0,
            shop: [Slot { offer: None, locked: false }; 5],
            summary: StageSummary::default(),
            battle: None,
            result: None,
        };
        r.start_stage();
        r
    }

    pub fn stages(&self) -> usize {
        STAGES.len()
    }

    pub fn start_stage(&mut self) {
        let seed = self.seed.wrapping_mul(31).wrapping_add(self.stage as u64 * 7919 + 1);
        self.battle = Some(Battle::new(&self.deck, STAGES[self.stage], self.challenge, seed));
    }

    /// Call once the battle reports an outcome.
    pub fn finish_stage(&mut self) {
        let Some(b) = self.battle.as_ref() else { return };
        match b.outcome {
            Some(Outcome::Lost) => {
                self.result = Some(Outcome::Lost);
            }
            Some(Outcome::Won) => {
                let interest = (self.crystals as f32 * INTEREST).round() as i32;
                let crystallized = b.arcana.max(0);
                let uncollected = b.ring_arcana_left();
                // No victory or challenge bonus in the original (Victory()).
                let challenge_bonus = 0;
                let total = interest + crystallized + uncollected;
                self.summary = StageSummary {
                    stage: self.stage + 1,
                    interest,
                    crystallized,
                    uncollected,
                    challenge_bonus,
                    total,
                    kills: b.kills,
                    spent: b.arcana_spent,
                };
                self.crystals += total;
                self.collected += total;
                self.stage += 1;
                if self.stage >= STAGES.len() {
                    self.result = Some(Outcome::Won);
                } else {
                    self.fill_shop(false);
                }
            }
            None => return,
        }
        self.battle = None;
    }

    /// New offers in every unlocked slot (and in empty locked ones).
    pub fn fill_shop(&mut self, keep_locked: bool) {
        for i in 0..self.shop.len() {
            let s = self.shop[i];
            if keep_locked && s.locked && s.offer.is_some() {
                continue;
            }
            if s.locked && s.offer.is_some() {
                continue;
            }
            self.shop[i] = Slot { offer: Some(Offer::random(&mut self.rng)), locked: false };
        }
    }

    pub fn reroll(&mut self) -> bool {
        if self.crystals < REROLL_COST {
            return false;
        }
        self.crystals -= REROLL_COST;
        self.fill_shop(true);
        true
    }

    pub fn toggle_lock(&mut self, i: usize) {
        if self.shop[i].offer.is_some() {
            self.shop[i].locked = !self.shop[i].locked;
        }
    }

    /// Buy a new card outright. Runes go through `apply_rune_from_shop`.
    pub fn buy_card(&mut self, i: usize) -> bool {
        let Some(Offer::NewCard(k)) = self.shop[i].offer else { return false };
        let price = Offer::NewCard(k).price();
        // pickCard needs strictly more crystals than the price.
        if self.crystals <= price {
            return false;
        }
        self.crystals -= price;
        self.deck.push(Card::new(k));
        self.shop[i] = Slot { offer: None, locked: false };
        true
    }

    pub fn rune_targets(&self, i: usize) -> Vec<usize> {
        match self.shop[i].offer {
            Some(Offer::Rune { stat, .. }) => {
                (0..self.deck.len()).filter(|&d| stat.fits(self.deck[d].kind)).collect()
            }
            _ => Vec::new(),
        }
    }

    pub fn apply_rune_from_shop(&mut self, slot: usize, deck_idx: usize) -> bool {
        let Some(offer @ Offer::Rune { tier, stat }) = self.shop[slot].offer else { return false };
        if self.crystals < offer.price() || !stat.fits(self.deck[deck_idx].kind) {
            return false;
        }
        self.crystals -= offer.price();
        apply_rune(&mut self.deck[deck_idx], tier, stat);
        self.shop[slot] = Slot { offer: None, locked: false };
        true
    }

    pub fn next_stage(&mut self, raise_challenge: bool) {
        if raise_challenge {
            self.challenge += CHALLENGE_STEP;
        }
        self.start_stage();
    }
}
