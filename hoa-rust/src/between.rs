//! The screens between stages: maiden, prizes, boss artifacts, the boxes on
//! the map and the characters (REMAKE CHANGES 5 to 10).

use crate::audio::{Sfx, play};
use crate::data::*;
use crate::draw::*;
use crate::map::*;
use crate::npc_art::*;
use crate::progression::*;
use crate::run::{Phase, Run, Visit, Ware};
use crate::ui;
use macroquad::prelude::*;


/// What a screen wants to say in the toast line.
pub type Say = Option<String>;

/// `deck_open` is set when a shop's deck button is pressed.
pub fn frame(run: &mut Run, mouse: Vec2, click: bool, time: f32, deck_open: &mut bool) -> Say {
    // The boxes stand on the map; every other screen is a page of his.
    if run.phase == Phase::Stops {
        draw_map();
    } else {
        ui::page();
    }
    ui::bar(false);
    let say = match run.phase {
        Phase::Maiden => maiden(run, mouse, click),
        Phase::Prize | Phase::PactPrize => prize(run, mouse, click),
        Phase::BossArtifact => boss_artifact(run, mouse, click),
        Phase::Stops => stops(run, mouse, click, time),
        Phase::Visit => visit(run, mouse, click, deck_open),
        Phase::Battle | Phase::Over => None,
    };
    if run.phase == Phase::Visit && run.visit().is_some_and(|v| v.npc.is_shop()) {
        for (part, at, r) in shop_strips(&run.artifacts) {
            artifact_tips(part, at, r, mouse);
        }
    } else {
        artifact_tips(&run.artifacts, strip_origin(run.phase), 13.0, mouse);
    }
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
            let w = ui::width(a.text(), 15.0).max(ui::bold_width(a.name(), 17.0)) + 28.0;
            let b = Rect::new((c.x - 10.0).min(VIEW_W - w - 6.0), c.y + r + 6.0, w, 50.0);
            ui::note(b, 1.0);
            ui::bold(a.name(), b.x + 14.0, b.y + 21.0, 17.0, ui::TITLE);
            text(a.text(), b.x + 14.0, b.y + 39.0, 15.0, INK);
        }
    }
}

/// What you can spend, in the corner of the bar.
fn crystals(run: &Run) {
    gem(vec2(27.0, 570.0), 12.0, Color::new(0.6, 0.9, 1.0, 1.0));
    ui::bold(&run.crystals.to_string(), 45.0, 579.0, 26.0, INK);
    text_c("crystals", 63.0, 602.0, 15.0, WOOD);
}

/// Words on the long slot of the bar, from `x0` to `x1`.
fn on_bar(x0: f32, x1: f32, line: &str, size: f32, y: f32) {
    let w = ui::width(line, size);
    let size = if w > x1 - x0 { size * (x1 - x0) / w } else { size };
    text_c(line, (x0 + x1) / 2.0, y, size, INK);
}

/// The deck, from `y0` down to the bar. Returns the card clicked, if `usable`
/// allows it. Full cards when they fit in the room there is, short ones when not.
fn deck_grid(run: &Run, mouse: Vec2, click: bool, y0: f32, usable: &dyn Fn(usize) -> bool, picking: bool) -> Option<usize> {
    let mut hit = None;
    let mut over = None;
    let n = run.deck.len();
    let room = 556.0 - y0;
    let rows = n.div_ceil(10).max(1);
    let (w, h, dy) = if rows as f32 * 97.0 <= room {
        // Few cards leave room for bigger ones.
        let w = if n <= 9 && room > 112.0 { 82.0 } else { 73.0 };
        (w, w * ui::CARD.y / ui::CARD.x, w * ui::CARD.y / ui::CARD.x + 4.0)
    } else {
        (74.0, 50.0, (room / rows as f32).min(54.0))
    };
    let cols = if w > 80.0 { 9 } else { 10 };
    let dx = 776.0 / cols as f32;
    for (d, card) in run.deck.iter().enumerate() {
        let r = Rect::new(12.0 + (dx - w) / 2.0 + (d % cols) as f32 * dx, y0 + (d / cols) as f32 * dy, w, h);
        let ok = !picking || usable(d);
        let hover = r.contains(mouse);
        draw_card(card, r, ok, picking && ok && hover);
        if hover {
            over = Some((d, r));
            if picking && ok && click {
                play(Sfx::CardPick);
                hit = Some(d);
            }
        }
    }
    if let Some((d, r)) = over {
        ui::card_note(&run.deck[d], vec2(r.x + r.w / 2.0, r.y - 4.0));
    }
    hit
}

