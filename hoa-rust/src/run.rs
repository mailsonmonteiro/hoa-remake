//! A whole run: 9 stages with bosses at 3, 6 and 9, and what happens
//! between them (REMAKE CHANGES 5 to 10). The order is:
//! maiden, stage 1, then after each stage: prize (1 of 3), the witch's
//! reward if a pact was kept, boss artifact and maiden after a boss, 2 or 3
//! boxes on the map, the 1 to 3 characters of the box you pick, next stage.

use crate::battle::{Battle, Outcome};
use crate::data::*;
use crate::progression::*;
use crate::rng::Rng;
use crate::stages::{self, MAX_SPAWNS, StageMap};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Maiden,
    Battle,
    Prize,
    /// The extra pick a kept pact pays.
    PactPrize,
    BossArtifact,
    Stops,
    Visit,
    Over,
}

#[derive(Clone, Debug, Default)]
pub struct StageSummary {
    pub stage: usize,
    pub interest: i32,
    pub interest_capped: bool,
    pub crystallized: i32,
    /// Battle fervor: the extra crystals on top of `crystallized`.
    pub fervor: i32,
    pub uncollected: i32,
    /// Crystals the Pirates made (change 27).
    pub plunder: i32,
    pub pact: i32,
    pub total: i32,
    pub kills: usize,
    pub spent: i32,
}

/// One box on the map.
#[derive(Clone, Debug)]
pub struct Route {
    /// 1 to 3 different characters, all of them yours to visit.
    pub npcs: Vec<Npc>,
    /// Which checkpoint the box points at (StageMap::spawns).
    pub checkpoint: usize,
    pub shift: i32,
    pub plan: StagePlan,
    /// 1 to 3 skulls: lighter, usual or heavier than the stage normally is.
    pub danger: u8,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ware {
    Card(CardKind),
    Artifact(Artifact),
}

impl Ware {
    pub fn price(self) -> i32 {
        match self {
            Ware::Card(k) => card_price(k),
            Ware::Artifact(a) => a.price(),
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Ware::Card(k) => k.name(),
            Ware::Artifact(a) => a.name(),
        }
    }
    pub fn text(self) -> &'static str {
        match self {
            Ware::Card(k) => k.blurb(),
            Ware::Artifact(a) => a.text(),
        }
    }
}

/// The character you walked to.
#[derive(Clone, Debug)]
pub struct Visit {
    pub npc: Npc,
    /// You've been to this one (the next stage waits for all of them).
    pub seen: bool,
    /// For sale; None once sold.
    pub wares: Vec<Option<Ware>>,
    pub pacts: Vec<Pact>,
}

pub struct Run {
    pub seed: u64,
    pub rng: Rng,
    pub phase: Phase,
    pub deck: Vec<Card>,
    pub crystals: i32,
    /// Score: every crystal gained over the run.
    pub collected: i32,
    /// The stage being played, or the next one (0-based).
    pub stage: usize,
    pub artifacts: Vec<Artifact>,
    pub paths: Vec<SummonerPath>,
    pub maiden_offer: Vec<SummonerPath>,
    pub prizes: Vec<Prize>,
    /// A rune you picked and still have to put on a card.
    pub pending_rune: Option<(u8, RuneStat)>,
    pub routes: Vec<Route>,
    /// The characters of the path you took, and which one you're with.
    pub visits: Vec<Visit>,
    pub at: usize,
    /// The pact for the next (or current) stage.
    pub pact: Option<Pact>,
    /// A kept pact whose pick is still owed.
    owed: Option<PactReward>,
    pub removals: i32,
    /// Stops in a row with no centaur among the boxes.
    no_centaur: usize,
    pub plan: StagePlan,
    /// The plan the box showed, before any Swarm pact.
    route_plan: StagePlan,
    route_shift: i32,
    pub summary: StageSummary,
    /// The land of each stage, and the one you're on (after a stage, still
    /// the one you fought on).
    pub maps: Vec<&'static StageMap>,
    pub land: &'static StageMap,
    pub battle: Option<Battle>,
    pub result: Option<Outcome>,
}

