//! Native only, `--features shots`: opens every new screen in turn, saves a
//! picture of each to $HOA_SHOTS and quits. Never part of the web build.

use crate::battle::{Outcome, UnitKind};
use crate::data::*;
use crate::progression::*;
use crate::run::{Phase, Run};
use crate::stages;
use crate::{App, Screen};
use macroquad::prelude::*;

pub const NAMES: [&str; 44] = [
    "title", "help", "ready", "battle", "battle_spell", "pause", "pause_field", "deck", "deck_long", "clear", "lose", "results_lost",
    "evolved_0", "evolved_1", "evolved_2", "evolved_3", "evolved_4", "evolved_5", "evolved_6", "evolved_7",
    "level_hero", "level_summoner", "evolve", "discard",
    "maiden", "prize", "prize_rune", "boss_artifact", "maiden_later", "stops_a", "stops_b", "trainer", "centaur", "mage",
    "dealer", "dealer_late", "witch", "path_a", "path_b", "oldlady", "boss3", "boss6", "boss9", "results",
];

/// The pictures to take: all of NAMES, or those named in $HOA_SHOT, separated
/// by commas. Also "land_<id>", a stage's land, "fight_<id>", a fight on it,
/// and "brew_<id>" or "brew_<id>+<frames>", the same with the Alchemist and its evolutions
/// (change 26). "jest_<id>" is that for the Jester line (change 27).
pub fn names() -> Vec<String> {
    match std::env::var("HOA_SHOT") {
        Ok(v) => v.split(',').map(str::to_string).collect(),
        _ => NAMES.iter().map(|n| n.to_string()).collect(),
    }
}

/// The land `id` in a stage it is made for, with heroes in a fight or not.
fn land(app: &mut App, id: &str, fight: bool, line: Option<CardKind>) {
    let map = stages::all().iter().find(|m| m.id == id).expect("a stage id");
    let mut run = Run::on(77, vec![map; 9]);
    for k in [CardKind::Archer, CardKind::Mage, CardKind::Warrior, CardKind::Archer, CardKind::Mage] {
        run.deck.push(Card::new(k));
    }
    skip_to_stage(&mut run, map.theme as usize * 3 + 2);
    app.paused = false;
    let b = run.battle.as_mut().unwrap();
    b.start();
    if fight {
        b.arcana = 3000;
        let brew = line.is_some();
        let kinds = match line {
            Some(k) => [k; 6],
            None => [CardKind::Warrior, CardKind::Archer, CardKind::Mage, CardKind::Warrior, CardKind::Archer, CardKind::Mage],
        };
        let hand = std::mem::take(&mut b.hand);
        for (i, k) in kinds.into_iter().enumerate() {
            b.hand = vec![Card::new(k)];
            for t in 0..40 {
                let a = (i * 60 + t * 37) as f32 * std::f32::consts::PI / 180.0;
                let r = 72.0 + (t / 6) as f32 * 8.0;
                if b.play_card(0, map.wells[0] + vec2(a.cos() * r, a.sin() * r * 0.75)).is_ok() {
                    break;
                }
            }
            if i % 3 == 1 || brew && i % 3 == 2 {
                b.units.last_mut().unwrap().evolve(k.evolutions()[if brew { i % 3 - 1 } else { 0 }]);
            }
        }
        b.hand = vec![Card::new(CardKind::Cleric)];
        let _ = b.play_card(0, map.wells[1]);
        b.hand = hand;
        b.arcana = 140;
        for u in b.units.iter_mut() {
            u.max_hp = 9000.0;
            u.hp = 9000.0;
            u.dmg *= 0.3;
        }
        b.start();
        // Until the boss is well inside the land.
        let mut guard = 0;
        while guard < 60 * 600 {
            guard += 1;
            b.update(1.0 / 60.0);
            // A spell goes into the flasks from time to time.
            // A Jester gets cards to throw.
            if line == Some(CardKind::Jester) && b.can_discard() && !b.enemies.is_empty() && !b.hand.is_empty() {
                b.discard(guard % b.hand.len());
            }
            if line == Some(CardKind::Alchemist) && guard % 400 == 1 {
                b.mix_spell([CardKind::Cure, CardKind::Curse, CardKind::Endurance][(guard / 400) % 3]);
            }
            if b.enemies.iter().any(|e| e.kind.is_boss() && e.travelled > 170.0) {
                break;
            }
        }
        for (i, u) in b.units.iter_mut().enumerate() {
            u.max_hp = 200.0;
            u.hp = 200.0 - (i * 23 % 90) as f32;
        }
    }
    app.run = Some(run);
}

