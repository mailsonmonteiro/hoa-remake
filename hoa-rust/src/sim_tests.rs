//! Headless checks: a simple bot plays stages so we can see the difficulty
//! curve without a browser. Run with `cargo test -- --nocapture`.

use crate::battle::{Battle, Outcome};
use crate::data::*;
use crate::progression::*;
use crate::rng::Rng;
use crate::run::{Phase, Run, Ware};
use macroquad::prelude::vec2;

fn plan(stage: usize, seed: u64) -> StagePlan {
    StagePlan::roll(stage, 0, &mut Rng::new(seed))
}

/// Plays every card it can afford: best fighters first, close around the
/// Summoner; Thunder on clusters; weapon spells on a fitting hero.
fn bot_turn(b: &mut Battle) {
    use crate::battle::UnitKind::Hero;
    b.start();
    // Around the Summoner's ring at (171, 120).
    let spots = [
        vec2(171.0, 165.0), vec2(215.0, 125.0), vec2(130.0, 140.0), vec2(215.0, 175.0),
        vec2(171.0, 205.0), vec2(255.0, 140.0), vec2(125.0, 200.0), vec2(255.0, 195.0),
        vec2(210.0, 85.0), vec2(215.0, 220.0), vec2(290.0, 165.0), vec2(250.0, 95.0),
        vec2(170.0, 245.0), vec2(290.0, 125.0),
    ];
    // Best fighters first; they are the ones worth the Arcana.
    let worth = |c: &Card| {
        let s = c.hero_stats();
        s.dmg * if c.kind == CardKind::Hunter { 2.4 } else { 1.0 } / (s.delay + 0.483) * (0.5 + s.range / 200.0) + s.hp / 60.0
    };
    b.hand.sort_by(|a, c| (c.kind.is_fighter(), worth(c)).partial_cmp(&(a.kind.is_fighter(), worth(a))).unwrap());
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

fn play_out(b: &mut Battle) {
    let dt = 1.0 / 60.0;
    let mut n = 0u32;
    while b.outcome.is_none() && n < 60 * 900 {
        if n % 30 == 0 {
            bot_turn(b);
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

fn best_fighter(run: &Run, fits: impl Fn(&Card) -> bool) -> Option<usize> {
    (0..run.deck.len())
        .filter(|&d| fits(&run.deck[d]))
        .max_by_key(|&d| {
            let c = &run.deck[d];
            (c.kind.is_fighter() as i32) * 1000 + (c.kind != c.kind.base_form()) as i32 * 100 + c.runes as i32 * 10
        })
}

fn between(run: &mut Run, style: Style, rng: &mut Rng) {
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
                    for i in 0..v.wares.len() {
                        let good = match v.wares[i] {
                            Some(Ware::Card(k)) => k.is_fighter() || k == CardKind::Thunder || k == CardKind::Curse,
                            _ => true,
                        };
                        if good || style == Style::Random {
                            run.buy(i);
                        }
                    }
                    while v.npc == Npc::Centaur {
                        let Some(d) = best_fighter(run, |c| c.kind.evolution().is_some()) else { break };
                        if !run.evolve(d) {
                            break;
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
fn bot_run(seed: u64, style: Style) -> Run {
    let mut run = Run::new(seed);
    let mut rng = Rng::new(seed ^ 0xB07);
    let mut guard = 0;
    while run.result.is_none() {
        guard += 1;
        assert!(guard < 200, "the run never ends");
        if run.phase == Phase::Battle {
            play_out(run.battle.as_mut().unwrap());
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
            between(&mut run, style, &mut rng);
        }
    }
    run
}

fn bot_table(style: Style, n: u64) -> (usize, Vec<usize>) {
    let hs: Vec<_> = (0..4u64)
        .map(|t| {
            std::thread::spawn(move || {
                (0..n / 4)
                    .map(|i| {
                        let r = bot_run((i * 4 + t + 1) * 7717, style);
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
        "{style:?}: {wins}/{} wins. Lost on stage 1..9: {:?}. Average stages cleared {:.1}, score {:.0}, deck {:.0}, artifacts {:.1}, unspent {:.0}",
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
    let (wins, _) = bot_table(Style::Sensible, 200);
    assert!((30..=150).contains(&wins), "a sensible bot should win some runs and lose some: {wins}/200");
    let (lucky, _) = bot_table(Style::Random, 80);
    let (miser, _) = bot_table(Style::Miser, 40);
    assert!(lucky < 16 && miser < 4, "choices should matter: random {lucky}/80, miser {miser}/40");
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
        between(&mut run, Style::Random, &mut rng);
        for stage in 1..=9 {
            assert_eq!(run.phase, Phase::Battle);
            let b = run.battle.as_mut().unwrap();
            assert_eq!(b.boss_waiting.is_some(), [3, 6, 9].contains(&stage));
            b.outcome = Some(Outcome::Won);
            run.crystals = 1000;
            // The boxes are rolled before the prize, so look at the deck now.
            let can = run.deck.iter().any(|c| c.kind.evolution().is_some());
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
                between(&mut run, Style::Random, &mut rng);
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

#[test]
fn an_evolved_hero_keeps_its_runes() {
    let mut run = Run::new(4);
    run.take_path(0);
    run.battle.as_mut().unwrap().outcome = Some(Outcome::Won);
    run.finish_stage();
    run.skip_prize();
    run.routes[0].npcs = vec![Npc::Centaur];
    run.take_route(0);
    run.crystals = EVOLVE_PRICE;
    let d = run.deck.iter().position(|c| c.kind == CardKind::Archer).unwrap();
    apply_rune(&mut run.deck[d], 1, RuneStat::Damage);
    assert!(run.evolve(d));
    assert_eq!((run.crystals, run.deck[d].kind, run.deck[d].runes), (0, CardKind::Hunter, 1));
    assert_eq!(run.deck[d].hero_stats().dmg, 13.0);
    assert!(!run.evolve(d), "no second evolution");
}

fn play_stage(stage: usize, deck: &[Card], seed: u64) -> (Option<Outcome>, f32, i32, f32, usize) {
    let mut b = Battle::new(deck, &plan(stage, seed), &Mods::default(), seed);
    play_out(&mut b);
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

#[test]
fn every_checkpoint_reaches_every_ring() {
    use crate::map::*;
    let grid = Grid::new(&obstacles());
    for ring in rings() {
        let f = grid.flow_field(ring);
        for p in spawn_points() {
            let (cx, cy) = Grid::cell_of(p);
            assert!(f[Grid::idx(cx, cy)] < INF, "checkpoint {p:?} can't reach ring {ring:?}");
        }
    }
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