impl Run {
    pub fn new(seed: u64) -> Self {
        Self::on(seed, stages::pick_for_run(seed, STAGES.len()))
    }

    /// A run on these lands, one per stage.
    pub fn on(seed: u64, maps: Vec<&'static StageMap>) -> Self {
        let mut rng = Rng::new(seed);
        let plan = StagePlan::roll(0, 0, &mut rng);
        let mut r = Run {
            seed,
            rng,
            phase: Phase::Maiden,
            deck: starting_deck(),
            crystals: 0,
            collected: 0,
            stage: 0,
            artifacts: Vec::new(),
            paths: Vec::new(),
            maiden_offer: Vec::new(),
            prizes: Vec::new(),
            pending_rune: None,
            routes: Vec::new(),
            visits: Vec::new(),
            at: 0,
            pact: None,
            owed: None,
            removals: 0,
            no_centaur: 0,
            route_plan: plan.clone(),
            route_shift: 0,
            plan,
            summary: StageSummary::default(),
            land: maps[0],
            maps,
            battle: None,
            result: None,
        };
        r.meet_maiden();
        r
    }

    pub fn stages(&self) -> usize {
        STAGES.len()
    }

    /// True when the next stage is the last one.
    pub fn last_stage(&self) -> bool {
        self.stage + 1 == STAGES.len()
    }

    fn gain(&mut self, crystals: i32) {
        self.crystals += crystals;
        self.collected += crystals;
    }

    // ---------------------------------------------------------- the maiden

    /// She offers 2 of the 3 paths, and you take one.
    fn meet_maiden(&mut self) {
        let mut v = SummonerPath::ALL.to_vec();
        self.rng.shuffle(&mut v);
        v.truncate(2);
        self.maiden_offer = v;
        self.phase = Phase::Maiden;
    }

    pub fn take_path(&mut self, i: usize) {
        if self.phase != Phase::Maiden || i >= self.maiden_offer.len() {
            return;
        }
        self.paths.push(self.maiden_offer[i]);
        if self.stage == 0 {
            self.start_stage();
        } else {
            self.show_stops();
        }
    }

    // ---------------------------------------------------------- the stage

    pub fn start_stage(&mut self) {
        let seed = self.seed.wrapping_mul(31).wrapping_add(self.stage as u64 * 7919 + 1);
        let mods = Mods::new(&self.artifacts, &self.paths, self.pact);
        self.land = self.maps[self.stage];
        self.battle = Some(Battle::on(self.land, &self.deck, &self.plan, &mods, seed));
        self.visits.clear();
        self.at = 0;
        self.routes.clear();
        self.phase = Phase::Battle;
    }

    /// Call once the battle reports an outcome.
    pub fn finish_stage(&mut self) {
        let Some(b) = self.battle.as_ref() else { return };
        match b.outcome {
            Some(Outcome::Lost) => {
                self.result = Some(Outcome::Lost);
                self.phase = Phase::Over;
            }
            Some(Outcome::Won) => {
                let full = (self.crystals as f32 * INTEREST).round() as i32;
                let interest = full.min(interest_cap(&self.artifacts));
                let crystallized = b.arcana.max(0);
                let fervor = (crystallized as f32 * BATTLE_FERVOR).round() as i32 - crystallized;
                let uncollected = b.ring_arcana_left();
                let came_from = b.spawned_at;
                let mut pact_crystals = 0;
                match self.pact.take().map(|p| p.reward) {
                    Some(PactReward::Crystals) => pact_crystals = PACT_CRYSTALS,
                    Some(r) => self.owed = Some(r),
                    None => {}
                }
                let total = interest + crystallized + fervor + uncollected + b.plunder + pact_crystals;
                self.summary = StageSummary {
                    stage: self.stage + 1,
                    interest,
                    interest_capped: full > interest,
                    crystallized,
                    fervor,
                    uncollected,
                    plunder: b.plunder,
                    pact: pact_crystals,
                    total,
                    kills: b.kills,
                    spent: b.arcana_spent,
                };
                self.gain(total);
                self.stage += 1;
                if self.stage >= STAGES.len() {
                    self.result = Some(Outcome::Won);
                    self.phase = Phase::Over;
                } else {
                    self.roll_routes(came_from);
                    self.prizes = roll_prizes(self.stage, &self.artifacts, &mut self.rng);
                    self.phase = Phase::Prize;
                }
            }
            None => return,
        }
        self.battle = None;
    }