fn win(run: &mut Run) {
    run.battle.as_mut().unwrap().outcome = Some(Outcome::Won);
    run.finish_stage();
}

fn skip_to_stage(run: &mut Run, stage: usize) {
    while run.stage < stage || run.phase != Phase::Battle {
        match run.phase {
            Phase::Maiden => run.take_path(0),
            Phase::Battle => win(run),
            Phase::Prize | Phase::PactPrize => {
                run.take_prize(0);
                if run.pending_rune.is_some() {
                    run.put_rune(0);
                }
            }
            Phase::BossArtifact => run.take_boss_artifact(Some(0)),
            Phase::Stops => run.take_route(0),
            Phase::Visit => run.leave_visit(),
            Phase::Over => return,
        }
    }
}

fn visit(run: &mut Run, npc: Npc) {
    skip_to_stage(run, 1);
    win(run);
    run.skip_prize();
    run.routes[0].npcs = vec![npc];
    run.take_route(0);
    run.crystals = 230;
}

fn boss(run: &mut Run, stage: usize) {
    for k in [CardKind::Warrior, CardKind::Mage, CardKind::Archer] {
        run.deck.push(Card::new(k));
    }
    run.artifacts = vec![Artifact::WarBanner, Artifact::DeepWells, Artifact::SplitCore];
    skip_to_stage(run, stage);
    let b = run.battle.as_mut().unwrap();
    b.arcana = 900;
    b.start();
    let spots = [(171.0, 165.0), (215.0, 125.0), (130.0, 140.0), (215.0, 175.0), (255.0, 150.0), (250.0, 100.0), (170.0, 205.0)];
    for (x, y) in spots {
        if let Some(i) = b.hand.iter().position(|c| c.kind.is_fighter()) {
            let _ = b.play_card(i, vec2(x, y));
        }
        while b.deck.iter().any(|c| c.kind.is_hero()) && !b.hand.iter().any(|c| c.kind.is_fighter()) {
            let i = b.deck.iter().position(|c| c.kind.is_hero()).unwrap();
            let c = b.deck.remove(i);
            b.hand.push(c);
        }
    }
    for i in 0..b.units.len() {
        if i % 2 == 0 {
            if let UnitKind::Hero(k) = b.units[i].kind {
                b.units[i].evolve(k.evolutions()[0]);
            }
        }
    }
    for u in b.units.iter_mut() {
        u.max_hp = 9000.0;
        u.hp = 9000.0;
        if u.kind != UnitKind::Summoner {
            u.dmg *= 0.4;
        }
    }
    let mut guard = 0;
    while guard < 60 * 600 {
        guard += 1;
        b.update(1.0 / 60.0);
        if let Some(e) = b.enemies.iter().find(|e| e.kind.is_boss()) {
            if e.attacking || e.pos.distance(vec2(171.0, 120.0)) < 130.0 {
                break;
            }
        }
    }
    for u in b.units.iter_mut() {
        u.max_hp = 200.0;
        u.hp = 150.0;
    }
}

/// Keep the first screen open for real clicks instead of taking pictures.
pub fn stay() -> bool {
    std::env::var_os("HOA_STAY").is_some()
}

/// Where the pointer is in a picture, when that shows something.
pub fn mouse(name: &str) -> Option<Vec2> {
    match name {
        "title" => Some(vec2(300.0, 580.0)),
        "battle" => Some(vec2(180.0, 600.0)),
        "battle_spell" => Some(vec2(560.0, 600.0)),
        "pause" => Some(vec2(368.0, 238.0)),
        "deck" => Some(vec2(200.0, 170.0)),
        "stops_a" => Some(vec2(660.0, 400.0)),
        "prize" => Some(vec2(330.0, 160.0)),
        "level_hero" => Some(vec2(200.0, 80.0)),
        "trainer" => Some(vec2(700.0, 120.0)),
        "dealer_late" => Some(vec2(58.0, 340.0)),
        "mage" | "dealer" | "centaur" | "path_a" => Some(vec2(-9.0, -9.0)),
        _ => None,
    }
}

