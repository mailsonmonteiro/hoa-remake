//! Headless checks: a simple bot plays stages so we can see the difficulty
//! curve without a browser. Run with `cargo test -- --nocapture`.

use crate::battle::{Battle, Outcome};
use crate::data::*;
use crate::progression::*;
use crate::rng::Rng;
use crate::run::{Phase, Run, Visit, Ware};
use crate::map::*;
use crate::stages::{self, StageMap};
use macroquad::prelude::{Vec2, vec2};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

fn plan(stage: usize, seed: u64) -> StagePlan {
    StagePlan::roll(stage, 0, &mut Rng::new(seed))
}

/// How the bot spends Arcana on battle levels (change 13).
#[derive(Clone, Copy, PartialEq, Debug)]
enum Levels {
    Never,
    /// Only the full heal: a unit about to fall, the Summoner too.
    Rescue,
    /// That, and with Arcana to spare the fighter that gains most per Arcana.
    Keen,
}

/// What the bot makes use of. `discard`: change 15.
#[derive(Clone, Copy, Debug)]
struct Skill {
    levels: Levels,
    discard: bool,
    brew: Brew,
    /// The same for the Jester line (change 27).
    jest: Brew,
    /// The shelves it finds (change 28), and what it reaches for first.
    shelf: Shelf,
    pick: Pick,
}

/// `Before`: 4 heroes at the Trainer and 3 things at the others, never two
/// alike, as the shops were before change 28.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Shelf {
    Before,
    Nine,
}

/// What the bot buys first. At Chiron's it always goes by its own list.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Pick {
    /// Whatever its eye falls on.
    Any,
    /// The most useful first, by WORTH.
    Best,
    /// This one first, to measure what it is worth.
    First(Ware),
}

/// Which of a visit's wares were there before change 28.
fn shelf_before(run: &Run, v: &Visit, rng: &mut Rng) -> Vec<usize> {
    let mut all: Vec<usize> = (0..v.wares.len()).filter(|&i| !v.wares[..i].contains(&v.wares[i])).collect();
    rng.shuffle(&mut all);
    match v.npc {
        Npc::Dealer => all.retain(|&i| matches!(v.wares[i], Some(Ware::Artifact(_)))),
        Npc::Centaur => all.sort_by_key(|&i| match v.wares[i] {
            Some(Ware::Card(k)) => !run.deck.iter().any(|c| c.kind == k.base_form()),
            _ => true,
        }),
        _ => {}
    }
    all.truncate(if v.npc == Npc::Trainer { 4 } else { 3 });
    all
}

impl Skill {
    fn view(&self, k: CardKind) -> Brew {
        match k.base_form() {
            CardKind::Alchemist => self.brew,
            CardKind::Jester => self.jest,
            _ => Brew::Any,
        }
    }
    fn loves(&self, k: CardKind) -> bool {
        matches!(self.view(k), Brew::Favor | Brew::Only(_))
    }
    fn bans(&self, k: CardKind) -> bool {
        match self.view(k) {
            Brew::Avoid => true,
            Brew::Only(one) => k.is_evolution() && k != one,
            _ => false,
        }
    }
}

/// What the bot thinks of the Alchemist and its evolutions (change 26).
#[derive(Clone, Copy, PartialEq, Debug)]
enum Brew {
    Avoid,
    /// Like any other fighter.
    Any,
    Favor,
    /// Favor, and only one of the two evolutions.
    Only(CardKind),
}

/// Damage a second as the bot sees it. A flask's puddle counts, for a monster
/// and a half.
fn hurts(k: crate::battle::UnitKind, dmg: f32, delay: f32) -> f32 {
    let per_blow = match k {
        crate::battle::UnitKind::Hero(CardKind::Alchemist) => {
            let extra = dmg - base_hero(CardKind::Alchemist).dmg;
            (dmg + (crate::alchemy::PUDDLE.0 + extra * crate::alchemy::PUDDLE_BONUS) * crate::alchemy::PUDDLE.1) * 1.5
        }
        // The cone often catches two.
        crate::battle::UnitKind::Hero(CardKind::Pirate) => dmg * 1.6,
        _ => dmg,
    };
    per_blow.max(0.0) / (delay + 0.483)
}

const FULL: Skill = Skill { levels: Levels::Keen, discard: true, brew: Brew::Any, jest: Brew::Any, shelf: Shelf::Nine, pick: Pick::Any };

/// Swaps the least useful card while better ones are still in the deck.
fn bot_discard(b: &mut Battle) {
    if !b.can_discard() {
        return;
    }
    // With a Jester out, whatever can't be played now is a weapon.
    let jesters = b.units.iter().any(|u| matches!(u.kind, crate::battle::UnitKind::Hero(k) if k.base_form() == CardKind::Jester));
    if jesters && !b.enemies.is_empty() {
        let spare = |c: &Card| !matches!(c.kind, CardKind::Thunder | CardKind::Cure) && !b.can_afford(c) || c.kind.is_evolution() && b.evolvable(c.kind).next().is_none();
        let throw = |i: &usize| crate::jester::throw_damage(&b.hand[*i]);
        if let Some(i) = (0..b.hand.len()).filter(|&i| spare(&b.hand[i])).max_by(|x, y| throw(x).total_cmp(&throw(y))) {
            b.discard(i);
            return;
        }
    }
    let good = |b: &Battle, c: &Card| c.kind.is_fighter() || b.evolvable(c.kind).next().is_some();
    if b.hand.iter().any(|c| good(b, c)) || !b.deck.iter().any(|c| good(b, c)) {
        return;
    }
    let keep = |c: &Card| match c.kind {
        CardKind::Thunder => 9,
        CardKind::Cure => 4,
        k if k.is_evolution() => 6,
        CardKind::Cleric => 3,
        CardKind::Curse | CardKind::Endurance => 2,
        _ => 1,
    };
    if let Some(i) = (0..b.hand.len()).filter(|&i| keep(&b.hand[i]) < 9).min_by_key(|&i| keep(&b.hand[i])) {
        b.discard(i);
    }
}

fn bot_levels(b: &mut Battle, levels: Levels) {
    if levels == Levels::Never || !b.started {
        return;
    }
    let low = (0..b.units.len())
        .filter(|&i| b.can_upgrade(i) && b.units[i].hp < b.units[i].max_hp * 0.35)
        .max_by_key(|&i| (b.units[i].is_summoner(), b.units[i].max_hp as i32));
    if let Some(i) = low {
        b.upgrade(i);
        return;
    }
    // Heroes and evolutions in the hand come first.
    let waiting = b.hand.iter().any(|c| c.kind.is_fighter() || b.evolvable(c.kind).next().is_some());
    if levels != Levels::Keen || waiting {
        return;
    }
    let gain = |b: &Battle, i: usize| {
        let u = &b.units[i];
        let mut n = u.clone();
        n.level_up();
        let power = |u: &crate::battle::Unit| hurts(u.kind, u.dmg, u.delay) * (0.5 + u.range / 200.0) + u.max_hp / 60.0;
        (power(&n) - power(u)) / u.upgrade_price().unwrap() as f32
    };
    let best = (0..b.units.len())
        .filter(|&i| !b.units[i].is_worker() && b.can_upgrade(i))
        .max_by(|&x, &y| gain(b, x).total_cmp(&gain(b, y)));
    if let Some(i) = best {
        b.upgrade(i);
    }
}

