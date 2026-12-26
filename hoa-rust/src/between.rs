//! The screens between stages: maiden, prizes, boss artifacts, the boxes on
//! the map and the characters (REMAKE CHANGES 5 to 10).

use crate::audio::{Sfx, play};
use crate::data::*;
use crate::draw::*;
use crate::map::*;
use crate::npc_art::*;
use crate::progression::*;
use crate::run::{Phase, Run, Ware};
use macroquad::prelude::*;

const DIM: Color = Color::new(0.05, 0.04, 0.03, 0.60);
const SOFT: Color = Color::new(0.9, 0.85, 0.75, 1.0);
const NO: Color = Color::new(0.9, 0.5, 0.4, 1.0);

/// What a screen wants to say in the toast line.
pub type Say = Option<String>;

pub fn frame(run: &mut Run, mouse: Vec2, click: bool, time: f32) -> Say {
    draw_map();
    draw_rectangle(0.0, FIELD_H, VIEW_W, VIEW_H - FIELD_H, WOOD_DARK);
    if run.phase != Phase::Stops {
        draw_rectangle(0.0, 0.0, VIEW_W, FIELD_H, DIM);
    }
    let say = match run.phase {
        Phase::Maiden => maiden(run, mouse, click),
        Phase::Prize | Phase::PactPrize => prize(run, mouse, click),
        Phase::BossArtifact => boss_artifact(run, mouse, click),
        Phase::Stops => stops(run, mouse, click, time),
        Phase::Visit => visit(run, mouse, click),
        Phase::Battle | Phase::Over => None,
    };
    artifact_tips(&run.artifacts, strip_origin(run.phase), 13.0, mouse);
    say
}

// ---------------------------------------------------------------- pieces

fn strip_origin(p: Phase) -> Vec2 {
    if p == Phase::Stops { vec2(24.0, 26.0) } else { vec2(24.0, 292.0) }
}

/// The artifacts you own as a row of icons.
pub fn artifact_strip(list: &[Artifact], at: Vec2, r: f32) {
    for (i, a) in list.iter().enumerate() {
        draw_artifact(*a, at + vec2(i as f32 * (r * 2.0 + 7.0), 0.0), r);
    }
}

/// Name and effect of the artifact under the mouse. Call it last.
pub fn artifact_tips(list: &[Artifact], at: Vec2, r: f32, mouse: Vec2) {
    for (i, a) in list.iter().enumerate() {
        let c = at + vec2(i as f32 * (r * 2.0 + 7.0), 0.0);
        if c.distance(mouse) <= r + 2.0 {
            let w = measure_text(a.text(), None, 16, 1.0).width.max(measure_text(a.name(), None, 18, 1.0).width) + 20.0;
            let b = Rect::new((c.x - 10.0).min(VIEW_W - w - 6.0), c.y + r + 6.0, w, 46.0);
            panel(b);
            text(a.name(), b.x + 10.0, b.y + 19.0, 18.0, INK);
            text(a.text(), b.x + 10.0, b.y + 37.0, 16.0, WOOD);
        }
    }
}

fn crystals(run: &Run, x: f32, y: f32) {
    gem(vec2(x, y - 7.0), 11.0, Color::new(0.6, 0.9, 1.0, 1.0));
    text(&format!("{} crystals", run.crystals), x + 16.0, y, 24.0, PARCHMENT);
}

/// The deck. Returns the card clicked, if `usable` allows it.
fn deck_grid(run: &Run, mouse: Vec2, click: bool, y0: f32, usable: &dyn Fn(usize) -> bool, picking: bool) -> Option<usize> {
    let mut hit = None;
    let n = run.deck.len();
    // More cards, smaller cards: 8 a row up to 24, then 10 a row.
    let (cols, w, h, dx, dy) = if n <= 24 { (8, 90.0, 58.0, 97.0, 64.0) } else { (10, 73.0, 50.0, 77.5, 54.0) };
    for (d, card) in run.deck.iter().enumerate() {
        let r = Rect::new(14.0 + (d % cols) as f32 * dx, y0 + (d / cols) as f32 * dy, w, h);
        let ok = !picking || usable(d);
        let hover = picking && ok && r.contains(mouse);
        draw_card(card, r, ok, hover);
        if hover && click {
            play(Sfx::CardPick);
            hit = Some(d);
        }
    }
    hit
}