/// The deck on a page of its own, opened from the shops, the pause board and
/// the results.
/// Returns true when it is closed.
pub fn deck_page(run: &Run, mouse: Vec2, click: bool) -> bool {
    ui::page();
    ui::bar(false);
    ui::title("Your deck", 400.0, 58.0, 34.0);
    text_c(&format!("{} cards. Point at one to read it.", run.deck.len()), 400.0, 88.0, 17.0, WOOD);
    crystals(run);
    on_bar(170.0, 560.0, "Runes stay on a card for the whole run.", 16.0, 606.0);
    let back = button(Rect::new(610.0, 582.0, 150.0, 40.0), "Back", mouse, click, true);
    deck_grid(run, mouse, false, 108.0, &|_| true, false);
    back || is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::D)
}

/// A choice you can click: frame, icon, name, words. Returns true on click.
fn choice(r: Rect, name: &str, words: &str, mouse: Vec2, click: bool, on: bool, chosen: bool, icon: impl FnOnce(Vec2)) -> bool {
    let hover = on && r.contains(mouse);
    ui::frame(r, hover, chosen);
    icon(vec2(r.x + r.w / 2.0, r.y + 50.0));
    ui::bold_fit(name, r.x + r.w / 2.0, r.y + 105.0, 19.0, r.w - 22.0, ui::TITLE);
    text_wrap(words, r.x + r.w / 2.0, r.y + 124.0, r.w - 24.0, 15.5, INK, false);
    if !on {
        draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.1, 0.1, 0.1, 0.45));
    }
    if hover && click {
        play(Sfx::CardPick);
    }
    hover && click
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
            x += ui::width(&n, font) + 7.0;
        }
    }
}

fn skulls(danger: u8, x: f32, y: f32) {
    for i in 0..3 {
        let on = if i < danger { WHITE } else { Color::new(0.30, 0.24, 0.18, 0.30) };
        ui::sign("skull", vec2(x + i as f32 * 18.0, y), 16.0, on);
    }
}

/// Portrait, name and line of a character, in a panel on the left.
fn portrait(n: Npc) {
    let r = Rect::new(14.0, 58.0, 220.0, 212.0);
    panel(r);
    draw_npc(n, vec2(r.x + 110.0, r.y + 78.0), 38.0);
    ui::bold_c(n.name(), r.x + 110.0, r.y + 146.0, 21.0, ui::TITLE);
    text_wrap(n.greeting(), r.x + 110.0, r.y + 164.0, 194.0, 15.0, INK, false);
}

// ---------------------------------------------------------------- maiden

fn maiden(run: &mut Run, mouse: Vec2, click: bool) -> Say {
    let title = if run.stage == 0 { "Before the first stage" } else { "The boss is down" };
    ui::title(title, 400.0, 44.0, 28.0);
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
    ui::bold("Your Summoner", 280.0, 350.0, 19.0, ui::TITLE);
    text(&format!("Health {}", m.summoner.hp as i32), 280.0, 376.0, 17.0, INK);
    text(&format!("Damage {}  range {}", m.summoner.dmg as i32, m.summoner.range as i32), 280.0, 398.0, 17.0, INK);
    text(&format!("Draws {} Arcana every 5\u{a0}s", m.summoner_draw), 280.0, 420.0, 17.0, INK);
    crystals(run);
    on_bar(170.0, 760.0, "Pick one gift. She comes back after each boss.", 19.0, 608.0);
    if let Some(i) = take {
        run.take_path(i);
    }
    None
}

// ---------------------------------------------------------------- prizes