/// Where the bot stands its heroes on a map: close to the Summoner, nearest
/// first to the ways the monsters will come.
fn bot_spots(map: &'static StageMap) -> Rc<Vec<Vec2>> {
    thread_local! {
        static KNOWN: RefCell<HashMap<*const StageMap, Rc<Vec<Vec2>>>> = RefCell::default();
    }
    KNOWN.with(|k| {
        let make = || {
            let grid = map.grid();
            let home = map.wells[0];
            let field = grid.flow_field(home);
            // The last stretch of the walk from each entrance.
            let ways: Vec<Vec<Vec2>> = map.spawns.iter().map(|s| way(&grid, &field, *s).into_iter().filter(|p| p.distance(home) < 190.0).collect()).collect();
            let mut v = Vec::new();
            for r in [45.0f32, 60.0, 85.0, 110.0, 135.0] {
                for a in 0..16 {
                    let a = a as f32 * std::f32::consts::TAU / 16.0;
                    let p = home + vec2(a.cos() * r, a.sin() * r * PERSPECTIVE);
                    if p.y < 20.0 || p.y >= FIELD_H || p.x < 12.0 || p.x > FIELD_W - 12.0 || grid.blocked_at(p) {
                        continue;
                    }
                    let near: f32 = ways.iter().map(|w| w.iter().map(|q| q.distance(p)).fold(190.0, f32::min)).sum::<f32>() / ways.len() as f32;
                    v.push((r * 0.5 + near * 0.7, p));
                }
            }
            v.sort_by(|a, b| a.0.total_cmp(&b.0));
            Rc::new(v.into_iter().map(|x| x.1).collect::<Vec<_>>())
        };
        k.borrow_mut().entry(map).or_insert_with(make).clone()
    })
}

/// The cells a monster walks through from `from`, down a path field.
fn way(grid: &Grid, field: &[f32], from: Vec2) -> Vec<Vec2> {
    let (mut cx, mut cy) = Grid::cell_of(from);
    let mut out = vec![from];
    while field[Grid::idx(cx, cy)] > 0.0 && out.len() < 2000 {
        let next = NEIGHBOURS
            .iter()
            .filter(|(dx, dy)| grid.can_step(cx, cy, *dx, *dy))
            .map(|(dx, dy)| (cx + dx, cy + dy))
            .min_by(|a, b| field[Grid::idx(a.0, a.1)].total_cmp(&field[Grid::idx(b.0, b.1)]));
        let Some(n) = next else { break };
        (cx, cy) = n;
        out.push(Grid::center(cx, cy));
    }
    out
}

/// Plays every card it can afford: best fighters first, close around the
/// Summoner; Thunder on clusters; weapon spells on a fitting hero.
fn bot_turn(b: &mut Battle) {
    use crate::battle::UnitKind::Hero;
    b.start();
    let spots = bot_spots(b.map);
    // Best fighters first; they are the ones worth the Arcana.
    let worth = |c: &Card| {
        let s = c.hero_stats();
        hurts(Hero(c.kind), s.dmg, s.delay) * (0.5 + s.range / 200.0) + s.hp / 60.0
    };
    // An evolution with a hero to play it on comes before anything else.
    let ready: Vec<CardKind> = b.hand.iter().map(|c| c.kind).filter(|k| b.evolvable(*k).next().is_some()).collect();
    let rank = |c: &Card| if ready.contains(&c.kind) { 2 } else { c.kind.is_fighter() as i32 };
    b.hand.sort_by(|a, c| (rank(c), worth(c)).partial_cmp(&(rank(a), worth(a))).unwrap());
    let mut i = 0;
    while i < b.hand.len() {
        let card = b.hand[i].clone();
        if !b.can_afford(&card) {
            i += 1;
            continue;
        }
        let played = match card.kind {
            CardKind::Cleric => b.current_wave() >= 2 && (b.play_card(i, b.rings[1].pos).is_ok() || b.play_card(i, b.rings[2].pos).is_ok()),
            k if k.is_hero() => spots.iter().any(|&s| b.play_card(i, s).is_ok()),
            k if k.is_evolution() => {
                let on = b.evolvable(k).max_by(|&x, &y| b.units[x].dps().total_cmp(&b.units[y].dps())).map(|i| b.units[i].pos);
                on.map(|p| b.play_card(i, p).is_ok()).unwrap_or(false)
            }
            CardKind::Thunder => {
                // Cast on the biggest cluster of monsters.
                let best = b.enemies.iter().map(|e| e.pos).max_by_key(|p| {
                    b.enemies.iter().filter(|o| o.pos.distance(*p) < 100.0).count()
                });
                match best {
                    Some(p) if p.y <= 500.0 && b.enemies.iter().filter(|o| o.pos.distance(p) < 100.0).count() >= 4 => {
                        b.play_card(i, p).is_ok()
                    }
                    _ => false,
                }
            }
            CardKind::Cure => {
                let hurt = b.units.iter().find(|u| u.max_hp - u.hp >= 60.0).map(|u| u.pos);
                hurt.map(|p| b.play_card(i, p).is_ok()).unwrap_or(false)
            }
            k => {
                let base = match k {
                    CardKind::EagleEyes => CardKind::Archer,
                    _ => CardKind::Warrior,
                };
                // After the heroes in hand are out.
                let busy = b.hand.iter().any(|c| c.kind.is_fighter());
                let on = b.units.iter().find(|u| matches!(u.kind, Hero(h) if h.base_form() == base)).map(|u| u.pos);
                !busy && on.map(|p| b.play_card(i, p).is_ok()).unwrap_or(false)
            }
        };
        if !played {
            i += 1;
        }
    }
}

