//! Native only, `--features shots`: opens every new screen in turn, saves a
//! picture of each to $HOA_SHOTS and quits. Never part of the web build.

use crate::battle::{Outcome, UnitKind};
use crate::data::*;
use crate::progression::*;
use crate::run::{Phase, Run};
use crate::{App, Screen};
use macroquad::prelude::*;

pub const NAMES: [&str; 23] = [
    "level_hero", "level_summoner", "evolve", "discard",
    "maiden", "prize", "prize_rune", "boss_artifact", "maiden_later", "stops_a", "stops_b", "trainer", "centaur", "mage",
    "dealer", "witch", "path_a", "path_b", "oldlady", "boss3", "boss6", "boss9", "results",
];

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
            b.units[i].evolve();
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

pub fn setup(app: &mut App, name: &str) {
    let mut run = Run::new(4242);
    app.screen = Screen::Play;
    app.paused = true;
    app.selected_card = None;
    app.selected_hero = None;
    match name {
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
                    run = Run::new(seed);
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
        "mage" => visit(&mut run, Npc::Mage),
        "dealer" => visit(&mut run, Npc::Dealer),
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