fn prize(run: &mut Run, mouse: Vec2, click: bool) -> Say {
    let s = run.summary.clone();
    let extra = run.phase == Phase::PactPrize;
    ui::title(&if extra { "The witch keeps her word".to_string() } else { format!("Stage {} clear", s.stage) }, 400.0, 44.0, 28.0);
    // Crystals.
    panel(Rect::new(14.0, 58.0, 220.0, 212.0));
    let cap = if s.interest_capped { "Interest (at the cap)" } else { "Interest (20%)" };
    let mut rows = vec![(cap, s.interest), ("Unspent Arcana", s.crystallized), ("Battle fervor +20%", s.fervor), ("Left in the wells", s.uncollected)];
    if s.plunder > 0 {
        rows.push(("The Pirates' loot", s.plunder));
    }
    if s.pact > 0 {
        rows.push(("Pact kept", s.pact));
    }
    let step = [24.0, 22.0, 18.5][rows.len().saturating_sub(4).min(2)];
    let right = |v: String, y: f32, size: f32| {
        ui::bold(&v, 220.0 - ui::bold_width(&v, size), y, size, INK);
    };
    for (i, (k, v)) in rows.iter().enumerate() {
        let y = 84.0 + i as f32 * step;
        text(k, 27.0, y, 16.0, INK);
        right(format!("+{v}"), y, 16.0);
    }
    draw_line(27.0, 184.0, 220.0, 184.0, 1.5, WOOD);
    ui::bold("Crystals gained", 27.0, 206.0, 17.0, ui::TITLE);
    right(format!("+{}", s.total), 206.0, 20.0);
    ui::sign("skull", vec2(35.0, 227.0), 16.0, WHITE);
    text(&format!("{} kills, {} Arcana spent", s.kills, s.spent), 48.0, 232.0, 15.0, INK);
    ui::sign("star", vec2(35.0, 248.0), 16.0, WHITE);
    text(&format!("Score so far: {}", run.collected), 48.0, 253.0, 15.0, INK);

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
            Prize::Card(k) => ui::card_icon(*k, c, 66.0),
            Prize::Rune { tier, stat } => ui::rune(*tier, *stat, c, if *tier == 2 { 62.0 } else { 56.0 }),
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
    ui::bold(&header, 16.0, 328.0, 18.0, if pending.is_some() { ui::RED } else { ui::TITLE });
    let hit = deck_grid(run, mouse, click, 338.0, &|d| run.rune_fits(d), pending.is_some());
    crystals(run);
    on_bar(170.0, 580.0, if pending.is_some() { "Pick a card, or another prize" } else { "Pick one prize" }, 19.0, 608.0);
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
    } else if button(Rect::new(610.0, 582.0, 150.0, 40.0), "Take nothing", mouse, click, true) {
        run.skip_prize();
    }
    say
}

fn boss_artifact(run: &mut Run, mouse: Vec2, click: bool) -> Say {
    let boss = boss_of(run.stage - 1).map(|b| b.name()).unwrap_or("boss");
    ui::title(&format!("The {boss} falls"), 400.0, 48.0, 32.0);
    text_c("Take one thing it leaves behind", 400.0, 76.0, 18.0, INK);
    if let Some(b) = boss_of(run.stage - 1) {
        draw_monster(b, vec2(400.0, 126.0), 28.0, -0.05, false);
    }
    let mut take = None;
    for (i, a) in run.boss_choices().iter().enumerate() {
        let r = Rect::new(56.0 + i as f32 * 236.0, 168.0, 216.0, 192.0);
        if choice(r, a.name(), a.text(), mouse, click, true, false, |c| draw_artifact(*a, c, 32.0)) {
            take = Some(i);
        }
    }
    if !run.artifacts.is_empty() {
        text("You have:", 24.0, 408.0, 17.0, INK);
    }
    artifact_strip(&run.artifacts, vec2(114.0, 402.0), 13.0);
    artifact_tips(&run.artifacts, vec2(114.0, 402.0), 13.0, mouse);
    crystals(run);
    if let Some(i) = take {
        run.take_boss_artifact(Some(i));
    } else if button(Rect::new(335.0, 582.0, 260.0, 40.0), &format!("Take {BOSS_SKIP_CRYSTALS} crystals instead"), mouse, click, true) {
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
        for (g, col) in [(3.0, INK), (0.0, if hover { GILT } else { Color::new(0.90, 0.80, 0.56, 1.0) })] {
            draw_triangle(c + side * (44.0 + g), c - side * (44.0 + g), tip + bob + d * g, col);
        }
        ui::frame(r, hover, false);
        // Everyone on this path, side by side.
        let k = route.npcs.len() as f32;
        for (j, n) in route.npcs.iter().enumerate() {
            let cx = r.x + r.w / 2.0 + (j as f32 - (k - 1.0) / 2.0) * 55.0;
            draw_npc(*n, vec2(cx, r.y + 36.0), 14.0);
            ui::bold_c(n.name(), cx, r.y + 66.0, 13.0, ui::TITLE);
        }
        draw_line(r.x + 10.0, r.y + 74.0, r.x + r.w - 10.0, r.y + 74.0, 1.5, WOOD);
        monsters(&route.plan, r.x + 10.0, r.y + 97.0, 0.75, 14.0, INK);
        skulls(route.danger, r.x + r.w / 2.0 - 18.0, r.y + 117.0);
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
        ui::note(Rect::new(4.0, 5.0, w, 42.0), 0.9);
    }
    artifact_strip(&run.artifacts, strip_origin(run.phase), 13.0);

    crystals(run);
    let boss = boss_of(run.stage).map(|b| format!(", the {}", b.name())).unwrap_or_default();
    ui::bold_fit(&format!("Where to? Next is stage {} of {}: {}{boss}", run.stage + 1, run.stages(), run.maps[run.stage].name), 465.0, 598.0, 19.0, 590.0, INK);
    let line = told.unwrap_or("You meet everyone in the box you pick. More skulls, heavier monsters.".into());
    on_bar(165.0, 765.0, &line, 15.0, 619.0);
    if let Some(i) = go {
        run.take_route(i);
    }
    None
}

