//! Change 27: the Jester, the Pirate and the Outlaw.

use crate::battle::*;
use crate::data::*;
use crate::jester::*;
use crate::progression::*;
use crate::rng::Rng;
use crate::run::*;
use macroquad::prelude::{Vec2, vec2};

const DT: f32 = 1.0 / 60.0;
const SPOT: Vec2 = vec2(171.0, 170.0);

fn field_with(card: Card, to: Option<CardKind>, seed: u64) -> Battle {
    let plan = StagePlan { rows: Vec::new(), wave_count: 0, boss: None };
    let mut b = Battle::new(&[card], &plan, &Mods::default(), seed);
    b.arcana = 1000;
    b.play_card(0, SPOT).unwrap();
    if let Some(k) = to {
        assert!(b.units[1].evolve(k));
    }
    // The Summoner stays out of it.
    b.units[0].dmg = 0.0;
    b.rings.iter_mut().for_each(|r| r.arcana = 0);
    b.start();
    b
}

fn field(kind: CardKind) -> Battle {
    field_with(Card::new(CardKind::Jester), (kind != CardKind::Jester).then_some(kind), 3)
}

/// A monster that stands still and hits nobody.
fn put(b: &mut Battle, kind: EnemyKind, pos: Vec2) {
    let id = 1000 + b.enemies.len() as u32;
    let mut e = Enemy::new(id, kind, pos, 0.0);
    e.stun = 1e6;
    b.enemies.push(e);
}

fn run(b: &mut Battle, s: f32) {
    for _ in 0..(s / DT).round() as usize {
        b.update(DT);
    }
}

/// The damage of each blow on one monster over `s` seconds.
fn blows_on(b: &mut Battle, s: f32) -> Vec<i32> {
    put(b, EnemyKind::Fighter, SPOT + vec2(40.0, 0.0));
    b.enemies[0].max_hp = 1e5;
    b.enemies[0].hp = 1e5;
    let mut out = Vec::new();
    for _ in 0..(s / DT) as usize {
        let old = b.enemies[0].hp;
        b.update(DT);
        if b.enemies[0].hp < old {
            out.push((old - b.enemies[0].hp).round() as i32);
        }
    }
    out
}

#[test]
fn blows_are_random_and_the_seed_repeats_them() {
    let of = |seed| blows_on(&mut field_with(Card::new(CardKind::Jester), None, seed), 900.0);
    let a = of(5);
    assert!(a.len() > 500, "{}", a.len());
    assert_eq!((a.iter().min(), a.iter().max()), (Some(&2), Some(&16)));
    for n in 2..=16 {
        let c = a.iter().filter(|x| **x == n).count() as f32 / a.len() as f32;
        assert!((c - 1.0 / 15.0).abs() < 0.035, "{n} came up {c}");
    }
    assert_eq!(a, of(5));
    assert_ne!(a, of(6));
}

#[test]
fn a_damage_rune_and_a_level_move_both_ends() {
    let mut card = Card::new(CardKind::Jester);
    apply_rune(&mut card, 1, RuneStat::Damage);
    let mut b = field_with(card, None, 3);
    let u = &mut b.units[1];
    assert_eq!(blows(u.dmg, u.spread), (7, 21));
    u.level_up();
    assert_eq!(blows(u.dmg, u.spread), (8, 24));
    assert_eq!(blows(1.0, 7.0), (0, 8), "never under nothing");
    assert_eq!(roll_text(CardKind::Jester, 9.0, JESTER_SPREAD).unwrap(), "2 to 16");
    assert_eq!(roll_text(CardKind::Pirate, 18.0, 0.0), None);
}

