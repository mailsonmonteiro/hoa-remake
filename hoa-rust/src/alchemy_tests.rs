//! Change 26: the Alchemist, the Druid and the Necromancer.

use crate::alchemy::*;
use crate::battle::*;
use crate::data::*;
use crate::map::*;
use crate::progression::*;
use crate::rng::Rng;
use macroquad::prelude::{Vec2, vec2};

const DT: f32 = 1.0 / 60.0;
const SPOT: Vec2 = vec2(171.0, 170.0);

/// A started battle with one hero of this kind and no monsters on the way.
fn field(kind: CardKind, mods: &Mods) -> Battle {
    let base = kind.base_form();
    let plan = StagePlan { rows: Vec::new(), wave_count: 0, boss: None };
    let mut b = Battle::new(&[Card::new(base)], &plan, mods, 3);
    b.arcana = 1000;
    b.play_card(0, SPOT).unwrap();
    if kind != base {
        assert!(b.units[1].evolve(kind));
    }
    b.start();
    b
}

fn put(b: &mut Battle, kind: EnemyKind, pos: Vec2) -> u32 {
    let id = 1000 + b.enemies.len() as u32;
    b.enemies.push(Enemy::new(id, kind, pos, 0.0));
    id
}

fn run(b: &mut Battle, s: f32) {
    for _ in 0..(s / DT).round() as usize {
        b.update(DT);
    }
}

/// Throws one flask by hand at the first monster and lets it land.
fn flask(b: &mut Battle) {
    let (u, e) = (b.units[1].clone(), b.enemies[0].clone());
    b.alchemy.throw(&u, &e);
    let mut n = 0;
    while !b.alchemy.flasks.is_empty() {
        b.update_alchemy(DT);
        n += 1;
        assert!(n < 200, "a flask always lands");
    }
}

#[test]
fn a_flask_splashes_and_leaves_a_puddle() {
    let mut b = field(CardKind::Alchemist, &Mods::default());
    let at = SPOT + vec2(90.0, 0.0);
    put(&mut b, EnemyKind::Fighter, at);
    put(&mut b, EnemyKind::Fighter, at + vec2(35.0, 0.0));
    put(&mut b, EnemyKind::Fighter, at + vec2(0.0, 35.0)); // outside: ranges are flat ellipses
    flask(&mut b);
    let hp = |b: &Battle, i: usize| b.enemies[i].hp;
    assert_eq!((hp(&b, 0), hp(&b, 1), hp(&b, 2)), (96.0, 96.0, 100.0));
    for _ in 0..(5.0 / DT) as usize {
        b.update_alchemy(DT);
    }
    // 4 a second for 4 seconds.
    assert!((hp(&b, 0) - 80.0).abs() < 0.01, "{}", hp(&b, 0));
    assert_eq!(hp(&b, 2), 100.0);
    assert!(b.alchemy.puddles.is_empty());
    // Two puddles hurt twice.
    flask(&mut b);
    flask(&mut b);
    for _ in 0..(5.0 / DT) as usize {
        b.update_alchemy(DT);
    }
    assert!((hp(&b, 0) - 40.0).abs() < 0.01, "{}", hp(&b, 0));
}

#[test]
fn it_throws_by_itself_and_the_flask_follows_its_monster() {
    let mut b = field(CardKind::Alchemist, &Mods::default());
    put(&mut b, EnemyKind::Demon, SPOT + vec2(125.0, 0.0));
    run(&mut b, 1.5);
    assert!(b.enemies[0].hp < 250.0, "the first flask landed on it");
}

#[test]
fn the_puddle_gets_a_quarter_of_extra_damage() {
    let mut card = Card::new(CardKind::Alchemist);
    apply_rune(&mut card, 1, RuneStat::Damage);
    let plan = StagePlan { rows: Vec::new(), wave_count: 0, boss: None };
    let mut b = Battle::new(&[card], &plan, &Mods::default(), 3);
    b.play_card(0, SPOT).unwrap();
    put(&mut b, EnemyKind::Fighter, SPOT + vec2(90.0, 0.0));
    flask(&mut b);
    assert_eq!(b.enemies[0].hp, 91.0, "4 + 5");
    for _ in 0..(5.0 / DT) as usize {
        b.update_alchemy(DT);
    }
    assert!((b.enemies[0].hp - 70.0).abs() < 0.01, "(4 + 5 / 4) a second: {}", b.enemies[0].hp);
}