fn play_out(b: &mut Battle, skill: Skill) {
    let dt = 1.0 / 60.0;
    let mut n = 0u32;
    while b.outcome.is_none() && n < 60 * 900 {
        if n % 30 == 0 {
            bot_turn(b);
            bot_levels(b, skill.levels);
            if skill.discard {
                bot_discard(b);
            }
        }
        b.update(dt);
        n += 1;
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Style {
    /// Takes prizes and spends well.
    Sensible,
    /// Never takes or buys anything (the maiden's gifts aside).
    Miser,
    /// Clicks at random.
    Random,
}

/// The Trainer's, the Mage's and the Dealer's goods, the most useful first, as
/// `shop_worth` found them on 2026-12-28 (1,000 runs each).
const WORTH: [Ware; 19] = {
    use Artifact::*;
    use CardKind::*;
    use Ware::{Artifact as A, Card as C};
    [
        C(Warrior), C(CardKind::Alchemist), A(HawkCharm), A(OakShield), A(WarBanner), A(SwiftDeck), A(FullChalice), C(Curse), C(Cleric),
        A(MoneyPouch), A(ThornCrown), C(Thunder), A(WarmHearth), A(DeepWells), C(Archer), C(Jester), A(GraveCoin), A(StormFlask), C(Mage),
    ]
};

fn best_fighter(run: &Run, fits: impl Fn(&Card) -> bool) -> Option<usize> {
    (0..run.deck.len())
        .filter(|&d| fits(&run.deck[d]))
        .max_by_key(|&d| {
            let c = &run.deck[d];
            (c.kind.is_fighter() as i32) * 1000 + c.runes as i32 * 10
        })
}

fn between(run: &mut Run, style: Style, skill: Skill, rng: &mut Rng) {
    match run.phase {
        Phase::Maiden => {
            let i = match style {
                Style::Random => rng.below(2),
                _ => run.maiden_offer.iter().position(|p| *p == SummonerPath::Might).unwrap_or(0),
            };
            run.take_path(i);
        }
        Phase::Prize | Phase::PactPrize => {
            if style == Style::Miser {
                return run.skip_prize();
            }
            let score = |p: &Prize| match p {
                Prize::Card(k) if skill.bans(*k) => 0,
                Prize::Card(k) if skill.loves(*k) => 97,
                Prize::Card(k) if k.is_fighter() => 90,
                Prize::Card(CardKind::Thunder) => 60,
                Prize::Card(CardKind::Cleric) => 40,
                Prize::Card(_) => 30,
                Prize::Rune { tier, stat } => {
                    (if *tier == 2 { 95 } else { 65 }) - if matches!(stat, RuneStat::Cost | RuneStat::Health) { 30 } else { 0 }
                }
                Prize::Artifact(Artifact::WarBanner | Artifact::FullChalice | Artifact::HawkCharm) => 85,
                Prize::Artifact(_) => 62,
            };
            let i = match style {
                Style::Random => rng.below(3),
                _ => (0..run.prizes.len()).max_by_key(|&i| score(&run.prizes[i])).unwrap(),
            };
            run.take_prize(i);
            if let Some((_, stat)) = run.pending_rune {
                let d = best_fighter(run, |c| stat.fits(c.kind)).expect("a rune always fits some hero");
                assert!(run.put_rune(d));
            }
        }
        Phase::BossArtifact => {
            assert_eq!(run.boss_choices().len(), 3);
            run.take_boss_artifact(match style {
                Style::Miser => None,
                Style::Random => [None, Some(0), Some(1), Some(2)][rng.below(4)],
                Style::Sensible => Some(if run.stage == 3 { 1 } else { 0 }),
            });
        }
        Phase::Stops => {
            assert!((2..=3).contains(&run.routes.len()));
            let rich = run.crystals;
            let score = |r: &crate::run::Route| {
                r.npcs
                    .iter()
                    .map(|n| match n {
                        Npc::Centaur if rich >= EVOLVE_PRICE => 100,
                        Npc::Trainer if rich >= 120 => 50,
                        Npc::Dealer if rich >= 120 => 45,
                        Npc::Mage => 20,
                        Npc::OldLady => 10,
                        _ => 5,
                    })
                    .sum::<i32>()
                    - r.danger as i32 * 20
            };
            let i = match style {
                Style::Random => rng.below(run.routes.len()),
                _ => (0..run.routes.len()).max_by_key(|&i| score(&run.routes[i])).unwrap(),
            };
            run.take_route(i);
        }
        Phase::Visit => {
            // The centaur first: evolutions are worth the most.
            let mut order: Vec<usize> = (0..run.visits.len()).collect();
            if style == Style::Sensible {
                order.sort_by_key(|&i| run.visits[i].npc != Npc::Centaur);
            }
            for i in order {
                run.go_to(i);
                let v = run.visit().cloned().unwrap();
                if style != Style::Miser {
                    let mut wares: Vec<usize> = match skill.shelf {
                        Shelf::Nine => (0..v.wares.len()).collect(),
                        Shelf::Before => shelf_before(run, &v, rng),
                    };
                    rng.shuffle(&mut wares);
                    match skill.pick {
                        Pick::Any => {}
                        Pick::Best => wares.sort_by_key(|&i| WORTH.iter().position(|w| Some(*w) == v.wares[i]).unwrap_or(99)),
                        Pick::First(w) => wares.sort_by_key(|&i| v.wares[i] != Some(w)),
                    }
                    if v.npc == Npc::Centaur && style == Style::Sensible {
                        // The Barbarian hits hardest.
                        use CardKind::*;
                        let order = [Barbarian, Necromancer, FireMage, Pirate, Outlaw, Druid, Hunter];
                        let rank = |i: &usize| match v.wares[*i] {
                            Some(Ware::Card(k)) if skill.loves(k) => 0,
                            Some(Ware::Card(k)) => 1 + order.iter().position(|o| *o == k).unwrap_or(9),
                            _ => 99,
                        };
                        wares.sort_by_key(rank);
                    }
                    if v.npc == Npc::Trainer {
                        wares.sort_by_key(|&i| !matches!(v.wares[i], Some(Ware::Card(k)) if skill.loves(k)));
                    }
                    for i in wares {
                        let have = |k: CardKind| run.deck.iter().filter(|c| c.kind == k).count();
                        let good = match v.wares[i] {
                            Some(Ware::Card(k)) if skill.bans(k) => false,
                            // No more evolutions than heroes to play them on.
                            Some(Ware::Card(k)) if k.is_evolution() => {
                                k.base_form().evolutions().iter().map(|e| have(*e)).sum::<usize>() < have(k.base_form())
                            }
                            Some(Ware::Card(k)) => k.is_fighter() || k == CardKind::Thunder || k == CardKind::Curse,
                            _ => true,
                        };
                        if good || style == Style::Random {
                            run.buy(i);
                        }
                    }
                    if v.npc == Npc::OldLady {
                        if let Some(d) = run.deck.iter().position(|c| matches!(c.kind, CardKind::EagleEyes | CardKind::Endurance)) {
                            run.remove_spell(d);
                        }
                    }
                    if v.npc == Npc::Witch && style == Style::Random {
                        run.seal_pact(Some(rng.below(3)));
                    }
                }
            }
            assert_eq!(run.next_visit(), None);
            run.leave_visit();
        }
        Phase::Battle | Phase::Over => unreachable!(),
    }
}

/// Plays a whole run. Returns it with the stage it ended on.
fn bot_run(seed: u64, style: Style, skill: Skill) -> Run {
    bot_plays(Run::new(seed), style, skill)
}

fn bot_plays(mut run: Run, style: Style, skill: Skill) -> Run {
    let seed = run.seed;
    let mut rng = Rng::new(seed ^ 0xB07);
    let mut guard = 0;
    while run.result.is_none() {
        guard += 1;
        assert!(guard < 200, "the run never ends");
        if run.phase == Phase::Battle {
            play_out(run.battle.as_mut().unwrap(), skill);
            if run.battle.as_ref().unwrap().outcome.is_none() {
                let b = run.battle.as_ref().unwrap();
                for u in &b.units {
                    println!("  unit {:?} {:?} hp {:.0} regen {}", u.kind, u.pos, u.hp, u.regen);
                }
                for e in &b.enemies {
                    println!("  monster {:?} {:?} hp {:.0} attacking {} target {:?}", e.kind, e.pos, e.hp, e.attacking, e.target);
                }
                panic!("seed {seed}: stage {} never ends", run.stage + 1);
            }
            run.finish_stage();
        } else {
            between(&mut run, style, skill, &mut rng);
        }
    }
    run
}

fn bot_table(style: Style, skill: Skill, n: u64) -> (usize, Vec<usize>) {
    let hs: Vec<_> = (0..4u64)
        .map(|t| {
            std::thread::spawn(move || {
                (0..n / 4)
                    .map(|i| {
                        let r = bot_run((i * 4 + t + 1) * 7717, style, skill);
                        (r.stage, r.collected, r.deck.len(), r.artifacts.len(), r.crystals)
                    })
                    .collect::<Vec<_>>()
            })
        })
        .collect();
    let all: Vec<_> = hs.into_iter().flat_map(|h| h.join().unwrap()).collect();
    let mut fell = vec![0usize; STAGES.len() + 1];
    for r in &all {
        fell[r.0] += 1;
    }
    let wins = fell[STAGES.len()];
    let avg = |f: &dyn Fn(&(usize, i32, usize, usize, i32)) -> f32| all.iter().map(f).sum::<f32>() / all.len() as f32;
    println!(
        "{style:?} {skill:?}: {wins}/{} wins. Lost on stage 1..9: {:?}. Average stages cleared {:.1}, score {:.0}, deck {:.0}, artifacts {:.1}, unspent {:.0}",
        all.len(),
        &fell[..STAGES.len()],
        avg(&|r| r.0 as f32),
        avg(&|r| r.1 as f32),
        avg(&|r| r.2 as f32),
        avg(&|r| r.3 as f32),
        avg(&|r| r.4 as f32),
    );
    (wins, fell)
}

#[test]
fn bot_runs() {
    let (wins, _) = bot_table(Style::Sensible, FULL, 200);
    assert!((30..=150).contains(&wins), "a sensible bot should win some runs and lose some: {wins}/200");
    let (lucky, _) = bot_table(Style::Random, FULL, 80);
    let (miser, _) = bot_table(Style::Miser, FULL, 40);
    // Out of 100 runs each. A careful bot wins twice as often as a random one.
    let (wins, lucky, miser) = (wins / 2, lucky * 100 / 80, miser * 100 / 40);
    assert!(lucky < 34 && lucky + 15 < wins && miser < 10, "choices should matter: careful {wins}%, random {lucky}%, miser {miser}%");
}

/// The bot plays runs on the original map, but with one other land for the
/// three stages it's made for, so each can be compared with the original. `HOA_RUNS=400 cargo test --release -- --ignored
/// --nocapture lands_compared`; HOA_LAND=id,id picks some.
#[test]
#[ignore]
fn lands_compared() {
    let n: u64 = std::env::var("HOA_RUNS").ok().and_then(|v| v.parse().ok()).unwrap_or(400);
    let only = std::env::var("HOA_LAND").unwrap_or_default();
    // Every run on the original, and runs as the game deals them.
    let row = |name: &str, lands: &(dyn Fn(u64) -> Vec<&'static StageMap> + Sync), from: usize| -> [usize; 10] {
        let mut fell = [0usize; 10];
        std::thread::scope(|s| {
            let hs: Vec<_> = (0..4u64)
                .map(|t| {
                    s.spawn(move || {
                        let mut fell = [0usize; 10];
                        for i in 0..n / 4 {
                            let seed = (i * 4 + t + 1) * 7717;
                            fell[bot_plays(Run::on(seed, lands(seed)), Style::Sensible, FULL).stage] += 1;
                        }
                        fell
                    })
                })
                .collect();
            for h in hs {
                h.join().unwrap().iter().zip(fell.iter_mut()).for_each(|(a, b)| *b += a);
            }
        });
        let all: usize = fell.iter().sum();
        let came: usize = fell[from..].iter().sum();
        let lost: usize = fell[from..from + 3].iter().sum();
        print!(
            "{name:15} wins {:4.1}%  lost on stages {} to {}: {:4.1}%  all losses {:?}",
            fell[9] as f32 * 100.0 / all as f32,
            from + 1,
            from + 3,
            lost as f32 * 100.0 / came.max(1) as f32,
            &fell[..9]
        );
        fell
    };
    if only.is_empty() {
        for from in [0, 3, 6] {
            row("original map", &|_| vec![stages::first(); 9], from);
            println!();
        }
        row("as dealt", &|seed| stages::pick_for_run(seed, 9), 0);
        println!();
    }
    for map in stages::all().iter().filter(|m| only.is_empty() || only.split(',').any(|o| o == m.id)) {
        let from = map.theme as usize * 3;
        let mut lands = vec![stages::first(); 9];
        lands[from..from + 3].fill(map);
        row(&map.id, &|_| lands.clone(), from);
        let grid = map.grid();
        let field = grid.flow_field(map.wells[0]);
        let mut walks: Vec<f32> = map.spawns.iter().map(|p| { let (x, y) = Grid::cell_of(*p); field[Grid::idx(x, y)] * CELL }).collect();
        walks.sort_by(f32::total_cmp);
        println!(
            "  room {}, walks {:.0} to {:.0} px, average {:.0}",
            map.room(),
            walks[0],
            walks[walks.len() - 1],
            walks.iter().sum::<f32>() / walks.len() as f32
        );
    }
}

/// How much battle levels and discarding move the careful bot.
/// `HOA_RUNS=2000 cargo test --release -- --ignored --nocapture levels_and_discards`
#[test]
#[ignore]
fn levels_and_discards_compared() {
    let n = std::env::var("HOA_RUNS").ok().and_then(|v| v.parse().ok()).unwrap_or(400);
    for (levels, discard) in
        [(Levels::Never, false), (Levels::Never, true), (Levels::Rescue, false), (Levels::Keen, false), (Levels::Keen, true)]
    {
        bot_table(Style::Sensible, Skill { levels, discard, ..FULL }, n);
    }
}

#[test]
fn a_run_follows_the_agreed_order() {
    assert_eq!(STAGES.len(), 9);
    assert_eq!((0..9).filter(|&s| boss_of(s).is_some()).collect::<Vec<_>>(), vec![2, 5, 8]);
    for seed in 1..=30u64 {
        let mut run = Run::new(seed * 131);
        let mut rng = Rng::new(seed);
        let mut dry = 0;
        assert_eq!(run.phase, Phase::Maiden, "the maiden comes before stage 1");
        between(&mut run, Style::Random, FULL, &mut rng);
        for stage in 1..=9 {
            assert_eq!(run.phase, Phase::Battle);
            let b = run.battle.as_mut().unwrap();
            assert_eq!(b.boss_waiting.is_some(), [3, 6, 9].contains(&stage));
            b.outcome = Some(Outcome::Won);
            run.crystals = 1000;
            // The boxes are rolled before the prize, so look at the deck now.
            let can = run.deck.iter().any(|c| c.kind.is_fighter());
            run.finish_stage();
            assert_eq!(run.summary.interest, interest_cap(&run.artifacts));
            if stage == 9 {
                assert_eq!(run.result, Some(Outcome::Won));
                break;
            }
            assert_eq!(run.prizes.len(), 3);
            let mut seen = Vec::new();
            while run.phase != Phase::Battle {
                seen.push(run.phase);
                if run.phase == Phase::Stops {
                    let npcs: Vec<Npc> = run.routes.iter().flat_map(|r| r.npcs.clone()).collect();
                    assert!(!npcs.contains(&Npc::Maiden), "she's never on a box");
                    let sizes: Vec<usize> = run.routes.iter().map(|r| r.npcs.len()).collect();
                    assert!(sizes.iter().all(|k| (1..=3).contains(k)) && sizes.iter().any(|k| *k != sizes[0]));
                    for a in &run.routes {
                        assert!((1..a.npcs.len()).all(|i| !a.npcs[..i].contains(&a.npcs[i])), "nobody twice in a box");
                        // More characters never come with lighter monsters.
                        assert!(run.routes.iter().all(|b| a.npcs.len() <= b.npcs.len() || a.plan.total_hp() >= b.plan.total_hp()));
                    }
                    for i in 0..run.routes.len() {
                        assert!(run.routes[i + 1..].iter().all(|r| r.checkpoint != run.routes[i].checkpoint));
                    }
                    dry = if can && !npcs.contains(&Npc::Centaur) { dry + 1 } else { 0 };
                    assert!(dry <= CENTAUR_WAIT);
                }
                between(&mut run, Style::Random, FULL, &mut rng);
            }
            seen.retain(|p| *p != Phase::PactPrize);
            let want = if [3, 6].contains(&stage) {
                vec![Phase::Prize, Phase::BossArtifact, Phase::Maiden, Phase::Stops, Phase::Visit]
            } else {
                vec![Phase::Prize, Phase::Stops, Phase::Visit]
            };
            assert_eq!(seen, want, "after stage {stage}");
        }
    }
}

#[test]
fn battle_fervor_boosts_only_the_arcana_you_hold() {
    for (held, extra) in [(0, 0), (1, 0), (3, 1), (10, 2), (101, 20), (250, 50)] {
        let mut run = Run::new(5);
        run.take_path(0);
        run.crystals = 100;
        let b = run.battle.as_mut().unwrap();
        b.arcana = held;
        b.rings.iter_mut().for_each(|r| r.arcana = 50);
        b.outcome = Some(Outcome::Won);
        run.finish_stage();
        let s = &run.summary;
        assert_eq!((s.crystallized, s.fervor, s.interest), (held, extra, 20));
        assert_eq!(s.uncollected, 150, "the wells pay 1 for 1");
        assert_eq!((s.total, run.crystals), (held + extra + 170, held + extra + 270));
    }
}

#[test]
fn a_cleric_draws_five_and_never_more_than_the_well_holds() {
    let mut b = Battle::new(&starting_deck(), &plan(0, 3), &Mods::default(), 3);
    let c = b.hand.iter().position(|c| c.kind == CardKind::Cleric).unwrap();
    b.play_card(c, b.rings[1].pos).unwrap();
    // Count only what leaves the Cleric's well.
    b.start();
    for _ in 0..(60 * 5 + 5) {
        b.update(1.0 / 60.0);
    }
    assert_eq!(b.rings[1].arcana, RING_ARCANA - 5);
    b.rings[1].arcana = 3;
    for _ in 0..(60 * 10) {
        b.update(1.0 / 60.0);
    }
    assert_eq!(b.rings[1].arcana, 0);
    assert!(CardKind::Cleric.blurb().contains(&format!("+{CLERIC_DRAW} Arcana")));
}

#[test]
fn a_pact_lasts_one_stage_and_pays_once() {
    let mut run = Run::new(9);
    run.take_path(0);
    run.battle.as_mut().unwrap().outcome = Some(Outcome::Won);
    run.finish_stage();
    run.skip_prize();
    run.routes[0].npcs = vec![Npc::Witch];
    run.take_route(0);
    let before = run.plan.total_hp();
    let pacts = [Curse::Swarm, Curse::DryWells, Curse::HeavyHand].map(|curse| Pact { curse, reward: PactReward::Crystals });
    run.visits[0].pacts = pacts.to_vec();
    run.seal_pact(Some(0));
    run.seal_pact(None);
    assert_eq!(run.plan.total_hp(), before, "backing out gives the box's own monsters back");
    run.seal_pact(Some(1));
    run.leave_visit();
    let b = run.battle.as_mut().unwrap();
    assert_eq!(b.rings[1].arcana, RING_ARCANA / 2);
    b.outcome = Some(Outcome::Won);
    run.finish_stage();
    assert_eq!(run.summary.pact, PACT_CRYSTALS);
    assert!(run.pact.is_none());
    run.skip_prize();
    run.take_route(0);
    run.leave_visit();
    assert_eq!(run.battle.as_ref().unwrap().rings[1].arcana, RING_ARCANA);
}

#[test]
fn artifacts_change_the_battle() {
    let deck = starting_deck();
    let all: Vec<Artifact> =
        COMMON.into_iter().chain(boss_artifacts(EnemyKind::SlimeKing)).chain(boss_artifacts(EnemyKind::SkullLord)).collect();
    let mut b = Battle::new(&deck, &plan(0, 3), &Mods::new(&all, &[SummonerPath::Vigor, SummonerPath::Might], None), 3);
    assert_eq!(b.arcana, STARTING_ARCANA + 30);
    assert_eq!(b.rings[1].arcana, RING_ARCANA + 60);
    assert_eq!((b.units[0].max_hp, b.units[0].dmg, b.units[0].range), (300.0, 10.0, 100.0));
    let w = b.hand.iter().position(|c| c.kind == CardKind::Warrior).unwrap();
    b.play_card(w, vec2(171.0, 170.0)).unwrap();
    assert_eq!(b.arcana, STARTING_ARCANA + 30, "the first hero is free");
    let u = &b.units[1];
    assert_eq!((u.max_hp, u.dmg, u.range), (210.0, 12.0, 90.0));
    assert!((u.delay - 0.36).abs() < 1e-4);
    // Phylactery: the first death of the Summoner doesn't count.
    b.start();
    b.units[0].hp = -5.0;
    b.update(1.0 / 60.0);
    assert_eq!(b.outcome, None);
    assert_eq!(b.units[0].hp.round(), 150.0);
    b.units[0].hp = -5.0;
    b.update(1.0 / 60.0);
    assert_eq!(b.outcome, Some(Outcome::Lost));
}

/// A battle with `card` played at a free spot, and enough Arcana.
fn battle_with(card: Card, mods: &Mods) -> Battle {
    let mut b = Battle::new(&[card], &plan(0, 3), mods, 3);
    b.arcana = 1000;
    b.play_card(0, vec2(171.0, 170.0)).unwrap();
    b
}

#[test]
fn battle_levels_use_the_originals_prices_and_gains() {
    let near = |a: f32, b: f32| assert!((a - b).abs() < 0.01, "{a} is not {b}");
    let mut b = battle_with(Card::new(CardKind::Archer), &Mods::default());
    b.arcana = 180;
    b.units[1].hp = 1.0;
    for (left, hp) in [(150, 84.0), (90, 100.8), (0, 120.96)] {
        assert!(b.upgrade(1));
        assert_eq!(b.arcana, left, "30, then 60, then 90");
        near(b.units[1].max_hp, hp);
        near(b.units[1].hp, hp);
    }
    let u = &b.units[1];
    near(u.dmg, 10.0);
    near(u.range, 140.0 * 1.25f32.powi(3));
    near(u.delay, 1.15 * 0.9325f32.powi(3));
    b.arcana = 1000;
    assert!(!b.upgrade(1), "three levels at most");
    assert_eq!(b.arcana, 1000);
    // The Summoner only gains health, and stops at three too.
    b.units[0].hp = 20.0;
    assert!(b.upgrade(0) && b.upgrade(0) && b.upgrade(0) && !b.upgrade(0));
    near(b.units[0].hp, 200.0 * 1.728);
    near(b.units[0].dmg, SUMMONER.dmg);
    // Not without the Arcana, and a level doesn't change the sacrifice.
    let mut b = battle_with(Card::new(CardKind::Warrior), &Mods::default());
    b.arcana = 29;
    assert!(!b.upgrade(1));
    b.arcana = 30;
    assert!(b.upgrade(1));
    near(b.units[1].dmg, 7.0);
    b.sacrifice(1);
    assert_eq!(b.arcana, SACRIFICE_ARCANA);
}

#[test]
fn an_evolution_card_turns_a_matching_hero() {
    let mut deck = starting_deck();
    deck.push(Card::new(CardKind::Hunter));
    apply_rune(&mut deck[0], 1, RuneStat::Damage);
    let mut b = Battle::new(&deck, &plan(0, 3), &Mods::default(), 3);
    assert!(b.hand.iter().all(|c| c.kind.is_hero()), "never in the opening hand");
    b.arcana = 1000;
    b.hand.push(Card::new(CardKind::Hunter));
    let spot = vec2(171.0, 170.0);
    let h = b.hand.len() - 1;
    assert!(b.play_card(h, spot).unwrap_err().contains("stays in your hand"));
    assert_eq!((b.hand.len(), b.arcana), (h + 1, 1000), "nothing is lost with no Archer out");
    let w = b.hand.iter().position(|c| c.kind == CardKind::Warrior).unwrap();
    b.play_card(w, vec2(230.0, 170.0)).unwrap();
    let a = b.hand.iter().position(|c| c.kind == CardKind::Archer).unwrap();
    b.play_card(a, spot).unwrap();
    let h = b.hand.iter().position(|c| c.kind == CardKind::Hunter).unwrap();
    assert!(b.play_card(h, vec2(230.0, 170.0)).is_err(), "not on a Warrior");
    let before = b.arcana;
    b.units[2].hp = 3.0;
    b.play_card(h, spot).unwrap();
    assert_eq!(b.arcana, before - EVOLVE_ARCANA);
    let u = &b.units[2];
    assert_eq!(u.kind, crate::battle::UnitKind::Hero(CardKind::Hunter));
    assert_eq!((u.dmg, u.hp, u.max_hp, u.range), (13.0, 85.0, 85.0, 225.0), "its rune counts, and it heals");
    assert!(!b.hand.iter().any(|c| c.kind == CardKind::Hunter));
    // The next stage starts from the deck: an Archer again, and the card is back.
    let b = Battle::new(&deck, &plan(1, 3), &Mods::default(), 4);
    assert!(b.hand.iter().any(|c| c.kind == CardKind::Archer));
    assert!(b.deck.iter().any(|c| c.kind == CardKind::Hunter));
}

#[test]
fn evolving_never_makes_a_hero_weaker() {
    use CardKind::*;
    let horn = Mods::new(&[Artifact::WarHorn, Artifact::WarBanner], &[], None);
    for (base, to) in [Archer, Warrior, Mage, Alchemist, Jester].iter().flat_map(|b| b.evolutions().iter().map(|e| (*b, *e))) {
        for level in 0..=UPGRADE_MAX {
            for (dmg, speed, range, hp) in [(0, 0, 0, 0), (12, 0, 0, 0), (0, 3, 0, 0), (20, 2, 6, 6), (1, 1, 1, 1)] {
                for spells in [vec![], vec![Endurance, Curse, EagleEyes], vec![EagleEyes; 4], vec![Curse; 3]] {
                    for mods in [&Mods::default(), &horn] {
                        let mut c = Card::new(base);
                        for (n, stat) in [(dmg, RuneStat::Damage), (speed, RuneStat::AttackSpeed), (range, RuneStat::Range), (hp, RuneStat::Health)] {
                            (0..n).for_each(|_| apply_rune(&mut c, 2, stat));
                        }
                        let mut b = battle_with(c, mods);
                        for k in &spells {
                            b.hand.push(Card::new(*k));
                            b.play_card(0, vec2(171.0, 170.0)).unwrap();
                        }
                        (0..level).for_each(|_| b.units[1].level_up());
                        let old = b.units[1].clone();
                        let u = &mut b.units[1];
                        assert!(u.evolve(to));
                        assert!(u.max_hp >= old.max_hp && u.dmg >= old.dmg && u.range >= old.range && u.regen >= old.regen);
                        assert!(u.dps() >= old.dps() * 0.9999, "{base:?} level {level}: {} to {}", old.dps(), u.dps());
                        assert_eq!((u.level, u.curse_stacks, u.hp), (old.level, old.curse_stacks, u.max_hp));
                        assert!(!u.evolve(to), "no second evolution");
                    }
                }
            }
        }
    }
}

#[test]
fn a_level_on_an_evolved_hero_uses_its_own_gains() {
    let mut b = battle_with(Card::new(CardKind::Warrior), &Mods::default());
    b.units[1].evolve(CardKind::Barbarian);
    assert!(b.upgrade(1));
    let u = &b.units[1];
    assert!((u.dmg - 25.0 * 1.135).abs() < 0.01 && u.stun_s == 2.0 && (u.delay - 0.7 * 0.865).abs() < 1e-4);
    let mut b = battle_with(Card::new(CardKind::Archer), &Mods::default());
    assert!(b.upgrade(1));
    b.units[1].evolve(CardKind::Hunter);
    assert!((b.units[1].crit_x - 1.65).abs() < 1e-4, "levels bought before evolving count too");
}

#[test]
fn a_discard_goes_under_the_deck_and_draws_the_top_card() {
    let mut b = Battle::new(&starting_deck(), &plan(0, 3), &Mods::default(), 3);
    let kinds = |v: &[Card]| v.iter().map(|c| c.kind).collect::<Vec<_>>();
    let (hand, deck, arcana, timer) = (kinds(&b.hand), kinds(&b.deck), b.arcana, b.draw_timer);
    assert!(b.discard(1));
    assert_eq!((b.hand.len(), b.deck.len()), (hand.len(), deck.len()));
    assert_eq!(b.hand[1].kind, *deck.last().unwrap());
    assert_eq!(b.deck[0].kind, hand[1], "at the bottom: drawn last");
    assert_eq!((b.arcana, b.draw_timer), (arcana, timer), "free, and the usual draw goes on");
    assert!(!b.discard(0), "not again straight away");
    b.start();
    for _ in 0..(60 * 5 + 2) {
        b.update(1.0 / 60.0);
    }
    assert!(b.discard(0));
    // Every card still comes up, the discarded ones last.
    let mut seen = 0;
    while let Some(c) = b.deck.pop() {
        seen += 1;
        if b.deck.len() == 1 {
            assert_eq!(b.deck[0].kind, *[hand[0]].first().unwrap());
        }
        let _ = c;
    }
    assert_eq!(seen, deck.len());
    // With an empty deck the same card would come straight back.
    b.discard_wait = 0.0;
    assert!(!b.can_discard() && !b.discard(0));
    // A half used Thunder keeps the uses it has left.
    let mut t = Card::new(CardKind::Thunder);
    t.charges = 1;
    b.hand[0] = t;
    b.deck.push(Card::new(CardKind::Cure));
    assert!(b.discard(0));
    assert_eq!((b.deck[0].kind, b.deck[0].charges), (CardKind::Thunder, 1));
}

#[test]
fn chiron_sells_evolution_cards() {
    let mut run = Run::new(4);
    run.take_path(0);
    run.battle.as_mut().unwrap().outcome = Some(Outcome::Won);
    run.finish_stage();
    run.skip_prize();
    run.routes[0].npcs = vec![Npc::Centaur];
    run.take_route(0);
    run.crystals = EVOLVE_PRICE;
    let n = run.deck.len();
    // The starting deck has no Alchemist or Jester, so the other three come
    // first, and once more when all seven are out.
    let shows: Vec<CardKind> = run.visit().unwrap().wares.iter().map(|w| if let Some(Ware::Card(k)) = w { *k } else { panic!() }).collect();
    assert_eq!(shows.len(), SHOP_SHOWS);
    let alien = |k: &CardKind| matches!(k.base_form(), CardKind::Alchemist | CardKind::Jester);
    assert!(shows.iter().all(|k| k.is_evolution()), "{shows:?}");
    assert!(!shows[..3].iter().any(alien) && shows[3..7].iter().all(alien) && !shows[7..].iter().any(alien), "{shows:?}");
    let i = shows.iter().position(|k| *k == CardKind::Barbarian).unwrap();
    assert!(run.buy(i));
    assert_eq!((run.crystals, run.deck.len(), run.deck[n].kind), (0, n + 1, CardKind::Barbarian));
    assert!(!run.buy((i + 1) % 3), "no crystals left");
}

/// Change 28: nine places, every different thing before a second copy, and
/// longer lists fill the shelf by themselves.
#[test]
fn every_shop_has_nine_things() {
    let unlike = |v: &[Option<Ware>]| (0..v.len()).filter(|&i| !v[..i].contains(&v[i])).count();
    for seed in 0..60 {
        for (npc, kinds) in [(Npc::Trainer, TRAINER_CARDS.len()), (Npc::Mage, MAGE_CARDS.len()), (Npc::Centaur, CENTAUR_CARDS.len()), (Npc::Dealer, COMMON.len())] {
            let mut run = Run::new(seed);
            // From no artifacts to all of them.
            run.artifacts = COMMON[..(seed as usize) % (COMMON.len() + 1)].to_vec();
            run.take_path(0);
            run.battle.as_mut().unwrap().outcome = Some(Outcome::Won);
            run.finish_stage();
            run.skip_prize();
            run.routes[0].npcs = vec![npc];
            run.take_route(0);
            let wares = run.visit().unwrap().wares.clone();
            assert!(npc.is_shop() && wares.len() == SHOP_SHOWS, "{npc:?}: {wares:?}");
            assert_eq!(unlike(&wares), kinds.min(SHOP_SHOWS), "{npc:?}: {wares:?}");
            if npc == Npc::Dealer {
                let old = run.artifacts.clone();
                let sold = wares.iter().filter(|w| matches!(w, Some(Ware::Artifact(a)) if !old.contains(a))).count();
                assert_eq!(sold, (COMMON.len() - old.len()).min(SHOP_SHOWS), "artifacts before cards, none you own");
            }
        }
    }
    // A long list, as the spells will be: nine different ones, others next time.
    let (long, mut rng): (Vec<u32>, _) = ((0..40).collect(), Rng::new(3));
    let mut seen = std::collections::HashSet::new();
    for _ in 0..60 {
        let mut v = stock(&long, SHOP_SHOWS, |n| *n >= 38, &mut rng);
        assert!(v[..2] == [38, 39] && v.len() == SHOP_SHOWS, "wanted ones always come, and first");
        seen.extend(v.iter().copied());
        v.dedup();
        assert_eq!(v.len(), SHOP_SHOWS);
    }
    assert_eq!(seen.len(), long.len(), "everything comes up");
}

/// What it is worth to buy one thing before all others.
/// `HOA_RUNS=1000 cargo test --release -- --ignored --nocapture shop_worth`
#[test]
#[ignore]
fn shop_worth() {
    let n = std::env::var("HOA_RUNS").ok().and_then(|v| v.parse().ok()).unwrap_or(400);
    let one = std::env::var("HOA_WANT").ok();
    let cards = [TRAINER_CARDS, MAGE_CARDS].concat().into_iter().map(Ware::Card);
    for w in cards.chain(COMMON.into_iter().map(Ware::Artifact)) {
        if one.as_deref().is_none_or(|o| o.split(',').any(|o| o == w.name())) {
            bot_table(Style::Sensible, Skill { pick: Pick::First(w), ..FULL }, n);
        }
    }
}

/// Shops with 3 or 4 offers against shops with 9 (change 28), for a bot that
/// buys whatever and one that buys the best first. `HOA_SHOP=0` to `3` runs one.
/// `HOA_RUNS=2000 cargo test --release -- --ignored --nocapture shops_compared`
#[test]
#[ignore]
fn shops_compared() {
    let n = std::env::var("HOA_RUNS").ok().and_then(|v| v.parse().ok()).unwrap_or(400);
    let one: Option<usize> = std::env::var("HOA_SHOP").ok().and_then(|v| v.parse().ok());
    for (i, (pick, shelf)) in
        [(Pick::Any, Shelf::Before), (Pick::Any, Shelf::Nine), (Pick::Best, Shelf::Before), (Pick::Best, Shelf::Nine)].into_iter().enumerate()
    {
        if one.is_none_or(|o| o == i) {
            bot_table(Style::Sensible, Skill { shelf, pick, ..FULL }, n);
        }
    }
}

/// How strong the Alchemist line is, against the same bot without it.
/// `HOA_RUNS=2000 cargo test --release -- --ignored --nocapture alchemist_line_compared`
#[test]
#[ignore]
fn alchemist_line_compared() {
    let n = std::env::var("HOA_RUNS").ok().and_then(|v| v.parse().ok()).unwrap_or(400);
    let one = std::env::var("HOA_BREW").ok();
    for (name, brew) in [
        ("avoid", Brew::Avoid),
        ("any", Brew::Any),
        ("favor", Brew::Favor),
        ("druid", Brew::Only(CardKind::Druid)),
        ("necromancer", Brew::Only(CardKind::Necromancer)),
    ] {
        if one.as_deref().is_none_or(|o| o == name) {
            bot_table(Style::Sensible, Skill { brew, ..FULL }, n);
        }
    }
}

/// Runs with the Jester line left out, taken as it comes, and favored (change 27).
/// The Alchemist line is taken as it comes. `HOA_JEST` runs one of them.
/// `HOA_RUNS=2000 cargo test --release -- --ignored --nocapture jester_line_compared`
#[test]
#[ignore]
fn jester_line_compared() {
    let n = std::env::var("HOA_RUNS").ok().and_then(|v| v.parse().ok()).unwrap_or(400);
    let one = std::env::var("HOA_JEST").ok();
    for (name, jest) in [
        ("avoid", Brew::Avoid),
        ("any", Brew::Any),
        ("favor", Brew::Favor),
        ("pirate", Brew::Only(CardKind::Pirate)),
        ("outlaw", Brew::Only(CardKind::Outlaw)),
    ] {
        if one.as_deref().is_none_or(|o| o == name) {
            bot_table(Style::Sensible, Skill { jest, ..FULL }, n);
        }
    }
}

fn play_stage(stage: usize, deck: &[Card], seed: u64) -> (Option<Outcome>, f32, i32, f32, usize) {
    let mut b = Battle::new(deck, &plan(stage, seed), &Mods::default(), seed);
    play_out(&mut b, FULL);
    let shp = b.summoner().map(|u| u.hp).unwrap_or(0.0);
    (b.outcome, b.time, b.arcana + b.ring_arcana_left(), shp, b.total_enemies)
}

#[test]
fn difficulty_curve() {
    let deck = starting_deck();
    for stage in 0..STAGES.len() {
        let mut wins = 0;
        let mut line = String::new();
        for seed in 1..=5 {
            let (o, t, left, shp, n) = play_stage(stage, &deck, seed * 977);
            if o == Some(Outcome::Won) {
                wins += 1;
            }
            line += &format!(" [{:?} {:.0}s left={} hp={:.0} n={}]", o.map(|o| o == Outcome::Won), t, left, shp, n);
        }
        println!("stage {}: {}/5 wins{}", stage + 1, wins, line);
    }
}

#[test]
fn stage_one_is_winnable_by_the_bot() {
    let deck = starting_deck();
    let wins = (1..=5).filter(|s| play_stage(0, &deck, s * 31).0 == Some(Outcome::Won)).count();
    assert!(wins >= 4, "stage 1 won {wins}/5");
}

#[test]
fn doing_nothing_eventually_loses() {
    let deck = starting_deck();
    let mut b = Battle::new(&deck, &plan(5, 7), &Mods::default(), 7);
    b.start();
    for _ in 0..(60 * 400) {
        b.update(1.0 / 60.0);
        if b.outcome.is_some() {
            break;
        }
    }
    assert_eq!(b.outcome, Some(Outcome::Lost));
}

#[test]
fn wave_table_matches_the_file() {
    use crate::waves_table::TIERS;
    let n: usize = TIERS.iter().map(|t| t.len()).sum();
    assert_eq!(n, 212);
    assert!(TIERS[1..].iter().all(|t| !t.is_empty()));
    // Tier 3 waves are Babies only; Demons only show up from tier 39.
    assert!(TIERS[3].iter().all(|w| w.rows.iter().all(|r| r.monster == EnemyKind::Baby)));
    for t in 1..39 {
        assert!(TIERS[t].iter().all(|w| w.rows.iter().all(|r| r.monster != EnemyKind::Demon)), "tier {t}");
    }
}

/// The whole land around: enough of each, and every file in the folder used.
#[test]
fn every_boss_has_its_own_lands() {
    use crate::stages::{Theme, all, pick_for_run};
    let mut files: Vec<String> = std::fs::read_dir("assets/stages")
        .unwrap()
        .filter_map(|f| f.unwrap().file_name().into_string().unwrap().strip_suffix(".json").map(str::to_string))
        .filter(|n| n != "kinds")
        .collect();
    files.sort();
    let mut ids: Vec<String> = all().iter().map(|m| m.id.clone()).collect();
    ids.sort();
    assert_eq!(files, ids, "a stage file is broken, misnamed or not listed in stages.rs");
    for t in Theme::ALL {
        assert!(all().iter().filter(|m| m.theme == t).count() >= 5, "{t:?}");
    }
    for seed in 0..50 {
        let run = pick_for_run(seed, 9);
        let themes: Vec<Theme> = run.iter().map(|m| m.theme).collect();
        assert_eq!(themes, [[Theme::Slime; 3], [Theme::Skull; 3], [Theme::Beholder; 3]].concat());
        assert!((0..9).all(|i| run[..i].iter().all(|m| m.id != run[i].id)), "no land twice in a run");
    }
}

/// Says why, for each file that the game refuses.
#[test]
fn every_stage_file_passes_the_checks() {
    let mut bad = Vec::new();
    for f in std::fs::read_dir("assets/stages").unwrap() {
        let p = f.unwrap().path();
        if p.extension().is_none_or(|e| e != "json") || p.ends_with("kinds.json") {
            continue;
        }
        if let Err(e) = StageMap::parse(&std::fs::read_to_string(&p).unwrap()) {
            bad.push(format!("{}: {e}", p.display()));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn a_broken_stage_is_refused_with_a_reason() {
    let good = std::fs::read_to_string("assets/stages/meadow_ford.json").unwrap();
    assert!(StageMap::parse(&good).is_ok());
    for (from, to, why) in [
        ("\"format\": 1", "\"format\": 2", "format"),
        ("\"theme\": \"slime\"", "\"theme\": \"moon\"", "theme"),
        ("[528, 336]]", "[100, 440]]", "too close"),
        ("[528, 336]]", "[456, 336]]", "blocked spot"),
        ("[528, 336]]", "[528, 336], [300, 300]]", "3 wells"),
        ("gggggggggggggggggggggggggggwwwfgggg", "gggggggggggggggggggggggggggwwwXgggg", "Terrain row 8"),
        // The ford and the open south walled off from the first entrance.
        ("\"blocked\": [", "\"blocked\": [[4, 18, 1, 22], [0, 18, 4, 1],", "no way"),
    ] {
        assert!(good.contains(from), "{from}");
        let e = StageMap::parse(&good.replacen(from, to, 1)).unwrap_err();
        assert!(e.contains(why), "{to}: {e}");
    }
}

/// The original map is still the original: the same walking grid that its 38
/// rectangles made.
#[test]
fn meadow_ford_is_the_original_map() {
    let m = crate::stages::first();
    assert_eq!((m.id.as_str(), m.painted), ("meadow_ford", true));
    assert_eq!(m.spawns.len(), 6);
    let blocked = m.grid().blocked.iter().filter(|b| **b).count();
    assert_eq!(blocked, 536);
}

#[test]
fn starts_frozen_until_start() {
    let deck = starting_deck();
    let mut b = Battle::new(&deck, &plan(0, 5), &Mods::default(), 5);
    for _ in 0..600 {
        b.update(1.0 / 60.0);
    }
    assert_eq!(b.spawned, 0);
    assert_eq!(b.time, 0.0);
    b.start();
    b.update(1.0 / 60.0);
    assert!(b.spawned >= 1, "row 1 should start at once");
}

#[test]
fn opening_hand_is_heroes_only() {
    for seed in 1..=20u64 {
        let mut deck = starting_deck();
        // A bigger deck with more heroes than the hand can hold.
        for k in [CardKind::Archer, CardKind::Warrior, CardKind::Mage] {
            deck.push(Card::new(k));
        }
        for d in [starting_deck(), deck] {
            let heroes = d.iter().filter(|c| c.kind.is_hero()).count();
            let b = Battle::new(&d, &plan(0, seed), &Mods::default(), seed);
            assert!(b.hand.iter().all(|c| c.kind.is_hero()), "seed {seed}");
            assert_eq!(b.hand.len(), heroes.min(HAND_START));
            assert_eq!(b.hand.len() + b.deck.len(), d.len());
        }
    }
}

#[test]
fn curse_hits_an_area() {
    use crate::battle::{curse_area, Enemy};
    let mk = |id: u32, x: f32, y: f32| Enemy::new(id, EnemyKind::Fighter, vec2(x, y), 0.0);
    // Hit monster, one 50 px to the side, one 40 px below (inside: 40/45 < 1),
    // one 70 px to the side (outside), one 50 px below (outside: 50/45 > 1).
    let mut es = vec![mk(1, 300.0, 300.0), mk(2, 350.0, 300.0), mk(3, 300.0, 340.0), mk(4, 370.0, 300.0), mk(5, 300.0, 350.0)];
    let mut fx = Vec::new();
    curse_area(&mut es, &mut fx, vec2(300.0, 300.0), 1);
    let cursed: Vec<u32> = es.iter().filter(|e| e.cursed()).map(|e| e.id).collect();
    assert_eq!(cursed, vec![1, 2, 3]);
    assert_eq!(fx.len(), 1);
    // No Curse card: nothing happens.
    let mut es2 = vec![mk(1, 300.0, 300.0)];
    curse_area(&mut es2, &mut fx, vec2(300.0, 300.0), 0);
    assert!(!es2[0].cursed());
}

/// CHANGE 21: everything that happens in a battle asks for its sound.
#[test]
fn every_battle_event_has_a_sound() {
    use crate::audio::{Sfx, drain};
    drain();
    let mut heard: Vec<Sfx> = Vec::new();
    for seed in 0..40 {
        bot_run(seed, [Style::Sensible, Style::Random][seed as usize % 2], FULL);
        heard.extend(drain().into_iter().map(|(s, _)| s));
    }
    // These belong to the screens (draw.rs, between.rs, main.rs), not the battle.
    let screens = [Sfx::Click, Sfx::CardPick, Sfx::Victory];
    for s in Sfx::ALL {
        assert!(heard.contains(s) != screens.contains(s), "{s:?}");
    }
}

/// CHANGE 21: a sound comes on the very tick of what it belongs to.
#[test]
fn sounds_land_on_the_moment() {
    use crate::audio::{Sfx, drain};
    let mut b = battle_with(Card::new(CardKind::Warrior), &Mods::new(&[], &[], None));
    b.start();
    drain();
    let (mut blows, mut draws) = (0, 0);
    for _ in 0..60 * 60 {
        let wells = b.ring_arcana_left();
        b.update(1.0 / 60.0);
        let now = drain();
        let has = |s: Sfx| now.iter().any(|(x, _)| *x == s);
        assert_eq!(b.ring_arcana_left() < wells, has(Sfx::Arcana));
        // A fresh slash is the frame the blow lands and the damage is dealt.
        let blow = b.effects.iter().any(|e| e.kind == crate::battle::EffectKind::Slash && e.t < 1.5 / 60.0);
        assert_eq!(blow, has(Sfx::SwordHit) || has(Sfx::SummonerCast));
        blows += blow as u32;
        draws += has(Sfx::Arcana) as u32;
        if b.outcome.is_some() {
            break;
        }
    }
    assert!(blows > 3 && draws > 3, "{blows} blows, {draws} draws");
}