#[test]
fn a_discard_is_thrown_at_the_nearest_monster() {
    for (kind, dmg) in [(CardKind::Archer, 25.0), (CardKind::Cure, 10.0), (CardKind::EagleEyes, 5.0), (CardKind::Thunder, 5.0), (CardKind::Hunter, 5.0)] {
        assert_eq!(throw_damage(&Card::new(kind)), dmg, "{kind:?}");
    }
    for who in [CardKind::Jester, CardKind::Pirate, CardKind::Outlaw] {
        let mut b = field(who);
        // Too far for its own weapon, so only the card hurts.
        put(&mut b, EnemyKind::Demon, SPOT + vec2(400.0, 0.0));
        put(&mut b, EnemyKind::Demon, SPOT + vec2(300.0, 0.0));
        // A second Jester, further away: still only one card flies.
        b.hand = vec![Card::new(CardKind::Jester)];
        b.play_card(0, SPOT - vec2(60.0, 0.0)).unwrap();
        b.hand = vec![Card::new(CardKind::Archer)];
        b.deck = vec![Card::new(CardKind::Cure), Card::new(CardKind::Thunder)];
        assert!(b.discard(0));
        assert_eq!(b.projectiles.len(), 1);
        assert_eq!((b.hand[0].kind, b.deck[0].kind), (CardKind::Thunder, CardKind::Archer), "it still goes under the deck");
        assert!(!b.can_discard(), "the wait stays");
        run(&mut b, 1.0);
        let full = EnemyKind::Demon.stats().hp;
        assert_eq!(b.enemies[0].hp, full);
        assert!((full - b.enemies[1].hp - 25.0 * (1.0 - EnemyKind::Demon.stats().res)).abs() < 0.01, "{}", b.enemies[1].hp);
    }
    // No Jester, or nobody to throw at: a discard is only a discard.
    let mut b = field(CardKind::Jester);
    b.hand = vec![Card::new(CardKind::Archer)];
    b.deck = vec![Card::new(CardKind::Cure)];
    assert!(b.discard(0) && b.projectiles.is_empty());
}

#[test]
fn the_pirate_hits_a_cone() {
    let mut b = field(CardKind::Pirate);
    let hit = [vec2(100.0, 0.0), vec2(60.0, 15.0), vec2(120.0, -30.0)];
    let missed = [vec2(150.0, 0.0), vec2(40.0, 40.0), vec2(-40.0, 0.0), vec2(60.0, -40.0)];
    for d in hit.iter().chain(&missed) {
        put(&mut b, EnemyKind::Fighter, SPOT + *d);
    }
    b.units[1].target = Some(1000);
    run(&mut b, 0.4);
    for (i, e) in b.enemies.iter().enumerate() {
        assert_eq!(e.hp < e.max_hp, i < hit.len(), "monster {i} has {}", e.hp);
    }
    // The angle is measured on the flattened ground, so up and sideways are as wide.
    assert!(in_cone(Vec2::ZERO, vec2(0.0, 50.0), vec2(20.0, 40.0), 140.0));
    assert!(!in_cone(Vec2::ZERO, vec2(0.0, 50.0), vec2(30.0, 40.0), 140.0));
}

#[test]
fn pirates_are_paid_for_kills_up_to_a_cap() {
    let mut b = field(CardKind::Pirate);
    b.hand = vec![Card::new(CardKind::Jester)];
    b.play_card(0, SPOT + vec2(0.0, 40.0)).unwrap();
    assert!(b.units[2].evolve(CardKind::Pirate));
    for want in [5, 10, 15, 20, 25, 25, 25] {
        for i in 0..5 {
            // With nobody left the stage counts as won.
            b.outcome = None;
            put(&mut b, EnemyKind::Baby, SPOT + vec2(60.0 + 4.0 * i as f32, 20.0));
        }
        b.enemies.iter_mut().for_each(|e| e.hp = 1.0);
        run(&mut b, 5.0);
        assert!(b.enemies.is_empty());
        assert_eq!(b.plunder, want);
    }
    // A monster someone else kills pays nothing.
    let mut b = field(CardKind::Jester);
    put(&mut b, EnemyKind::Baby, SPOT + vec2(40.0, 0.0));
    b.enemies[0].hp = 1.0;
    run(&mut b, 2.0);
    assert!(b.enemies.is_empty() && b.plunder == 0);
}

#[test]
fn the_loot_is_paid_when_the_stage_is_cleared() {
    let mut run = Run::new(4);
    run.take_path(0);
    let b = run.battle.as_mut().unwrap();
    b.plunder = 17;
    b.outcome = Some(Outcome::Won);
    run.finish_stage();
    let s = &run.summary;
    assert_eq!(s.plunder, 17);
    assert_eq!(s.total, s.interest + s.crystallized + s.fervor + s.uncollected + s.pact + 17);
    assert_eq!(run.collected, s.total);
}