#[test]
fn each_spell_changes_the_next_three_flasks() {
    let cast = |k: CardKind| {
        let mut b = field(CardKind::Alchemist, &Mods::default());
        b.units[1].max_hp = 500.0;
        b.units[1].hp = 100.0;
        put(&mut b, EnemyKind::Fighter, SPOT + vec2(20.0, 0.0));
        b.hand.push(Card::new(k));
        let on = if k == CardKind::Thunder { b.enemies[0].pos } else { SPOT };
        b.play_card(0, on).unwrap();
        b
    };
    let mut b = cast(CardKind::Thunder);
    for left in [true, true, false] {
        flask(&mut b);
        assert_eq!(b.enemies[0].stun, MIX_STUN);
        assert_eq!(b.alchemy.mix_of(b.units[1].id).is_some(), left);
        b.enemies[0].stun = 0.0;
    }
    flask(&mut b);
    assert_eq!(b.enemies[0].stun, 0.0, "the fourth is plain again");

    let mut b = cast(CardKind::Curse);
    flask(&mut b);
    // One from the flask, one from the Curse card on the Alchemist itself.
    assert_eq!(b.enemies[0].res_bonus, -1.0);

    let mut b = cast(CardKind::Endurance);
    flask(&mut b);
    assert_eq!((b.units[1].guard, b.units[0].guard), (MIX_GUARD, 0.0), "only who stands in it");
    let hp = b.units[1].hp;
    b.enemies[0].pos = SPOT + vec2(12.0, 0.0);
    run(&mut b, 0.1);
    assert_eq!((b.units[1].hp, b.units[1].guard), (hp, MIX_GUARD - 4.0), "the shield takes the blow");

    let mut b = cast(CardKind::EagleEyes);
    flask(&mut b);
    assert!((b.alchemy.puddles[0].reach - 56.0).abs() < 1e-3);

    let mut b = cast(CardKind::Cure);
    let hp = b.units[1].hp;
    flask(&mut b);
    for _ in 0..(5.0 / DT) as usize {
        b.update_alchemy(DT);
    }
    assert!((b.units[1].hp - hp - 32.0).abs() < 0.01, "8 a second for 4 seconds");
}

#[test]
fn roots_hold_a_monster_that_can_still_hit() {
    let mut b = field(CardKind::Druid, &Mods::default());
    put(&mut b, EnemyKind::Fighter, SPOT + vec2(100.0, 0.0));
    b.enemies[0].root = ROOT;
    b.units[1].cooldown = 99.0;
    b.units[1].ally_timer = 99.0;
    let at = b.enemies[0].pos;
    run(&mut b, 1.0);
    assert_eq!(b.enemies[0].pos, at);
    run(&mut b, 0.5);
    assert!(b.enemies[0].pos != at, "free again");
    let mut b = field(CardKind::Druid, &Mods::default());
    b.units[1].ally_timer = 99.0;
    put(&mut b, EnemyKind::Fighter, SPOT + vec2(20.0, 0.0));
    b.enemies[0].root = ROOT;
    run(&mut b, 0.1);
    assert!(b.units[1].hp < 110.0);
    // Its own hit roots, and a boss for half as long.
    for (k, want) in [(EnemyKind::Fighter, ROOT), (EnemyKind::SkullLord, ROOT / 2.0)] {
        let mut b = field(CardKind::Druid, &Mods::default());
        b.units[1].ally_timer = 99.0;
        put(&mut b, k, SPOT + vec2(100.0, 0.0));
        let mut most = 0.0f32;
        for _ in 0..60 {
            b.update(DT);
            most = most.max(b.enemies[0].root);
        }
        assert!((most - want).abs() < 0.03, "{k:?}: {most}");
    }
}

#[test]
fn a_druid_keeps_two_trees_and_monsters_go_for_them() {
    let mut b = field(CardKind::Druid, &Mods::default());
    b.units[1].cooldown = 1e6;
    put(&mut b, EnemyKind::Demon, SPOT + vec2(140.0, 0.0));
    b.enemies[0].hp = 1e9;
    run(&mut b, 0.05);
    let trees = |b: &Battle| b.units.iter().filter(|u| u.kind == UnitKind::Ally(AllyKind::Tree)).count();
    assert_eq!(trees(&b), 1);
    let tree = b.units.last().unwrap().clone();
    assert_eq!(b.enemies[0].target, Some(tree.id), "it stands in the way");
    b.enemies[0].stun = 1e6;
    b.enemies[0].pos = SPOT + vec2(140.0, 0.0);
    run(&mut b, 40.0);
    assert_eq!(trees(&b), 2, "never a third");
    // They can't be levelled, sacrificed or given a spell, and don't block a hero.
    let i = b.units.iter().position(|u| u.is_ally()).unwrap();
    let (n, arcana, at) = (b.units.len(), b.arcana, b.units[i].pos);
    b.sacrifice(i);
    assert!(!b.upgrade(i));
    assert_eq!((b.units.len(), b.arcana), (n, arcana));
    assert!(b.hero_at(at) != Some(i) && b.spell_target(at) != Some(i));
}

