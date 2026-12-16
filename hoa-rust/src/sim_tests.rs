//! Headless checks: a simple bot plays stages so we can see the difficulty
//! curve without a browser. Run with `cargo test -- --nocapture`.

use crate::battle::{Battle, Outcome};
use crate::data::*;
use macroquad::prelude::vec2;

fn bot_turn(b: &mut Battle) {
    b.start();
    // Around the Summoner's ring at (171, 120).
    let spots = [
        vec2(171.0, 165.0), vec2(215.0, 125.0), vec2(130.0, 140.0), vec2(215.0, 175.0),
        vec2(171.0, 205.0), vec2(255.0, 140.0), vec2(125.0, 200.0), vec2(255.0, 195.0),
    ];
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
                // Cast on the biggest cluster of slimes.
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
                let hurt = b.units.iter().find(|u| u.max_hp - u.hp >= 40.0).map(|u| u.pos);
                hurt.map(|p| b.play_card(i, p).is_ok()).unwrap_or(false)
            }
            _ => {
                use crate::battle::UnitKind::Hero;
                let want = match card.kind { CardKind::EagleEyes => Hero(CardKind::Archer), _ => Hero(CardKind::Warrior) };
                let target = b.units.iter().find(|u| u.kind == want).map(|u| u.pos);
                if b.current_wave() > 0 {
                    target.map(|p| b.play_card(i, p).is_ok()).unwrap_or(false)
                } else {
                    false
                }
            }
        };
        if !played {
            i += 1;
        }
    }
}

fn play_stage(stage: usize, deck: &[Card], seed: u64) -> (Option<Outcome>, f32, i32, f32, usize) {
    let mut b = Battle::new(deck, STAGES[stage], 0, seed);
    let dt = 1.0 / 60.0;
    let mut t = 0.0;
    while b.outcome.is_none() && t < 600.0 {
        if (t * 60.0) as i32 % 30 == 0 {
            bot_turn(&mut b);
        }
        b.update(dt);
        t += dt;
    }
    let shp = b.summoner().map(|u| u.hp).unwrap_or(0.0);
    (b.outcome, t, b.arcana + b.ring_arcana_left(), shp, b.total_enemies)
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
    let mut b = Battle::new(&deck, STAGES[5], 0, 7);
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
    let mut b = Battle::new(&deck, STAGES[0], 0, 5);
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
fn bot_runs() {
    use crate::run::{Offer, Run};
    for seed in 1..=6u64 {
        let mut run = Run::new(seed * 7717);
        loop {
            let b = run.battle.as_mut().unwrap();
            let dt = 1.0 / 60.0;
            let mut t = 0.0;
            while b.outcome.is_none() && t < 900.0 {
                if (t * 60.0) as i32 % 30 == 0 {
                    bot_turn(b);
                }
                b.update(dt);
                t += dt;
            }
            run.finish_stage();
            if run.result.is_some() {
                break;
            }
            // Shop: buy hero cards first, then damage/health runes, reroll once.
            for _pass in 0..2 {
                for i in 0..5 {
                    match run.shop[i].offer {
                        Some(Offer::NewCard(k)) if k.is_hero() || k == CardKind::Thunder => {
                            run.buy_card(i);
                        }
                        Some(Offer::Rune { stat, .. }) if stat != RuneStat::Cost => {
                            if let Some(&d) = run.rune_targets(i).first() {
                                run.apply_rune_from_shop(i, d);
                            }
                        }
                        _ => {}
                    }
                }
                if run.crystals > 150 {
                    run.reroll();
                }
            }
            run.next_stage(false);
        }
        println!(
            "run {seed}: {:?} after {} stages, score {}, deck {}",
            run.result.map(|o| o == Outcome::Won),
            run.stage,
            run.collected,
            run.deck.len()
        );
    }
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
            let b = Battle::new(&d, STAGES[0], 0, seed);
            assert!(b.hand.iter().all(|c| c.kind.is_hero()), "seed {seed}");
            assert_eq!(b.hand.len(), heroes.min(HAND_START));
            assert_eq!(b.hand.len() + b.deck.len(), d.len());
        }
    }
}

#[test]
fn curse_hits_an_area() {
    use crate::battle::{curse_area, Enemy};
    let mk = |id: u32, x: f32, y: f32| Enemy {
        id,
        kind: EnemyKind::Fighter,
        pos: vec2(x, y),
        hp: 100.0,
        max_hp: 100.0,
        cooldown: 0.0,
        res_bonus: 0.0,
        travelled: 0.0,
        target: None,
        flash: 0.0,
        phase: 0.0,
        attacking: false,
    };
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