    // ---------------------------------------------------------- the prizes

    /// Take a prize. A rune stays in hand (`pending_rune`) until it's put on a card.
    pub fn take_prize(&mut self, i: usize) {
        if !matches!(self.phase, Phase::Prize | Phase::PactPrize) || i >= self.prizes.len() {
            return;
        }
        match self.prizes[i] {
            Prize::Card(k) => self.deck.push(Card::new(k)),
            Prize::Artifact(a) => self.artifacts.push(a),
            Prize::Rune { tier, stat } => {
                self.pending_rune = Some((tier, stat));
                return;
            }
        }
        self.after_prize();
    }

    pub fn skip_prize(&mut self) {
        if matches!(self.phase, Phase::Prize | Phase::PactPrize) {
            self.pending_rune = None;
            self.after_prize();
        }
    }

    pub fn rune_fits(&self, d: usize) -> bool {
        self.pending_rune.map(|(_, s)| s.fits(self.deck[d].kind)).unwrap_or(false)
    }

    pub fn put_rune(&mut self, d: usize) -> bool {
        let Some((tier, stat)) = self.pending_rune else { return false };
        if d >= self.deck.len() || !stat.fits(self.deck[d].kind) {
            return false;
        }
        apply_rune(&mut self.deck[d], tier, stat);
        self.pending_rune = None;
        self.after_prize();
        true
    }

    fn after_prize(&mut self) {
        if let Some(r) = self.owed.take() {
            self.prizes = match r {
                PactReward::GreatRunes => {
                    let mut s = RuneStat::ALL.to_vec();
                    self.rng.shuffle(&mut s);
                    s.into_iter().take(3).map(|stat| Prize::Rune { tier: 2, stat }).collect()
                }
                _ => fresh_artifacts(&self.artifacts, &mut self.rng).into_iter().take(3).map(Prize::Artifact).collect(),
            };
            if !self.prizes.is_empty() {
                self.phase = Phase::PactPrize;
                return;
            }
            // No artifact left to offer: she pays crystals instead.
            self.gain(PACT_CRYSTALS);
        }
        if boss_of(self.stage - 1).is_some() {
            self.phase = Phase::BossArtifact;
        } else {
            self.show_stops();
        }
    }

    // ------------------------------------------------------ boss artifacts

    pub fn boss_choices(&self) -> Vec<Artifact> {
        if self.stage == 0 { Vec::new() } else { boss_of(self.stage - 1).map(boss_artifacts).unwrap_or_default() }
    }

    /// Some(i) takes one of the three, None turns them into crystals.
    pub fn take_boss_artifact(&mut self, i: Option<usize>) {
        if self.phase != Phase::BossArtifact {
            return;
        }
        match i {
            Some(i) => {
                let Some(&a) = self.boss_choices().get(i) else { return };
                self.artifacts.push(a);
            }
            None => self.gain(BOSS_SKIP_CRYSTALS),
        }
        self.meet_maiden();
    }

    // ------------------------------------------------------ boxes on the map