/// A choice you can click: frame, icon, name, words. Returns true on click.
fn choice(r: Rect, name: &str, words: &str, mouse: Vec2, click: bool, on: bool, chosen: bool, icon: impl FnOnce(Vec2)) -> bool {
    let hover = on && r.contains(mouse);
    draw_rectangle(r.x + 3.0, r.y + 4.0, r.w, r.h, Color::new(0.0, 0.0, 0.0, 0.4));
    draw_rectangle(r.x, r.y, r.w, r.h, WOOD);
    draw_rectangle(r.x + 4.0, r.y + 4.0, r.w - 8.0, r.h - 8.0, if hover { Color::new(1.0, 0.94, 0.80, 1.0) } else { PARCHMENT });
    let edge = if chosen || hover { GILT } else { INK };
    draw_rectangle_lines(r.x, r.y, r.w, r.h, if chosen { 6.0 } else if hover { 4.0 } else { 2.0 }, edge);
    icon(vec2(r.x + r.w / 2.0, r.y + 50.0));
    text_c(name, r.x + r.w / 2.0, r.y + 104.0, 20.0, INK);
    text_wrap(words, r.x + r.w / 2.0, r.y + 124.0, r.w - 20.0, 16.0, WOOD, false);
    if !on {
        draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.1, 0.1, 0.1, 0.45));
    }
    if hover && click {
        play(Sfx::CardPick);
    }
    hover && click
}

pub fn draw_rune(tier: u8, c: Vec2, s: f32) {
    let glow = if tier == 2 { Color::new(0.7, 0.4, 1.0, 0.35) } else { Color::new(0.4, 0.8, 1.0, 0.35) };
    draw_circle(c.x, c.y, s + 8.0, glow);
    gem(c, s, if tier == 2 { Color::new(0.8, 0.6, 1.0, 1.0) } else { Color::new(0.55, 0.9, 1.0, 1.0) });
}

/// What stands in the way of the next stage, as icons with counts.
fn monsters(plan: &StagePlan, x: f32, y: f32, size: f32, font: f32, col: Color) {
    let mut x = x;
    for (k, n) in plan.counts() {
        let r = size * if k.is_boss() { 14.0 } else { 9.0 + 1.5 * (k.stats().radius - 8.0) / 8.0 };
        if k.is_boss() {
            x += r * 0.5;
        }
        draw_monster(k, vec2(x + r, y), r, 0.0, false);
        x += r * 2.0 + if k == EnemyKind::Fighter { 7.0 } else { 4.0 };
        if !k.is_boss() {
            let n = n.to_string();
            text(&n, x, y + font * 0.35, font, col);
            x += measure_text(&n, None, font as u16, 1.0).width + 7.0;
        }
    }
}

fn skulls(danger: u8, x: f32, y: f32) {
    for i in 0..3 {
        let on = i < danger;
        let c = vec2(x + i as f32 * 15.0, y);
        let col = if on { Color::new(0.80, 0.22, 0.18, 1.0) } else { Color::new(0.55, 0.47, 0.36, 0.55) };
        draw_circle(c.x, c.y, 5.5, col);
        draw_rectangle(c.x - 3.0, c.y + 2.5, 6.0, 5.0, col);
        for sx in [-1.0, 1.0] {
            draw_circle(c.x + sx * 2.1, c.y, 1.5, PARCHMENT);
        }
    }
}

/// Portrait, name and line of a character, in a panel on the left.
fn portrait(n: Npc) {
    let r = Rect::new(14.0, 58.0, 220.0, 212.0);
    panel(r);
    draw_npc(n, vec2(r.x + 110.0, r.y + 78.0), 38.0);
    text_c(n.name(), r.x + 110.0, r.y + 146.0, 22.0, INK);
    text_wrap(n.greeting(), r.x + 110.0, r.y + 164.0, 200.0, 15.0, WOOD, false);
}

// ---------------------------------------------------------------- maiden