// ------------------------------------------------------------ characters

fn visit(run: &mut Run, mouse: Vec2, click: bool, deck_open: &mut bool) -> Say {
    let Some(v) = run.visit().cloned() else { return None };
    if run.visits.len() > 1 {
        path_tabs(run, mouse, click);
    } else {
        ui::title(&format!("{}: {}", v.npc.name(), v.npc.trade()), 400.0, 44.0, 27.0);
    }
    portrait(v.npc);
    let say = if v.npc.is_shop() { shop(run, &v, mouse, click, deck_open) } else { favour(run, &v, mouse, click) };
    next_bar(run, mouse, click);
    say
}

// The shop's shelf: three rows of three, right of the portrait (change 28).
const SHELF: Vec2 = Vec2::new(246.0, 56.0);
const SHELF_COLS: usize = 3;
const TILE: Vec2 = Vec2::new(174.0, 135.0);
const TILE_STEP: Vec2 = Vec2::new(184.0, 164.0);

fn shelf_rect(i: usize) -> Rect {
    let at = SHELF + TILE_STEP * vec2((i % SHELF_COLS) as f32, (i / SHELF_COLS) as f32);
    Rect::new(at.x, at.y, TILE.x, TILE.y)
}

/// Your artifacts in the column under a shopkeeper, seven to a row.
fn shop_strips(list: &[Artifact]) -> impl Iterator<Item = (&[Artifact], Vec2, f32)> {
    list.chunks(7).enumerate().map(|(row, part)| (part, vec2(30.0, 340.0 + row as f32 * 29.0), 11.5))
}

/// Nine things for sale. Your deck is behind a button, on a page of its own.
fn shop(run: &mut Run, v: &Visit, mouse: Vec2, click: bool, deck_open: &mut bool) -> Say {
    let mut say = None;
    let mut read = None;
    let have = |k: CardKind| run.deck.iter().filter(|c| c.kind == k).count();
    let mut bought = None;
    for (i, ware) in v.wares.iter().enumerate() {
        let r = shelf_rect(i);
        let Some(ware) = ware else {
            let all = Rect::new(r.x, r.y, r.w, r.h + 24.0);
            draw_rectangle(all.x, all.y, all.w, all.h, Color::new(0.35, 0.22, 0.10, 0.16));
            draw_rectangle_lines(all.x, all.y, all.w, all.h, 2.0, Color::new(0.35, 0.22, 0.10, 0.35));
            text_c("Sold", all.x + all.w / 2.0, all.y + all.h / 2.0 + 6.0, 20.0, WOOD);
            continue;
        };
        let hover = r.contains(mouse);
        ui::frame(r, hover, false);
        let c = vec2(r.x + r.w / 2.0, r.y + 36.0);
        // What the deck would tell you about this one, now that it is put away.
        let owned = match ware {
            Ware::Card(k) => {
                ui::card_icon(*k, c, 52.0);
                if hover {
                    read = Some(*k);
                }
                let n = have(k.base_form());
                match (k.is_evolution(), n) {
                    (true, 0) => format!("no {} yet", k.base_form().name()),
                    (true, n) => format!("{n} {}{}", k.base_form().name(), if n == 1 { "" } else { "s" }),
                    (false, 0) => "new".to_string(),
                    (false, n) => format!("you have {n}"),
                }
            }
            Ware::Artifact(a) => {
                draw_artifact(*a, c, 23.0);
                String::new()
            }
        };
        ui::bold_fit(ware.name(), c.x, r.y + 80.0, 18.0, r.w - 20.0, ui::TITLE);
        text_wrap(ware.text(), c.x, r.y + 96.0, r.w - 18.0, 14.5, INK, false);
        price_tag(r, ware.price(), run.crystals >= ware.price(), &owned);
        if hover && click {
            bought = Some((i, *ware));
        }
    }
    if let Some((i, ware)) = bought {
        play(Sfx::CardPick);
        say = Some(if run.buy(i) { format!("You buy the {}", ware.name()) } else { "Not enough crystals".to_string() });
    }

    // The column on the left: your deck, your artifacts, and the numbers of
    // the card under the pointer.
    let b = Rect::new(14.0, 278.0, 220.0, 38.0);
    let label = format!("Your deck: {} cards", run.deck.len());
    if button(b, &label, mouse, click, true) || is_key_pressed(KeyCode::D) {
        *deck_open = true;
    }
    for (part, at, r) in shop_strips(&run.artifacts) {
        artifact_strip(part, at, r);
    }
    match read {
        Some(k) => ui::card_note(&Card::new(k), vec2(124.0, 524.0)),
        None if v.npc == Npc::Centaur => {
            text_wrap("Play one on a matching hero in battle. It lasts for the stage, then the card is back in your deck.", 124.0, 466.0, 204.0, 15.0, WOOD, false);
        }
        None if v.npc != Npc::Dealer => {
            text_wrap("Point at a card to read its numbers.", 124.0, 481.0, 204.0, 15.0, WOOD, false);
        }
        None => {}
    }
    say
}