    /// 2 or 3 boxes at the checkpoints most monsters came from.
    fn roll_routes(&mut self, came_from: [usize; MAX_SPAWNS]) {
        let mut spots: Vec<usize> = (0..self.land.spawns.len()).collect();
        self.rng.shuffle(&mut spots);
        spots.sort_by_key(|&i| std::cmp::Reverse(came_from[i]));
        let mut npcs: Vec<Npc> = Npc::STOPS.to_vec();
        if !self.deck.iter().any(|c| c.kind.is_fighter()) {
            npcs.retain(|n| *n != Npc::Centaur);
        }
        if !self.deck.iter().any(|c| c.kind.is_spell()) {
            npcs.retain(|n| *n != Npc::OldLady);
        }
        let n = 2 + self.rng.below(2);
        let sizes = self.roll_box_sizes(n);
        let mut boxes = self.deal_npcs(&npcs, &sizes);
        // Evolutions decide a run, so bad luck can't hide the centaur for long.
        if npcs.contains(&Npc::Centaur) {
            if boxes.iter().any(|b| b.contains(&Npc::Centaur)) {
                self.no_centaur = 0;
            } else if self.no_centaur >= CENTAUR_WAIT {
                let b = self.rng.below(n);
                boxes[b][0] = Npc::Centaur;
                self.no_centaur = 0;
            } else {
                self.no_centaur += 1;
            }
        }
        // More characters, heavier monsters: the boxes come sorted by how
        // many they hold, so sort the monsters the same way.
        let mut shifts: Vec<i32> = (-BOX_SHIFT..=BOX_SHIFT).collect();
        self.rng.shuffle(&mut shifts);
        let mut plans: Vec<(i32, StagePlan)> =
            shifts.into_iter().take(n).map(|s| (s, StagePlan::roll(self.stage, s, &mut self.rng))).collect();
        plans.sort_by(|a, b| a.1.total_hp().total_cmp(&b.1.total_hp()));
        let usual = StagePlan::roll(self.stage, 0, &mut self.rng).total_hp();
        // The busiest spots get the boxes, in no particular order.
        spots.truncate(n);
        self.rng.shuffle(&mut spots);
        self.routes = plans
            .into_iter()
            .zip(boxes)
            .zip(spots)
            .map(|(((shift, plan), npcs), checkpoint)| {
                let k = plan.total_hp() / usual;
                Route { npcs, checkpoint, shift, danger: if k < 0.95 { 1 } else if k <= 1.05 { 2 } else { 3 }, plan }
            })
            .collect();
    }

    /// How many characters each box holds, fewest first, never all the same.
    fn roll_box_sizes(&mut self, n: usize) -> Vec<usize> {
        loop {
            let mut v: Vec<usize> = (0..n)
                .map(|_| {
                    let r = self.rng.below(100);
                    if r < BOX_NPC_PCT[0] {
                        1
                    } else if r < BOX_NPC_PCT[0] + BOX_NPC_PCT[1] {
                        2
                    } else {
                        3
                    }
                })
                .collect();
            v.sort();
            if v[0] != v[n - 1] {
                return v;
            }
        }
    }

    /// Deals characters into the boxes: everyone once before anyone twice,
    /// and nobody twice in the same box.
    fn deal_npcs(&mut self, pool: &[Npc], sizes: &[usize]) -> Vec<Vec<Npc>> {
        let mut bag: Vec<Npc> = Vec::new();
        sizes
            .iter()
            .map(|&k| {
                let mut b: Vec<Npc> = Vec::new();
                while b.len() < k {
                    match bag.iter().position(|x| !b.contains(x)) {
                        Some(i) => b.push(bag.remove(i)),
                        None => {
                            let mut more = pool.to_vec();
                            self.rng.shuffle(&mut more);
                            bag.extend(more);
                        }
                    }
                }
                b
            })
            .collect()
    }

    fn show_stops(&mut self) {
        self.phase = Phase::Stops;
    }

    pub fn take_route(&mut self, i: usize) {
        if self.phase != Phase::Stops || i >= self.routes.len() {
            return;
        }
        let r = self.routes[i].clone();
        self.plan = r.plan.clone();
        self.route_plan = r.plan;
        self.route_shift = r.shift;
        self.visits = r.npcs.iter().map(|&n| self.meet(n)).collect();
        self.at = 0;
        self.visits[0].seen = true;
        self.phase = Phase::Visit;
    }