fn maiden(run: &mut Run, mouse: Vec2, click: bool) -> Say {
    let title = if run.stage == 0 { "Before the first stage" } else { "The boss is down" };
    text_outline(title, 400.0, 40.0, 32.0, GILT);
    portrait(Npc::Maiden);
    let mut take = None;
    for (i, p) in run.maiden_offer.iter().enumerate() {
        let lvl = run.paths.iter().filter(|q| *q == p).count() + 1;
        let r = Rect::new(258.0 + i as f32 * 266.0, 70.0, 250.0, 186.0);
        if choice(r, &format!("{} {}", p.name(), ["I", "II", "III"][lvl.min(3) - 1]), p.text(), mouse, click, true, false, |c| draw_path(*p, c, 30.0)) {
            take = Some(i);
        }
    }
    let m = Mods::new(&run.artifacts, &run.paths, None);
    artifact_strip(&run.artifacts, strip_origin(run.phase), 13.0);
    panel(Rect::new(170.0, 322.0, 460.0, 116.0));
    draw_hero_icon(crate::battle::UnitKind::Summoner, vec2(225.0, 384.0), 26.0, vec2(0.0, 1.0), 0.0);
    text("Your Summoner", 280.0, 350.0, 20.0, INK);
    text(&format!("Health {}", m.summoner.hp as i32), 280.0, 376.0, 18.0, WOOD);
    text(&format!("Damage {}  range {}", m.summoner.dmg as i32, m.summoner.range as i32), 280.0, 398.0, 18.0, WOOD);
    text(&format!("Draws {} Arcana every 5 s", m.summoner_draw), 280.0, 420.0, 18.0, WOOD);
    text_c("Pick one gift. She comes back after each boss.", 400.0, 590.0, 20.0, PARCHMENT);
    if let Some(i) = take {
        run.take_path(i);
    }
    None
}

// ---------------------------------------------------------------- prizes

fn prize(run: &mut Run, mouse: Vec2, click: bool) -> Say {
    let s = run.summary.clone();
    let extra = run.phase == Phase::PactPrize;
    text_outline(
        &if extra { "The witch keeps her word".to_string() } else { format!("Stage {} cleared", s.stage) },
        400.0,
        40.0,
        32.0,
        GILT,
    );
    // Crystals.
    panel(Rect::new(14.0, 58.0, 220.0, 212.0));
    let cap = if s.interest_capped { "Interest (at the cap)" } else { "Interest (20%)" };
    let mut rows = vec![(cap, s.interest), ("Unspent Arcana", s.crystallized), ("Battle fervor +20%", s.fervor), ("Left in the wells", s.uncollected)];
    if s.pact > 0 {
        rows.push(("Pact kept", s.pact));
    }
    let step = if rows.len() > 4 { 22.0 } else { 24.0 };
    let right = |v: String, y: f32, size: f32| {
        let m = measure_text(&v, None, size as u16, 1.0);
        text(&v, 222.0 - m.width, y, size, INK);
    };
    for (i, (k, v)) in rows.iter().enumerate() {
        let y = 84.0 + i as f32 * step;
        text(k, 24.0, y, 17.0, INK);
        right(format!("+{v}"), y, 17.0);
    }
    draw_line(24.0, 184.0, 222.0, 184.0, 2.0, WOOD);
    text("Crystals gained", 24.0, 206.0, 18.0, INK);
    right(format!("+{}", s.total), 206.0, 20.0);
    text(&format!("{} kills, {} Arcana spent", s.kills, s.spent), 24.0, 232.0, 15.0, WOOD);
    text(&format!("Score so far: {}", run.collected), 24.0, 252.0, 15.0, WOOD);

    let pending = run.pending_rune;
    let mut take = None;
    for (i, p) in run.prizes.iter().enumerate() {
        let r = Rect::new(252.0 + i as f32 * 180.0, 70.0, 168.0, 192.0);
        let chosen = pending.is_some() && matches!(p, Prize::Rune { tier, stat } if pending == Some((*tier, *stat)));
        let words = match p {
            Prize::Card(k) => k.blurb().to_string(),
            Prize::Rune { tier, stat } => {
                let (gain, fits) = rune_text(*tier, *stat);
                format!("{gain}, on one {fits} card")
            }
            Prize::Artifact(a) => a.text().to_string(),
        };
        let name = match p {
            Prize::Card(k) => format!("{} card", k.name()),
            _ => p.title(),
        };
        if choice(r, &name, &words, mouse, click, true, chosen, |c| match p {
            Prize::Card(k) => draw_card_icon(*k, c, 26.0),
            Prize::Rune { tier, .. } => draw_rune(*tier, c, if *tier == 2 { 26.0 } else { 21.0 }),
            Prize::Artifact(a) => draw_artifact(*a, c, 28.0),
        }) {
            take = Some(i);
        }
    }
    artifact_strip(&run.artifacts, strip_origin(run.phase), 13.0);

    let header = match pending {
        Some((tier, stat)) => format!("Pick a card for the {}", Prize::Rune { tier, stat }.title()),
        None => format!("Your deck ({} cards)", run.deck.len()),
    };
    text(&header, 16.0, 328.0, 20.0, if pending.is_some() { GILT } else { PARCHMENT });
    let hit = deck_grid(run, mouse, click, 338.0, &|d| run.rune_fits(d), pending.is_some());
    crystals(run, 28.0, 592.0);
    text_c("Pick one prize", 400.0, 592.0, 20.0, PARCHMENT);
    let mut say = None;
    if let Some(d) = hit {
        let name = run.deck[d].kind.name();
        if run.put_rune(d) {
            play(Sfx::LevelUp);
            say = Some(format!("Rune set on {name}"));
        }
    } else if let Some(i) = take {
        let p = run.prizes[i];
        run.pending_rune = None;
        run.take_prize(i);
        if run.pending_rune.is_none() {
            say = Some(format!("You take the {}", p.title()));
        }
    } else if button(Rect::new(660.0, 572.0, 126.0, 34.0), "Take nothing", mouse, click, true) {
        run.skip_prize();
    }
    say
}