/// Each base hero beside its evolved form in a fight, `step` tenths of a
/// second after the first blows start.
fn evolved(run: &mut Run, step: usize) {
    for k in [CardKind::Archer, CardKind::Warrior, CardKind::Mage] {
        for _ in 0..3 {
            run.deck.push(Card::new(k));
        }
    }
    skip_to_stage(run, 3);
    let b = run.battle.as_mut().unwrap();
    b.arcana = 5000;
    let spots = [
        (CardKind::Archer, 130.0, 140.0), (CardKind::Archer, 215.0, 125.0),
        (CardKind::Warrior, 171.0, 165.0), (CardKind::Warrior, 215.0, 175.0),
        (CardKind::Mage, 255.0, 150.0), (CardKind::Mage, 250.0, 100.0),
    ];
    for (i, (k, x, y)) in spots.into_iter().enumerate() {
        b.hand.clear();
        b.hand.push(Card::new(k));
        if let Err(e) = b.play_card(0, vec2(x, y)) {
            println!("{k:?} at {x},{y}: {e:?}");
        } else if i % 2 == 1 {
            b.units.last_mut().unwrap().evolve(k.evolutions()[0]);
        }
    }
    b.start();
    for u in b.units.iter_mut() {
        u.max_hp = 9000.0;
        u.hp = 9000.0;
        u.dmg *= 0.1;
    }
    let mut guard = 0;
    let busy = |b: &crate::battle::Battle| b.units.iter().filter(|u| u.anim.is_some()).count();
    while guard < 60 * 300 && busy(b) < 4 {
        guard += 1;
        b.update(1.0 / 60.0);
    }
    // The later pictures put the monsters up and to the left.
    if step > 3 {
        for (i, e) in b.enemies.iter_mut().enumerate() {
            e.pos = vec2(200.0 - i as f32 * 12.0, 70.0 + i as f32 * 14.0);
        }
        (0..60).for_each(|_| b.update(1.0 / 60.0));
    }
    (0..step * 6).for_each(|_| b.update(1.0 / 60.0));
}