/// The old lady and the witch.
fn favour(run: &mut Run, v: &Visit, mouse: Vec2, click: bool) -> Say {
    let mut say = None;
    artifact_strip(&run.artifacts, strip_origin(run.phase), 13.0);
    let mut picking = false;
    let mut header = format!("Your deck ({} cards)", run.deck.len());
    match v.npc {
        Npc::OldLady => {
            let price = run.remove_price();
            let afford = run.crystals >= price;
            picking = afford;
            panel(Rect::new(252.0, 66.0, 534.0, 180.0));
                ui::bold("Pick a spell to leave behind", 270.0, 96.0, 19.0, ui::TITLE);
                text_wrap(
                    "It leaves your deck for the rest of the run, so your better cards come up sooner. The price rises each time.",
                    270.0,
                    122.0,
                    496.0,
                    17.0,
                    INK,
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
        _ => {}
    }

    ui::bold(&header, 16.0, 328.0, 18.0, if picking { ui::RED } else { ui::TITLE });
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
    say
}

/// What comes next, and the button that takes you there.
fn next_bar(run: &mut Run, mouse: Vec2, click: bool) {
    crystals(run);
    let mut line = format!("Next: stage {} of {}", run.stage + 1, run.stages());
    if let Some(p) = run.pact {
        line += &format!(", with {}", p.curse.name());
    }
    text(&line, 170.0, 593.0, 16.0, INK);
    monsters(&run.plan, 170.0, 612.0, 0.85, 16.0, INK);
    // The button walks you past everyone once; only then does it start the stage.
    let r = Rect::new(560.0, 581.0, 206.0, 42.0);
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
        ui::frame(r, hover, here);
        draw_npc(v.npc, vec2(r.x + 30.0, r.y + 23.0), 11.0);
        ui::bold(v.npc.name(), r.x + 56.0, r.y + 20.0, 17.0, ui::TITLE);
        text(v.npc.trade(), r.x + 56.0, r.y + 36.0, 14.0, INK);
        if v.seen && !here {
            text("seen", r.x + r.w - 38.0, r.y + 18.0, 13.0, WOOD);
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

/// The price under a ware, with a word on its right side about what you own.
fn price_tag(r: Rect, price: i32, afford: bool, owned: &str) {
    let b = Rect::new(r.x, r.y + r.h + 2.0, r.w, 22.0);
    ui::plaque(b, "", None, vec2(-1.0, -1.0), false, true);
    let x = if owned.is_empty() { b.x + b.w / 2.0 } else { b.x + 38.0 };
    text(owned, b.x + b.w - 12.0 - ui::width(owned, 14.0), b.y + 16.0, 14.0, WOOD);
    gem(vec2(x - 20.0, b.y + 11.0), 8.0, Color::new(0.6, 0.9, 1.0, 1.0));
    ui::bold(&price.to_string(), x - 7.0, b.y + 17.0, 17.0, if afford { INK } else { ui::RED });
}