/// The picture on a card, without the card.
fn draw_card_icon(k: CardKind, c: Vec2, s: f32) {
    if k.is_hero() || k.is_evolution() {
        draw_hero_icon(crate::battle::UnitKind::Hero(k), c, s, vec2(0.0, 1.0), 0.0);
        if k.is_evolution() {
            star(c + vec2(-s * 1.3, -s * 0.8), 8.0);
        }
    } else {
        draw_spell(k, c, s * 1.2);
    }
}

fn boss_artifact(run: &mut Run, mouse: Vec2, click: bool) -> Say {
    let boss = boss_of(run.stage - 1).map(|b| b.name()).unwrap_or("boss");
    text_outline(&format!("The {boss} falls"), 400.0, 40.0, 34.0, GILT);
    text_c("Take one thing it leaves behind", 400.0, 66.0, 19.0, SOFT);
    if let Some(b) = boss_of(run.stage - 1) {
        draw_monster(b, vec2(400.0, 122.0), 28.0, -0.05, false);
    }
    let mut take = None;
    for (i, a) in run.boss_choices().iter().enumerate() {
        let r = Rect::new(56.0 + i as f32 * 236.0, 168.0, 216.0, 192.0);
        if choice(r, a.name(), a.text(), mouse, click, true, false, |c| draw_artifact(*a, c, 32.0)) {
            take = Some(i);
        }
    }
    if !run.artifacts.is_empty() {
        text("You have:", 24.0, 408.0, 17.0, SOFT);
    }
    artifact_strip(&run.artifacts, vec2(114.0, 402.0), 13.0);
    artifact_tips(&run.artifacts, vec2(114.0, 402.0), 13.0, mouse);
    crystals(run, 28.0, 592.0);
    if let Some(i) = take {
        run.take_boss_artifact(Some(i));
    } else if button(Rect::new(270.0, 568.0, 260.0, 40.0), &format!("Take {BOSS_SKIP_CRYSTALS} crystals instead"), mouse, click, true) {
        run.take_boss_artifact(None);
    }
    None
}

// ------------------------------------------------------- boxes on the map

const BOX_W: f32 = 176.0;
const BOX_H: f32 = 134.0;