    /// Rolls what a character has to offer.
    fn meet(&mut self, npc: Npc) -> Visit {
        let last = self.last_stage();
        let cards = |v: Vec<CardKind>| v.into_iter().map(|k| Some(Ware::Card(k))).collect::<Vec<_>>();
        let mut visit = Visit { npc, seen: false, wares: Vec::new(), pacts: Vec::new() };
        match npc {
            Npc::Trainer => {
                visit.wares = cards(stock(TRAINER_CARDS, SHOP_SHOWS, |_| true, &mut self.rng));
            }
            Npc::Mage => {
                visit.wares = cards(stock(MAGE_CARDS, SHOP_SHOWS, |_| true, &mut self.rng));
            }
            Npc::Dealer => {
                // An artifact is never sold twice. When too few are left, hero
                // and spell cards take the empty places.
                let new: Vec<Artifact> = COMMON.iter().copied().filter(|a| !self.artifacts.contains(a)).collect();
                let new = stock(&new, SHOP_SHOWS.min(new.len()), |_| true, &mut self.rng);
                let rest = SHOP_SHOWS - new.len();
                visit.wares = new.into_iter().map(|a| Some(Ware::Artifact(a))).collect();
                visit.wares.extend(cards(stock(&[TRAINER_CARDS, MAGE_CARDS].concat(), rest, |_| true, &mut self.rng)));
            }
            Npc::Witch => {
                let mut curses = Curse::ALL.to_vec();
                self.rng.shuffle(&mut curses);
                let mut rewards = [PactReward::Crystals, PactReward::Artifacts, PactReward::GreatRunes];
                self.rng.shuffle(&mut rewards);
                visit.pacts = (0..3)
                    .map(|i| Pact {
                        curse: curses[i],
                        // After the last stage only crystals still count.
                        reward: if last { PactReward::Crystals } else { rewards[i] },
                    })
                    .collect();
            }
            Npc::Centaur => {
                let fits = |k: &CardKind| self.deck.iter().any(|c| c.kind == k.base_form());
                visit.wares = cards(stock(CENTAUR_CARDS, SHOP_SHOWS, fits, &mut self.rng));
            }
            Npc::OldLady | Npc::Maiden => {}
        }
        visit
    }

    pub fn visit(&self) -> Option<&Visit> {
        self.visits.get(self.at)
    }

    /// Walk to another character of this path, back and forth as you like.
    pub fn go_to(&mut self, i: usize) {
        if self.phase == Phase::Visit && i < self.visits.len() {
            self.at = i;
            self.visits[i].seen = true;
        }
    }

    /// The next character you haven't been to, if any.
    pub fn next_visit(&self) -> Option<usize> {
        self.visits.iter().position(|v| !v.seen)
    }

    // -------------------------------------------------------- the characters

    pub fn buy(&mut self, i: usize) -> bool {
        let Some(v) = self.visits.get_mut(self.at) else { return false };
        let Some(Some(w)) = v.wares.get(i).copied() else { return false };
        if self.crystals < w.price() {
            return false;
        }
        v.wares[i] = None;
        self.crystals -= w.price();
        match w {
            Ware::Card(k) => self.deck.push(Card::new(k)),
            Ware::Artifact(a) => self.artifacts.push(a),
        }
        true
    }

    fn visiting(&self, npc: Npc) -> bool {
        self.visit().map(|v| v.npc == npc).unwrap_or(false)
    }

    pub fn remove_price(&self) -> i32 {
        REMOVE_PRICE + REMOVE_STEP * self.removals
    }

    /// The old lady: takes a spell out of the deck for the rest of the run.
    pub fn remove_spell(&mut self, d: usize) -> bool {
        let price = self.remove_price();
        if !self.visiting(Npc::OldLady) || self.crystals < price || d >= self.deck.len() || !self.deck[d].kind.is_spell() {
            return false;
        }
        self.crystals -= price;
        self.removals += 1;
        self.deck.remove(d);
        true
    }

    /// The witch: Some(i) seals a pact for the next stage, None backs out.
    pub fn seal_pact(&mut self, i: Option<usize>) {
        if !self.visiting(Npc::Witch) {
            return;
        }
        let new = i.and_then(|i| self.visit().and_then(|v| v.pacts.get(i).copied()));
        self.pact = new;
        self.plan = if new.map(|p| p.curse) == Some(Curse::Swarm) {
            StagePlan::roll(self.stage, self.route_shift + SWARM_SHIFT, &mut self.rng)
        } else {
            self.route_plan.clone()
        };
    }

    pub fn leave_visit(&mut self) {
        if self.phase == Phase::Visit {
            self.start_stage();
        }
    }
}