#[test]
fn a_druid_refills_a_well_up_to_the_cap() {
    let plan = StagePlan { rows: Vec::new(), wave_count: 0, boss: None };
    let mut b = Battle::new(&[Card::new(CardKind::Alchemist)], &plan, &Mods::default(), 3);
    let well = b.rings[1].pos;
    let spot = [vec2(30.0, 0.0), vec2(-30.0, 0.0), vec2(0.0, 28.0), vec2(0.0, -28.0)]
        .iter()
        .map(|d| well + *d)
        .find(|p| b.hero_spot(&Card::new(CardKind::Alchemist), *p).is_ok())
        .unwrap();
    b.play_card(0, spot).unwrap();
    assert!(b.units[1].evolve(CardKind::Druid));
    b.start();
    // Something far away and stuck, so the stage goes on.
    put(&mut b, EnemyKind::Baby, vec2(20.0, 300.0));
    b.enemies[0].stun = 1e6;
    run(&mut b, 20.0);
    assert_eq!(b.rings[1].arcana, 100, "never above its size");
    b.rings[1].arcana = 0;
    run(&mut b, 10.1);
    assert_eq!(b.rings[1].arcana, 4);
    run(&mut b, 300.0);
    assert_eq!((b.rings[1].arcana, b.alchemy.refilled), (40, 40), "at most 40 a stage");
}

#[test]
fn the_dead_rise_near_a_necromancer() {
    let mut b = field(CardKind::Necromancer, &Mods::default());
    b.units[1].cooldown = 1e6;
    put(&mut b, EnemyKind::Demon, vec2(20.0, 400.0)); // keeps the stage going
    b.enemies[0].stun = 1e6;
    let bones = |b: &Battle| b.units.iter().filter(|u| u.kind == UnitKind::Ally(AllyKind::Skeleton)).count();
    let kill = |b: &mut Battle, k: EnemyKind, at: Vec2| {
        put(b, k, at);
        b.enemies.last_mut().unwrap().hp = -1.0;
        b.cleanup();
    };
    kill(&mut b, EnemyKind::SlimeKing, SPOT + vec2(60.0, 0.0));
    kill(&mut b, EnemyKind::Baby, SPOT + vec2(300.0, 0.0));
    assert_eq!(bones(&b), 0, "not a boss, and not out of reach");
    for i in 0..5 {
        kill(&mut b, EnemyKind::Baby, SPOT + vec2(40.0 + 15.0 * i as f32, 0.0));
    }
    assert_eq!(bones(&b), 3, "three at most");
    // They hit what comes close.
    put(&mut b, EnemyKind::Fighter, SPOT + vec2(70.0, 0.0));
    b.enemies.last_mut().unwrap().stun = 1e6;
    run(&mut b, 0.1);
    assert_eq!(b.enemies.last().unwrap().hp, 100.0 - 3.0 * SKELETON.1);
    run(&mut b, 15.0);
    assert_eq!(bones(&b), 0, "gone after 15 seconds");
    assert!(b.outcome.is_none());
}

#[test]
fn who_sells_what() {
    let mut seen_trainer = std::collections::HashSet::new();
    for seed in 0..40 {
        let mut run = crate::run::Run::new(seed);
        if seed % 2 == 0 {
            run.deck.retain(|c| !matches!(c.kind, CardKind::Archer | CardKind::Warrior));
            run.deck.push(Card::new(CardKind::Alchemist));
        }
        run.take_path(0);
        run.battle.as_mut().unwrap().outcome = Some(Outcome::Won);
        run.finish_stage();
        run.skip_prize();
        run.routes[0].npcs = vec![Npc::Trainer, Npc::Centaur];
        run.take_route(0);
        let cards = |i: usize| -> Vec<CardKind> {
            run.visits[i].wares.iter().map(|w| if let Some(crate::run::Ware::Card(k)) = w { *k } else { panic!() }).collect()
        };
        let (t, c) = (cards(0), cards(1));
        assert_eq!((t.len(), c.len()), (TRAINER_SHOWS, CENTAUR_SHOWS));
        seen_trainer.extend(t.iter().map(|k| k.name()));
        if seed % 2 == 0 {
            // Deck: Mage and Alchemist, so exactly these three fit.
            for k in [CardKind::FireMage, CardKind::Druid, CardKind::Necromancer] {
                assert!(c.contains(&k), "{c:?}");
            }
        }
    }
    assert_eq!(seen_trainer.len(), TRAINER_CARDS.len(), "everyone comes up");
    let mut rng = Rng::new(5);
    assert!((0..200).any(|_| roll_prizes(1, &[], &mut rng).contains(&Prize::Card(CardKind::Alchemist))));
}