/// Where the box of each entrance sits: close to it, with room for the arrow,
/// and never over another box or what you carry (top left).
pub fn place_boxes(spots: &[Vec2], size: Vec2) -> Vec<Rect> {
    let taken = Rect::new(0.0, 0.0, 330.0, 50.0);
    let mut out: Vec<Rect> = Vec::new();
    for s in spots {
        let mut best = (f32::MAX, Rect::new(312.0, 190.0, size.x, size.y));
        for gy in 0..24 {
            for gx in 0..38 {
                let r = Rect::new(10.0 + gx as f32 * 16.0, 34.0 + gy as f32 * 16.0, size.x, size.y);
                let wide = Rect::new(r.x - 14.0, r.y - 14.0, r.w + 28.0, r.h + 28.0);
                if r.x + r.w > VIEW_W - 10.0 || r.y + r.h > FIELD_H - 28.0 || r.overlaps(&taken) {
                    continue;
                }
                if out.iter().any(|o| o.overlaps(&wide)) {
                    continue;
                }
                let c = vec2(r.x + r.w / 2.0, r.y + r.h / 2.0);
                let near = vec2(s.x.clamp(r.x, r.x + r.w), s.y.clamp(r.y, r.y + r.h));
                let arrow = near.distance(edge_tip(*s));
                // Boxes keep off the other entrances' arrows too.
                let crowd: f32 = spots.iter().filter(|o| *o != s).map(|o| (150.0 - c.distance(*o)).max(0.0)).sum();
                let cost = (arrow - 44.0).abs() + c.distance(*s) * 0.2 + crowd;
                if cost < best.0 {
                    best = (cost, r);
                }
            }
        }
        out.push(best.1);
    }
    out
}

/// Entrances sit just inside the map; arrows point past them, at the edge.
fn edge_tip(p: Vec2) -> Vec2 {
    let (l, r, t, b) = (p.x, VIEW_W - p.x, p.y, FIELD_H - p.y);
    let m = l.min(r).min(t).min(b);
    if m > 60.0 {
        p
    } else if m == l {
        vec2(8.0, p.y)
    } else if m == r {
        vec2(VIEW_W - 10.0, p.y)
    } else if m == t {
        vec2(p.x, 8.0)
    } else {
        vec2(p.x, FIELD_H - 7.0)
    }
}

fn stops(run: &mut Run, mouse: Vec2, click: bool, time: f32) -> Say {
    draw_spawn_marks(&run.land.spawns, time);
    let mut go = None;
    let mut told = None;
    let spots: Vec<Vec2> = run.routes.iter().map(|r| run.land.spawns[r.checkpoint]).collect();
    let boxes = place_boxes(&spots, vec2(BOX_W, BOX_H));
    for (i, route) in run.routes.iter().enumerate() {
        let r = boxes[i];
        let hover = r.contains(mouse);
        // The arrow to where the monsters came from.
        let c = vec2(r.x + r.w / 2.0, r.y + r.h / 2.0);
        let to = spots[i];
        // Checkpoints sit just inside the map; point past them, at the edge.
        let tip = edge_tip(to);
        let d = (tip - c).normalize_or_zero();
        let side = vec2(-d.y, d.x);
        let bob = d * (time * 3.0).sin() * 2.0;
        let edge = if hover { GILT } else { WOOD };
        for (g, col) in [(3.0, INK), (0.0, if hover { GILT } else { PARCHMENT })] {
            draw_triangle(c + side * (44.0 + g), c - side * (44.0 + g), tip + bob + d * g, col);
        }
        draw_rectangle(r.x + 4.0, r.y + 5.0, r.w, r.h, Color::new(0.0, 0.0, 0.0, 0.4));
        draw_rectangle(r.x, r.y, r.w, r.h, edge);
        draw_rectangle(r.x + 4.0, r.y + 4.0, r.w - 8.0, r.h - 8.0, if hover { Color::new(1.0, 0.94, 0.80, 1.0) } else { PARCHMENT });
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, INK);
        // Everyone on this path, side by side.
        let k = route.npcs.len() as f32;
        for (j, n) in route.npcs.iter().enumerate() {
            let cx = r.x + r.w / 2.0 + (j as f32 - (k - 1.0) / 2.0) * 55.0;
            draw_npc(*n, vec2(cx, r.y + 36.0), 14.0);
            text_c(n.name(), cx, r.y + 66.0, 13.0, INK);
        }
        draw_line(r.x + 10.0, r.y + 74.0, r.x + r.w - 10.0, r.y + 74.0, 1.5, WOOD);
        monsters(&route.plan, r.x + 10.0, r.y + 97.0, 0.75, 14.0, INK);
        skulls(route.danger, r.x + r.w / 2.0 - 15.0, r.y + 118.0);
        if hover {
            told = Some(route.npcs.iter().map(|n| format!("{}: {}", n.name(), n.trade())).collect::<Vec<_>>().join("   "));
            if click {
                play(Sfx::Click);
                go = Some(i);
            }
        }
    }
    // Top left: what you carry.
    if !run.artifacts.is_empty() {
        let w = run.artifacts.len() as f32 * 33.0 + 14.0;
        draw_rectangle(4.0, 6.0, w, 40.0, Color::new(0.1, 0.07, 0.05, 0.55));
    }
    artifact_strip(&run.artifacts, strip_origin(run.phase), 13.0);

    crystals(run, 28.0, 592.0);
    let boss = boss_of(run.stage).map(|b| format!(", the {}", b.name())).unwrap_or_default();
    text_c(&format!("Where to? Next is stage {} of {}: {}{boss}", run.stage + 1, run.stages(), run.maps[run.stage].name), 480.0, 574.0, 21.0, PARCHMENT);
    let line = told.unwrap_or("You meet everyone in the box you pick. More skulls, heavier monsters.".into());
    text_c(&line, 480.0, 598.0, 15.0, SOFT);
    if let Some(i) = go {
        run.take_route(i);
    }
    None
}