pub fn setup(app: &mut App, name: &str) {
    let mut run = Run::on(4242, vec![stages::first(); 9]);
    app.screen = Screen::Play;
    app.paused = !name.starts_with("evolved_");
    app.selected_card = None;
    app.selected_hero = None;
    app.board = false;
    app.help = name == "help";
    app.deck_open = name.starts_with("deck");
    if let Some(id) = name.strip_prefix("land_") {
        return land(app, id, false, None);
    }
    let line = [("brew_", CardKind::Alchemist), ("jest_", CardKind::Jester)].into_iter().find_map(|(p, k)| Some((name.strip_prefix(p)?, k)));
    if let Some((id, base)) = line {
        // "brew_<id>+30" is half a second later.
        let (id, later) = id.split_once('+').unwrap_or((id, "0"));
        land(app, id, true, Some(base));
        let b = app.run.as_mut().unwrap().battle.as_mut().unwrap();
        (0..later.parse().unwrap_or(0)).for_each(|_| {
            b.update(1.0 / 60.0);
            if base == CardKind::Jester && !b.enemies.is_empty() && !b.hand.is_empty() {
                b.discard(0);
            }
        });
        return;
    }
    if let Some(id) = name.strip_prefix("fight_") {
        return land(app, id, true, None);
    }
    match name {
        "title" | "help" => app.screen = Screen::Title,
        "ready" => {
            skip_to_stage(&mut run, 0);
            app.paused = false;
        }
        "battle" | "battle_spell" | "pause" | "pause_field" | "clear" | "lose" => {
            skip_to_stage(&mut run, 2);
            run.crystals = 145;
            let b = run.battle.as_mut().unwrap();
            b.arcana = 420;
            for (x, y) in [(171.0, 175.0), (240.0, 130.0), (250.0, 200.0)] {
                if let Some(i) = b.hand.iter().position(|c| c.kind.is_fighter()) {
                    let _ = b.play_card(i, vec2(x, y));
                }
            }
            b.start();
            (0..1500).for_each(|_| b.update(1.0 / 60.0));
            b.arcana = 45;
            b.hand = [CardKind::Archer, CardKind::Warrior, CardKind::Mage, CardKind::Cleric, CardKind::Hunter, CardKind::Curse, CardKind::Thunder].map(Card::new).to_vec();
            b.hand[1].dmg_bonus = 10.0;
            b.hand[1].runes = 2;
            b.hand[6].charges = 2;
            app.board = name == "pause";
            app.fast = name == "battle_spell";
            app.selected_card = (name == "battle_spell").then_some(4);
            match name {
                "clear" => b.outcome = Some(Outcome::Won),
                "lose" => b.outcome = Some(Outcome::Lost),
                _ => {}
            }
        }
        "deck" | "deck_long" => {
            skip_to_stage(&mut run, 1);
            for k in [CardKind::Barbarian, CardKind::FireMage, CardKind::Hunter] {
                run.deck.push(Card::new(k));
            }
            run.deck[0].runes = 1;
            run.deck[2].runes = 6;
            if name == "deck_long" {
                (0..36).for_each(|i| run.deck.push(Card::new([CardKind::Archer, CardKind::Cure, CardKind::Mage][i % 3])));
            }
        }
        "results_lost" => {
            skip_to_stage(&mut run, 4);
            run.result = Some(Outcome::Lost);
            app.screen = Screen::Results;
        }
        "maiden" => {}
        "prize" => {
            skip_to_stage(&mut run, 2);
            win(&mut run);
        }
        "prize_rune" => {
            skip_to_stage(&mut run, 5);
            for k in [CardKind::Archer, CardKind::Hunter, CardKind::Thunder, CardKind::Mage] {
                for _ in 0..4 {
                    run.deck.push(Card::new(k));
                }
            }
            run.artifacts = COMMON[..8].to_vec();
            win(&mut run);
            run.prizes[1] = Prize::Rune { tier: 2, stat: RuneStat::Damage };
            run.take_prize(1);
        }
        "boss_artifact" => {
            skip_to_stage(&mut run, 2);
            win(&mut run);
            run.skip_prize();
        }
        "maiden_later" => {
            skip_to_stage(&mut run, 2);
            win(&mut run);
            run.skip_prize();
            run.take_boss_artifact(Some(1));
        }
        "stops_a" | "stops_b" => {
            skip_to_stage(&mut run, 1);
            win(&mut run);
            run.skip_prize();
            if run.phase == Phase::BossArtifact {
                run.take_boss_artifact(Some(0));
                run.take_path(0);
            }
            if name == "stops_b" {
                // A real roll: the first one with boxes of 1, 2 and 3.
                for seed in 1.. {
                    run = Run::on(seed, vec![stages::first(); 9]);
                    skip_to_stage(&mut run, 4);
                    win(&mut run);
                    run.skip_prize();
                    let n: Vec<usize> = run.routes.iter().map(|r| r.npcs.len()).collect();
                    if n == [1, 2, 3] && run.routes[0].danger < run.routes[2].danger {
                        break;
                    }
                }
                run.crystals = 310;
                app.run = Some(run);
                return;
            }
            let base = run.routes[0].clone();
            run.routes = (0..3)
                .map(|i| {
                    let mut r = base.clone();
                    r.npcs = [vec![Npc::Trainer], vec![Npc::Centaur, Npc::Mage], vec![Npc::Dealer, Npc::Witch, Npc::OldLady]][i].clone();
                    r.checkpoint = i;
                    r.danger = i as u8 + 1;
                    r
                })
                .collect();
        }
        "trainer" => visit(&mut run, Npc::Trainer),
        "centaur" => visit(&mut run, Npc::Centaur),
        "centaur_brew" => {
            for k in [CardKind::Alchemist, CardKind::Druid, CardKind::Necromancer] {
                run.deck.push(Card::new(k));
            }
            visit(&mut run, Npc::Centaur);
            let v = run.at;
            run.visits[v].wares = CENTAUR_CARDS[2..5].iter().map(|k| Some(crate::run::Ware::Card(*k))).collect();
        }
        "centaur_jest" => {
            for k in [CardKind::Jester, CardKind::Pirate, CardKind::Outlaw] {
                run.deck.push(Card::new(k));
            }
            visit(&mut run, Npc::Centaur);
            let v = run.at;
            run.visits[v].wares = CENTAUR_CARDS[4..].iter().map(|k| Some(crate::run::Ware::Card(*k))).collect();
        }
        "hand_jest" => {
            run.deck = [CardKind::Jester, CardKind::Pirate, CardKind::Outlaw, CardKind::Jester, CardKind::Cure].map(Card::new).to_vec();
            skip_to_stage(&mut run, 0);
            app.paused = false;
            let b = run.battle.as_mut().unwrap();
            b.hand = [CardKind::Jester, CardKind::Pirate, CardKind::Outlaw, CardKind::Archer].map(Card::new).to_vec();
            app.selected_card = Some(0);
        }
        "throw_jest" => {
            // Open ground: a card in the air and a kill that pays.
            use crate::battle::*;
            skip_to_stage(&mut run, 0);
            app.paused = false;
            let b = run.battle.as_mut().unwrap();
            b.arcana = 500;
            let at = b.map.wells[0];
            for (i, k) in [CardKind::Jester, CardKind::Pirate, CardKind::Outlaw].into_iter().enumerate() {
                b.hand = vec![Card::new(CardKind::Jester)];
                b.play_card(0, at + vec2(60.0, i as f32 * 36.0 - 30.0)).unwrap();
                b.units.last_mut().unwrap().evolve(k);
            }
            b.start();
            for (i, d) in [vec2(130.0, 0.0), vec2(150.0, 20.0), vec2(330.0, 10.0)].into_iter().enumerate() {
                let mut e = Enemy::new(9000 + i as u32, EnemyKind::Baby, at + d, 0.0);
                (e.stun, e.hp) = (99.0, if i == 2 { 24.0 } else { 9.0 });
                b.enemies.push(e);
            }
            b.hand = vec![Card::new(CardKind::Archer)];
            (0..24).for_each(|_| b.update(1.0 / 60.0));
            b.discard(0);
            (0..1).for_each(|_| b.update(1.0 / 60.0));
        }
        "clear_jest" => {
            skip_to_stage(&mut run, 0);
            run.battle.as_mut().unwrap().plunder = 17;
            win(&mut run);
            run.summary.pact = 60;
        }
        "mage" => visit(&mut run, Npc::Mage),
        "dealer" => visit(&mut run, Npc::Dealer),
        // Few artifacts left to sell, many in hand, two places sold.
        "dealer_late" => {
            run.artifacts = COMMON[..5].iter().copied().chain([Artifact::RoyalJelly, Artifact::WarHorn, Artifact::KingsCrown]).collect();
            visit(&mut run, Npc::Dealer);
            run.crystals = 260;
            assert!(run.buy(1) && run.buy(7));
        }
        "witch" => {
            visit(&mut run, Npc::Witch);
            run.seal_pact(Some(1));
        }
        "path_a" | "path_b" => {
            skip_to_stage(&mut run, 1);
            win(&mut run);
            run.skip_prize();
            run.routes[0].npcs = vec![Npc::Trainer, Npc::Centaur, Npc::Dealer];
            run.take_route(0);
            run.crystals = 230;
            if name == "path_b" {
                run.go_to(1);
                run.go_to(2);
            }
        }
        "oldlady" => visit(&mut run, Npc::OldLady),
        "level_hero" | "level_summoner" | "evolve" | "discard" => {
            run.deck.push(Card::new(CardKind::Barbarian));
            skip_to_stage(&mut run, 1);
            let b = run.battle.as_mut().unwrap();
            b.arcana = 400;
            for (x, y) in [(171.0, 175.0), (240.0, 130.0), (250.0, 200.0), (330.0, 160.0)] {
                if let Some(i) = b.hand.iter().position(|c| c.kind.is_fighter()) {
                    let _ = b.play_card(i, vec2(x, y));
                }
            }
            b.start();
            (0..600).for_each(|_| b.update(1.0 / 60.0));
            for i in 0..b.units.len() {
                (0..i.min(3)).for_each(|_| {
                    b.upgrade(i);
                });
            }
            (0..70).for_each(|_| b.update(1.0 / 60.0));
            b.arcana = 85;
            if !b.hand.iter().any(|c| c.kind == CardKind::Barbarian) {
                b.hand.push(Card::new(CardKind::Barbarian));
            }
            match name {
                "level_hero" => app.selected_hero = Some(b.units[2].id),
                "level_summoner" => app.selected_hero = Some(b.units[0].id),
                "evolve" => app.selected_card = b.hand.iter().position(|c| c.kind == CardKind::Barbarian),
                _ => {
                    app.selected_card = Some(0);
                    b.discard_wait = 3.2;
                }
            }
        }
        n if n.starts_with("evolved_") => evolved(&mut run, n[8..].parse().unwrap_or(0)),
        "boss3" => boss(&mut run, 2),
        "boss6" => boss(&mut run, 5),
        "boss9" => boss(&mut run, 8),
        _ => {
            skip_to_stage(&mut run, 8);
            win(&mut run);
            app.screen = Screen::Results;
        }
    }
    app.run = Some(run);
}