#[test]
fn outlaws_steal_once_from_each_monster() {
    let mut b = field(CardKind::Outlaw);
    b.hand = vec![Card::new(CardKind::Jester)];
    b.play_card(0, SPOT + vec2(0.0, 40.0)).unwrap();
    assert!(b.units[2].evolve(CardKind::Outlaw));
    let had = b.arcana;
    put(&mut b, EnemyKind::Demon, SPOT + vec2(100.0, 0.0));
    run(&mut b, 5.0);
    assert_eq!(b.arcana, had + 1, "two Outlaws, many shots, one monster");
    put(&mut b, EnemyKind::Demon, SPOT + vec2(105.0, 20.0));
    b.enemies[0].hp = 0.1;
    run(&mut b, 5.0);
    assert_eq!(b.arcana, had + 2 + EnemyKind::Demon.stats().reward, "one more, and the kill's own Arcana");
}

/// Damage a lone Outlaw does to one Demon in `secs`, and the bullets it shot.
fn outlaw_work(delay: f32, dmg: f32, secs: f32) -> (f32, usize) {
    let mut b = field(CardKind::Outlaw);
    b.units[1].delay = delay;
    b.units[1].dmg = dmg;
    put(&mut b, EnemyKind::Demon, SPOT + vec2(100.0, 0.0));
    b.enemies[0].hp = 1e6;
    let (mut shots, mut flying) = (0, 0);
    for _ in 0..(secs / DT) as usize {
        b.update(DT);
        shots += b.projectiles.len().saturating_sub(flying);
        flying = b.projectiles.len();
    }
    let res = 1.0 - EnemyKind::Demon.stats().res;
    ((1e6 - b.enemies[0].hp) / res, shots)
}

#[test]
fn an_outlaws_two_pistols_share_the_damage_of_one_attack() {
    let s = base_hero(CardKind::Outlaw);
    // Ten whole attacks, stopping before the eleventh hits.
    let cycle = s.delay + ATTACK_END_FRAME / 60.0;
    let (did, shots) = outlaw_work(s.delay, s.dmg, cycle * 10.0 + 0.1);
    assert!((did - 10.0 * s.dmg).abs() < s.dmg * 0.6, "{did} against {}", 10.0 * s.dmg);
    assert_eq!(shots, 20);
    // At any speed the second shot leaves on its drawn frame, before the next attack.
    let clip = crate::hero_sheets::SHEETS.iter().find(|x| x.hero == "outlaw").and_then(|x| x.attack.as_ref()).unwrap();
    for delay in [0.0, 0.1, 0.3, 0.7, 2.0] {
        let gap = shot_gap(delay, s.hit_frame);
        assert!(gap > 0.0 && gap < delay + ATTACK_END_FRAME / 60.0, "{delay}: {gap}");
        assert!(gap <= OUTLAW_SHOTS.1);
        let at = s.hit_frame / 60.0 + gap;
        let end = ATTACK_END_FRAME / 60.0;
        let (anim, left) = if at < end { (Some(at), 0.0) } else { (None, delay - (at - end)) };
        let f = crate::sprites::attack_frame(clip.frames.len() as f32, clip.hits[0], clip.fps, s.hit_frame, delay, anim, left, true, false);
        assert!(f.is_some_and(|f| (f - clip.hits[1]).abs() < 0.05), "{delay}: {f:?}");
    }
}

#[test]
fn an_outlaw_shoots_twice_and_wastes_the_second_on_a_dead_monster() {
    let mut b = field(CardKind::Outlaw);
    put(&mut b, EnemyKind::Demon, SPOT + vec2(40.0, 0.0));
    b.enemies[0].hp = 0.1;
    put(&mut b, EnemyKind::Demon, SPOT + vec2(-60.0, 0.0));
    let full = b.enemies[1].hp;
    b.enemies[0].travelled = 10.0;
    // The first shot lands and the second would be out: nobody else is hit.
    run(&mut b, 0.7);
    assert_eq!((b.enemies.len(), b.enemies[0].hp), (1, full));
}

#[test]
fn everyone_sells_the_line() {
    let mut rng = Rng::new(5);
    assert!((0..200).any(|_| roll_prizes(1, &[], &mut rng).contains(&Prize::Card(CardKind::Jester))));
    assert_eq!((card_price(CardKind::Jester), Card::new(CardKind::Jester).cost()), (120, 40));
    for k in [CardKind::Pirate, CardKind::Outlaw] {
        assert!(CENTAUR_CARDS.contains(&k));
        assert_eq!((card_price(k), Card::new(k).cost()), (EVOLVE_PRICE, EVOLVE_ARCANA));
    }
}