// ------------------------------------------------------------ characters

fn visit(run: &mut Run, mouse: Vec2, click: bool) -> Say {
    let Some(v) = run.visit().cloned() else { return None };
    let mut say = None;
    if run.visits.len() > 1 {
        path_tabs(run, mouse, click);
    } else {
        text_outline(&format!("{}: {}", v.npc.name(), v.npc.trade()), 400.0, 40.0, 30.0, GILT);
    }
    portrait(v.npc);
    artifact_strip(&run.artifacts, strip_origin(run.phase), 13.0);

    let mut picking = false;
    let mut header = format!("Your deck ({} cards)", run.deck.len());
    match v.npc {
        Npc::Trainer | Npc::Mage | Npc::Dealer | Npc::Centaur => {
            let n = v.wares.len().max(1) as f32;
            let w = ((534.0 - (n - 1.0) * 10.0) / n).min(168.0);
            if v.wares.is_empty() {
                text_c("Nothing left that you don't already own.", 520.0, 160.0, 19.0, SOFT);
            }
            for (i, ware) in v.wares.iter().enumerate() {
                let r = Rect::new(252.0 + i as f32 * (w + 10.0), 66.0, w, 180.0);
                let Some(ware) = ware else {
                    draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, Color::new(0.8, 0.7, 0.5, 0.5));
                    text_c("Sold", r.x + r.w / 2.0, r.y + r.h / 2.0, 20.0, SOFT);
                    continue;
                };
                let afford = run.crystals >= ware.price();
                let words = match ware {
                    Ware::Card(k) => k.blurb(),
                    Ware::Artifact(a) => a.text(),
                };
                if choice(r, ware.name(), words, mouse, click, true, false, |c| match ware {
                    Ware::Card(k) => draw_card_icon(*k, c, 24.0),
                    Ware::Artifact(a) => draw_artifact(*a, c, 27.0),
                }) {
                    say = Some(if run.buy(i) { format!("You buy the {}", ware.name()) } else { "Not enough crystals".to_string() });
                }
                price_tag(r, ware.price(), afford);
            }
            if v.npc == Npc::Centaur {
                text_c("Lasts for the stage. The card is back in your deck for the next one.", 519.0, 292.0, 16.0, SOFT);
            }
        }
        Npc::OldLady => {
            let price = run.remove_price();
            let afford = run.crystals >= price;
            picking = afford;
            panel(Rect::new(252.0, 66.0, 534.0, 180.0));
                text("Pick a spell to leave behind", 268.0, 94.0, 20.0, INK);
                text_wrap(
                    "It leaves your deck for the rest of the run, so your better cards come up sooner. The price rises each time.",
                    268.0,
                    122.0,
                    500.0,
                    17.0,
                    WOOD,
                    true,
                );
                header = if afford { "Pick a spell to remove".into() } else { "You need more crystals to remove a spell".into() };
            gem(vec2(278.0, 230.0), 9.0, Color::new(0.6, 0.9, 1.0, 1.0));
            text(&format!("{price} crystals each"), 294.0, 236.0, 18.0, if afford { INK } else { Color::new(0.75, 0.2, 0.15, 1.0) });
        }
        Npc::Witch => {
            for (i, p) in v.pacts.iter().enumerate() {
                let r = Rect::new(252.0 + i as f32 * 180.0, 66.0, 168.0, 196.0);
                let on = run.pact == Some(*p);
                if choice(r, p.curse.name(), p.curse.text(), mouse, click, true, on, |c| draw_reward(p.reward, c, 20.0)) {
                    run.seal_pact(if on { None } else { Some(i) });
                    play(Sfx::Curse);
                    say = Some(if on { "Pact broken off".into() } else { format!("Pact sealed: {}", p.curse.name()) });
                }
                draw_line(r.x + 14.0, r.y + 160.0, r.x + r.w - 14.0, r.y + 160.0, 1.5, WOOD);
                text_c("Clear the stage:", r.x + r.w / 2.0, r.y + 173.0, 14.0, INK);
                text_c(&p.reward.text(), r.x + r.w / 2.0, r.y + 187.0, 14.0, INK);
            }
        }
        Npc::Maiden => {}
    }

    text(&header, 16.0, 328.0, 20.0, if picking { GILT } else { PARCHMENT });
    let npc = v.npc;
    let hit = deck_grid(
        run,
        mouse,
        click,
        338.0,
        &|d| run.deck[d].kind.is_spell(),
        picking,
    );
    if let Some(d) = hit {
        let name = run.deck[d].kind.name();
        if npc == Npc::OldLady && run.remove_spell(d) {
            say = Some(format!("{name} leaves your deck"));
        }
    }

    crystals(run, 28.0, 592.0);
    let mut line = format!("Next: stage {} of {}", run.stage + 1, run.stages());
    if let Some(p) = run.pact {
        line += &format!(", with {}", p.curse.name());
    }
    text(&line, 222.0, 574.0, 18.0, PARCHMENT);
    monsters(&run.plan, 222.0, 600.0, 1.0, 17.0, PARCHMENT);
    // The button walks you past everyone once; only then does it start the stage.
    let r = Rect::new(570.0, 562.0, 216.0, 44.0);
    match run.next_visit() {
        Some(i) => {
            let label = format!("Go to {}", run.visits[i].npc.name());
            if button(r, &label, mouse, click, true) {
                run.go_to(i);
            }
        }
        None => {
            if button(r, &format!("Start stage {}", run.stage + 1), mouse, click, true) {
                run.leave_visit();
            }
        }
    }
    say
}

/// Everyone on this path along the top. Click one to walk there; you can come
/// back as often as you like before the stage starts.
fn path_tabs(run: &mut Run, mouse: Vec2, click: bool) {
    let n = run.visits.len() as f32;
    let w = 214.0;
    let mut go = None;
    for (i, v) in run.visits.iter().enumerate() {
        let r = Rect::new(400.0 + (i as f32 - n / 2.0) * (w + 10.0) + 5.0, 6.0, w, 44.0);
        let here = i == run.at;
        let hover = !here && r.contains(mouse);
        draw_rectangle(r.x, r.y, r.w, r.h, if here { PARCHMENT } else if hover { Color::new(0.62, 0.42, 0.22, 1.0) } else { WOOD });
        draw_rectangle_lines(r.x, r.y, r.w, r.h, if here { 5.0 } else { 2.0 }, if here { GILT } else { INK });
        draw_npc(v.npc, vec2(r.x + 30.0, r.y + 23.0), 11.0);
        text(v.npc.name(), r.x + 58.0, r.y + 20.0, 18.0, if here { INK } else { PARCHMENT });
        text(v.npc.trade(), r.x + 58.0, r.y + 36.0, 14.0, if here { WOOD } else { SOFT });
        if v.seen && !here {
            text("seen", r.x + r.w - 34.0, r.y + 17.0, 13.0, SOFT);
        }
        if hover && click {
            play(Sfx::Click);
            go = Some(i);
        }
    }
    if let Some(i) = go {
        run.go_to(i);
    }
}

fn price_tag(r: Rect, price: i32, afford: bool) {
    let b = Rect::new(r.x, r.y + r.h + 2.0, r.w, 22.0);
    draw_rectangle(b.x, b.y, b.w, b.h, WOOD_DARK);
    gem(vec2(b.x + b.w / 2.0 - 20.0, b.y + 11.0), 8.0, Color::new(0.6, 0.9, 1.0, 1.0));
    text(&price.to_string(), b.x + b.w / 2.0 - 6.0, b.y + 17.0, 19.0, if afford { PARCHMENT } else { NO });
}
