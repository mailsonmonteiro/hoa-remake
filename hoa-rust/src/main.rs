//! Heroes of Arcana, Rust remake. First playable slice.

mod alchemy;
mod alchemy_art;
mod alchemy_table;
mod jester;
mod jester_art;
mod ambient;
mod audio;
mod battle;
mod between;
mod data;
mod draw;
mod map;
mod npc_art;
mod npc_pics;
mod npc_table;
mod progression;
mod prop_art;
mod rng;
mod run;
mod scenery;
mod sound_ui;
mod sprites;
mod stage_file;
mod stages;
mod ui;
mod ui_art;
#[cfg(all(feature = "shots", not(target_arch = "wasm32")))]
mod shots;
mod ground;
mod hero_sheets;
mod json;
mod monster_sheets;
mod monsters;
mod waves_table;
#[cfg(test)]
mod sim_tests;
#[cfg(test)]
mod alchemy_tests;
#[cfg(test)]
mod jester_tests;

use audio::{Sfx, Track, play};
use battle::{Outcome, UnitKind};
use data::*;
use draw::*;
use macroquad::prelude::*;
use map::*;
use run::{Phase, Run};

fn window_conf() -> Conf {
    Conf {
        window_title: "Heroes of Arcana".to_owned(),
        window_width: VIEW_W as i32,
        window_height: VIEW_H as i32,
        high_dpi: true,
        ..Default::default()
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Title,
    Play,
    Results,
}

struct App {
    screen: Screen,
    run: Option<Run>,
    selected_card: Option<usize>,
    selected_hero: Option<u32>,
    paused: bool,
    fast: bool,
    /// The pause board is up. It goes away when you click past it, so you can
    /// still place cards with the time stopped.
    board: bool,
    /// The restart button was pressed once.
    sure: bool,
    deck_open: bool,
    help: bool,
    toast: Option<(String, f32)>,
    end_timer: f32,
    time: f32,
    /// The screen between stages showing now, and since when.
    phase_seen: Option<((Phase, usize), f32)>,
}

impl App {
    fn new() -> Self {
        App {
            screen: Screen::Title,
            run: None,
            selected_card: None,
            selected_hero: None,
            paused: false,
            fast: false,
            board: false,
            sure: false,
            deck_open: false,
            help: false,
            toast: None,
            end_timer: 0.0,
            time: 0.0,
            phase_seen: None,
        }
    }

    /// The land to show: the run's, or the original map before one.
    fn land(&self) -> &'static stages::StageMap {
        self.run.as_ref().map(|r| r.land).unwrap_or(stages::first())
    }

    fn new_run(&mut self) {
        let seed = (miniquad::date::now() * 1000.0) as u64;
        self.play(Run::new(seed));
    }

    fn play(&mut self, run: Run) {
        self.run = Some(run);
        self.screen = Screen::Play;
        self.selected_card = None;
        self.selected_hero = None;
        self.paused = false;
        self.sure = false;
        self.deck_open = false;
        self.end_timer = 0.0;
    }

    fn set_pause(&mut self, on: bool) {
        self.paused = on;
        self.board = on;
        self.sure = false;
    }
}

/// The music for what's on screen. Silence once a stage is decided, so its
/// closing sound stands alone; the menu music comes back with the prizes.
fn track(app: &App) -> Option<Track> {
    let battle = app.run.as_ref().filter(|r| app.screen == Screen::Play && r.phase == Phase::Battle);
    let Some((run, b)) = battle.and_then(|r| r.battle.as_ref().map(|b| (r, b))) else {
        return Some(Track::Menu);
    };
    if b.outcome.is_some() {
        return None;
    }
    // The boss brings its own music when it walks in, and keeps it to the end.
    match boss_of(run.stage) {
        Some(boss) if b.boss_waiting.is_none() => Some(Track::Boss(boss)),
        _ => Some(Track::Battle),
    }
}

// Over the seven slots of the bar.
const HAND_X: f32 = 134.0;
const HAND_Y: f32 = 529.0;
const CARD_W: f32 = ui::CARD.x;
const CARD_H: f32 = ui::CARD.y;
const CARD_GAP: f32 = 8.3;

/// The pause board.
const PAUSE: Rect = Rect::new(250.0, 110.0, 300.0, 264.0);

fn hand_rect(i: usize, selected: bool) -> Rect {
    Rect::new(HAND_X + i as f32 * (CARD_W + CARD_GAP), HAND_Y - if selected { 14.0 } else { 0.0 }, CARD_W, CARD_H)
}

/// The discard button, just above the card you picked.
fn discard_rect(i: usize) -> Rect {
    let c = hand_rect(i, true);
    Rect::new(c.x - 3.0, c.y - 28.0, c.w + 6.0, 23.0)
}

/// The buttons over a clicked unit: upgrade on the left, sacrifice on the
/// right. The Summoner can't be sacrificed, so it only has the first.
fn unit_buttons(pos: Vec2, summoner: bool) -> (Rect, Option<Rect>) {
    let (w, h, gap) = (112.0, 24.0, 5.0);
    let full = if summoner { w } else { w * 2.0 + gap };
    let x = (pos.x - full / 2.0).clamp(4.0, FIELD_W - full - 4.0);
    // Below the unit when there's no room above it.
    let y = if pos.y - 54.0 < 54.0 { pos.y + 28.0 } else { pos.y - 54.0 };
    (Rect::new(x, y, w, h), (!summoner).then(|| Rect::new(x + w + gap, y, w, h)))
}

/// What the next level gives, in the words of the button's tip.
fn upgrade_tip(u: &battle::Unit) -> String {
    let mut next = u.clone();
    next.level_up();
    let mut s = format!("Full heal, health {:.0} to {:.0}", u.max_hp, next.max_hp);
    if let UnitKind::Hero(CardKind::Jester) = u.kind {
        let of = |u: &battle::Unit| jester::roll_text(CardKind::Jester, u.dmg, u.spread).unwrap_or_default();
        s += &format!(", damage {} becomes {}", of(u), of(&next));
    } else if next.dmg != u.dmg {
        s += &format!(", damage {} to {}", fmt_num(u.dmg), fmt_num(next.dmg));
    }
    if next.range != u.range {
        s += &format!(", range {:.0} to {:.0}", u.range, next.range);
    }
    if next.delay != u.delay {
        s += &format!(", wait {:.2} to {:.2} s", u.delay, next.delay);
    }
    match u.kind {
        UnitKind::Hero(CardKind::Barbarian) => s += &format!(", stun {} to {} s", fmt_num(u.stun_s), fmt_num(next.stun_s)),
        UnitKind::Hero(CardKind::Hunter) => s += &format!(", critical x{:.2} to x{:.2}", u.crit_x, next.crit_x),
        _ => {}
    }
    s
}

const BLIT_VERTEX: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
varying lowp vec2 uv;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1);
    uv = texcoord;
}
"#;

const BLIT_FRAGMENT: &str = r#"#version 100
varying lowp vec2 uv;
uniform sampler2D Texture;
void main() {
    gl_FragColor = vec4(texture2D(Texture, uv).rgb, 1.0);
}
"#;

#[macroquad::main(window_conf)]
async fn main() {
    let target = render_target(VIEW_W as u32 * 2, VIEW_H as u32 * 2);
    target.texture.set_filter(FilterMode::Linear);
    let mut cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, VIEW_W, VIEW_H));
    cam.render_target = Some(target.clone());

    // The scene is drawn into `target` with alpha blending, which leaves the
    // target's alpha below 1 wherever something see-through was drawn. Copy it
    // to the screen fully opaque, or those spots would show the black behind.
    let blit = load_material(
        ShaderSource::Glsl { vertex: BLIT_VERTEX, fragment: BLIT_FRAGMENT },
        MaterialParams { pipeline_params: PipelineParams { color_blend: None, ..Default::default() }, ..Default::default() },
    )
    .ok();

    ui::init();
    let mut app = App::new();
    let mut sound = audio::Player::new((miniquad::date::now() * 1000.0) as u64);
    let mut sound_ui = sound_ui::SoundUi::default();
    #[cfg(all(feature = "shots", not(target_arch = "wasm32")))]
    let (names, mut shot) = (shots::names(), (0usize, 0u32));

    loop {
        #[cfg(all(feature = "shots", not(target_arch = "wasm32")))]
        {
            if shot.1 == 12 {
                let dir = std::env::var("HOA_SHOTS").unwrap_or("/tmp".into());
                target.texture.get_texture_data().export_png(&format!("{dir}/{}.png", &names[shot.0]));
                shot = (shot.0 + 1, 0);
                if shot.0 == names.len() {
                    std::process::exit(0);
                }
            }
            if shot.1 == 0 {
                shots::setup(&mut app, &names[shot.0]);
            }
            // $HOA_STAY keeps the first one open, to try it by hand.
            shot.1 += if shot.1 > 0 && shots::stay() { 0 } else { 1 };
        }
        let scale = f32::min(screen_width() / VIEW_W, screen_height() / VIEW_H);
        let ox = (screen_width() - VIEW_W * scale) * 0.5;
        let oy = (screen_height() - VIEW_H * scale) * 0.5;
        let (mx, my) = mouse_position();
        let mouse = vec2((mx - ox) / scale, (my - oy) / scale);
        #[cfg(all(feature = "shots", not(target_arch = "wasm32")))]
        let mouse = shots::mouse(&names[shot.0]).filter(|_| !shots::stay()).unwrap_or(mouse);
        let click = is_mouse_button_pressed(MouseButton::Left);
        let rclick = is_mouse_button_pressed(MouseButton::Right);
        let in_battle = app.screen == Screen::Play && !app.deck_open && app.run.as_ref().is_some_and(|r| r.phase == Phase::Battle);
        let click = if audio::Player::has_sound() { sound_ui.input(&mut sound, in_battle, mouse, click) } else { click };
        let dt = get_frame_time().min(1.0 / 20.0);
        app.time += dt;
        match stage_file::waiting() {
            Some(Ok(map)) => {
                app.play(Run::on((miniquad::date::now() * 1000.0) as u64, vec![map; STAGES.len()]));
                app.toast = Some((format!("Every stage is {}", map.name), 3.0));
            }
            Some(Err(why)) => app.toast = Some((why, 6.0)),
            None => {}
        }
        ambient::set_land(app.land());
        ambient::tick(dt);
        if is_key_pressed(KeyCode::M) {
            let on = ambient::toggle();
            app.toast = Some((format!("Map motion {}", if on { "on" } else { "off" }), 1.5));
        }

        set_camera(&cam);
        clear_background(BLACK);

        match app.screen {
            Screen::Title => title_screen(&mut app, mouse, click),
            Screen::Play => play_screen(&mut app, mouse, click, rclick, dt),
            Screen::Results => results_screen(&mut app, mouse, click),
        }
        if audio::Player::has_sound() {
            sound_ui.draw(sound.settings, in_battle, mouse);
        }
        let quiet = in_battle && app.paused;
        sound.frame(get_time(), track(&app), quiet, in_battle && app.fast);

        if let Some((msg, t)) = app.toast.as_mut() {
            *t -= dt;
            let a = t.clamp(0.0, 1.0);
            let w = ui::width(msg, 18.0) + 36.0;
            ui::note(Rect::new(400.0 - w / 2.0, 462.0, w, 34.0), a);
            text_c(msg, 400.0, 485.0, 18.0, Color::new(INK.r, INK.g, INK.b, a));
            if *t <= 0.0 {
                app.toast = None;
            }
        }

        set_default_camera();
        clear_background(Color::new(0.06, 0.05, 0.04, 1.0));
        if let Some(m) = &blit {
            gl_use_material(m);
        }
        draw_texture_ex(
            &target.texture,
            ox,
            oy,
            WHITE,
            DrawTextureParams { dest_size: Some(vec2(VIEW_W * scale, VIEW_H * scale)), flip_y: true, ..Default::default() },
        );
        gl_use_default_material();
        next_frame().await;
    }
}

// ------------------------------------------------------------------ title

const HELP: [&str; 9] = [
    "Protect your Summoner. If it falls, the run ends.",
    "Click a card, then click the field to summon a hero or cast a spell.",
    "Clerics must stand on an empty Arcana well (the glowing circles).",
    "Monsters come from 6 spots around the map and go for the nearest unit.",
    "Click a hero to upgrade it with Arcana (or press U), or to sacrifice it for +50 (or right-click).",
    "Unspent Arcana turns into crystals, with 20% more for battle fervor. Wells pay no extra.",
    "Clear 9 stages, with a boss at 3, 6 and 9. Score: every crystal you collect.",
    "Pick a card and press Discard (or D) to put it under your deck and draw another. Jesters throw it.",
    "Keys: 1-7 cards, Esc cancel, Space pause, F/S speed 20x, N start, M map motion, Q sound off.",
];

fn title_screen(app: &mut App, mouse: Vec2, click: bool) {
    if app.help {
        ui::page();
        ui::title("How to play", 400.0, 66.0, 38.0);
        ui::board(Rect::new(40.0, 96.0, 720.0, 430.0));
        let mut y = 146.0;
        for (i, l) in HELP.iter().enumerate() {
            ui::bold(&format!("{}", i + 1), 74.0, y, 19.0, ui::RED);
            y = text_wrap(l, 98.0, y, 620.0, 19.0, INK, true) + 14.0;
        }
        if button(Rect::new(310.0, 556.0, 180.0, 50.0), "Back", mouse, click, true) || is_key_pressed(KeyCode::Escape) {
            app.help = false;
        }
        return;
    }
    draw_map();
    ui::pic("title_border", Rect::new(-9.0, -9.0, VIEW_W + 18.0, VIEW_H + 17.0), WHITE);
    ui::sign("logo", vec2(300.0, 150.0), 262.0, WHITE);
    // The heroes, evolved ones behind, on the edge of the board.
    let cast = [
        (CardKind::Hunter, 88.0, 420.0, 96.0),
        (CardKind::Barbarian, 268.0, 412.0, 104.0),
        (CardKind::FireMage, 452.0, 430.0, 100.0),
        (CardKind::Archer, 176.0, 470.0, 124.0),
        (CardKind::Warrior, 358.0, 474.0, 126.0),
        (CardKind::Mage, 540.0, 520.0, 136.0),
        (CardKind::Cleric, 60.0, 494.0, 112.0),
    ];
    for (i, (k, x, y, h)) in cast.into_iter().enumerate() {
        let bob = (app.time * 2.4 + i as f32 * 1.3).sin() * 2.5;
        ui::big_hero(UnitKind::Hero(k), vec2(x, y + bob), h);
    }
    if button(Rect::new(212.0, 552.0, 180.0, 56.0), "Play", mouse, click, true) {
        app.new_run();
    }
    if button(Rect::new(410.0, 558.0, 160.0, 44.0), "How to play", mouse, click, true) {
        app.help = true;
    }
}

// ---------------------------------------------------------------- results

fn results_screen(app: &mut App, mouse: Vec2, click: bool) {
    let Some(run) = app.run.as_ref() else {
        app.screen = Screen::Title;
        return;
    };
    if app.deck_open {
        app.deck_open = !between::deck_page(run, mouse, click);
        return;
    }
    ui::page();
    let won = run.result == Some(Outcome::Won);
    ui::board(Rect::new(180.0, 50.0, 440.0, 420.0));
    ui::title(if won { "Victory!" } else { "You lose" }, 400.0, 116.0, 42.0);
    text_c(if won { "The wells are safe" } else { "The Summoner fell" }, 400.0, 148.0, 20.0, WOOD);
    let cleared = if won { run.stages() } else { run.stage };
    let rows = [
        ("star", "Score (crystals collected)", run.collected.to_string()),
        ("skull", "Stages cleared", format!("{cleared} / {}", run.stages())),
        ("artifact", "Artifacts found", run.artifacts.len().to_string()),
        ("gem", "Crystals left unspent", run.crystals.to_string()),
        ("card_back", "Cards in deck", run.deck.len().to_string()),
    ];
    for (i, (icon, k, v)) in rows.iter().enumerate() {
        let y = 194.0 + i as f32 * 32.0;
        let c = vec2(232.0, y - 6.0);
        match *icon {
            "artifact" => npc_art::draw_artifact(run.artifacts.first().copied().unwrap_or(progression::Artifact::FullChalice), c, 10.0),
            "gem" => npc_art::gem(c, 9.0, Color::new(0.6, 0.9, 1.0, 1.0)),
            _ => ui::sign(icon, c, 22.0, WHITE),
        }
        text(k, 254.0, y, 19.0, INK);
        ui::bold(v, 574.0 - ui::bold_width(v, 20.0), y, 20.0, INK);
    }
    ui::divider(400.0, 346.0, 360.0);
    let mut go = None;
    for (i, (icon, label)) in [("round_map", "Title"), ("round_restart", "New run"), ("round_deck", "Your deck")].into_iter().enumerate() {
        let c = vec2(290.0 + i as f32 * 110.0, 388.0);
        if ui::round(icon, c, 54.0, mouse, click) {
            go = Some(i);
        }
        ui::bold_c(label, c.x, c.y + 44.0, 15.0, ui::TITLE);
    }
    for (i, k) in [CardKind::Archer, CardKind::Warrior, CardKind::Mage, CardKind::Cleric].into_iter().enumerate() {
        let bob = if won { (app.time * 5.0 + i as f32).sin().abs() * 8.0 } else { 0.0 };
        ui::big_hero(UnitKind::Hero(k), vec2(205.0 + i as f32 * 130.0, 606.0 - bob), 104.0);
    }
    match go {
        Some(0) => app.screen = Screen::Title,
        Some(1) => app.new_run(),
        Some(_) => app.deck_open = true,
        None => {}
    }
}

// ------------------------------------------------------------------- play

fn play_screen(app: &mut App, mouse: Vec2, click: bool, rclick: bool, dt: f32) {
    let Some(run) = app.run.as_mut() else { return };
    // A new screen ignores clicks for a moment, so a double click on a prize
    // doesn't also pick a box on the map.
    if app.phase_seen.map(|(p, _)| p) != Some((run.phase, run.at)) {
        app.phase_seen = Some(((run.phase, run.at), app.time));
    }
    let fresh = app.phase_seen.map(|(_, t)| app.time - t < 0.35).unwrap_or(false);
    let click = click && !fresh;
    if app.deck_open {
        app.deck_open = !between::deck_page(run, mouse, click);
        // Its Back button lies over a shop's Start stage: a double click on
        // one shouldn't press the other.
        if !app.deck_open {
            app.phase_seen = Some(((run.phase, run.at), app.time));
        }
        return;
    }
    if run.phase == Phase::Battle {
        battle_frame(app, mouse, click, rclick, dt);
    } else if let Some(say) = between::frame(run, mouse, click, app.time, &mut app.deck_open) {
        app.toast = Some((say, 2.0));
    }
}

fn battle_frame(app: &mut App, mouse: Vec2, mut click: bool, rclick: bool, dt: f32) {
    // ---- keyboard
    if is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::P) {
        app.set_pause(!app.paused);
    }
    if is_key_pressed(KeyCode::F) || is_key_pressed(KeyCode::S) {
        app.fast = !app.fast;
    }
    if is_key_pressed(KeyCode::Escape) {
        app.selected_card = None;
        app.selected_hero = None;
        app.board = false;
    }
    // The board keeps clicks on it to itself; one past it puts it away.
    let board_click = click && app.paused && app.board && PAUSE.contains(mouse);
    if board_click {
        click = false;
    } else if click && app.paused && app.board {
        app.board = false;
        if mouse.y < HAND_Y {
            click = false;
        }
    }
    let keys = [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4, KeyCode::Key5, KeyCode::Key6, KeyCode::Key7];

    let run = app.run.as_mut().unwrap();
    let stage = run.stage;
    let stages = run.stages();
    let crystals = run.crystals;
    let artifacts = run.artifacts.clone();
    let pact = run.pact;
    let b = run.battle.as_mut().unwrap();

    for (i, k) in keys.iter().enumerate() {
        if is_key_pressed(*k) && i < b.hand.len() {
            app.selected_card = if app.selected_card == Some(i) { None } else { Some(i) };
            app.selected_hero = None;
            app.board = false;
            play(Sfx::CardPick);
        }
    }
    if (is_key_pressed(KeyCode::N) || is_key_pressed(KeyCode::Enter)) && b.outcome.is_none() {
        b.start();
    }
    if let Some(i) = app.selected_card {
        if i >= b.hand.len() {
            app.selected_card = None;
        }
    }

    // ---- draw world: ground, wells, then props and actors by where their feet are
    ambient::draw_ground();
    draw_spawn_marks(&b.map.spawns, app.time);
    let cleric_selected = app.selected_card.map(|i| b.hand[i].kind == CardKind::Cleric).unwrap_or(false);
    for (i, r) in b.rings.iter().enumerate() {
        let occupied = b.ring_occupied(i);
        draw_ring(i, r, occupied, cleric_selected && !occupied);
    }
    alchemy_art::draw_puddles(&b.alchemy, app.time);
    let mut actors: Vec<(Vec2, f32, bool)> = Vec::new();
    let mut drawables: Vec<(f32, u8, usize)> = Vec::new();
    for (i, u) in b.units.iter().enumerate() {
        actors.push((u.pos, u.radius(), false));
        // A hero's position is its feet (as in the original).
        drawables.push((u.pos.y, 0, i));
    }
    for (i, e) in b.enemies.iter().enumerate() {
        actors.push((e.pos, e.radius(), true));
        drawables.push((e.pos.y + e.radius() * 0.8, 1, i));
    }
    ambient::update_cover(&actors);
    for i in 0..ambient::prop_count() {
        drawables.push((ambient::prop_foot_y(i), 2, i));
    }
    drawables.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, kind, i) in drawables {
        match kind {
            0 => {
                let u = &b.units[i];
                let target = u
                    .target
                    .and_then(|id| b.enemies.iter().find(|e| e.id == id && e.hp > 0.0))
                    .map(|e| e.pos);
                let drawing = u.ring.map(|r| b.rings[r].arcana > 0).unwrap_or(false);
                draw_unit(u, app.selected_hero == Some(u.id), target, drawing, app.time);
                alchemy_art::draw_mix(&b.alchemy, u);
            }
            1 => {
                let e = &b.enemies[i];
                let target = e.target.and_then(|id| b.units.iter().find(|u| u.id == id)).map(|u| u.pos);
                draw_enemy(e, target, b.mods.monster_speed);
            }
            _ => ambient::draw_prop(i),
        }
    }
    for p in &b.projectiles {
        draw_projectile(p, app.time);
    }
    alchemy_art::draw_flasks(&b.alchemy, app.time);
    for e in &b.effects {
        draw_effect(e);
    }
    ambient::draw_sky();

    // ---- the button for the first wave (drawn further down, over the map)
    if click && !b.started && b.outcome.is_none() && start_button().distance(mouse) < 27.0 {
        b.start();
        click = false;
    }

    // ---- top bar
    // The land's name makes way for the boss's.
    let place = if b.enemies.iter().any(|e| e.kind.is_boss()) { "" } else { &b.map.name };
    let mut line = format!("Stage {}/{}  {place}", stage + 1, stages);
    if let Some(p) = pact {
        line += &format!("   Pact: {}", p.curse.name());
    }
    let money = crystals.to_string();
    let w = ui::bold_width(&line, 16.0) + ui::bold_width(&money, 16.0) + 58.0;
    ui::plaque(Rect::new(4.0, 4.0, w, 27.0), "", None, vec2(-1.0, -1.0), false, true);
    ui::bold(&line, 14.0, 23.0, 16.0, INK);
    npc_art::gem(vec2(w - ui::bold_width(&money, 16.0) - 18.0, 17.5), 7.5, Color::new(0.6, 0.9, 1.0, 1.0));
    ui::bold(&money, w - ui::bold_width(&money, 16.0) - 6.0, 23.0, 16.0, INK);
    between::artifact_strip(&artifacts, vec2(17.0, 46.0), 9.5);
    if let Some(boss) = b.enemies.iter().find(|e| e.kind.is_boss()) {
        text_outline(boss.kind.name(), 455.0, 20.0, 20.0, PARCHMENT);
        ui::gauge(Rect::new(330.0, 26.0, 250.0, 19.0), boss.hp / boss.max_hp, Color::new(0.82, 0.14, 0.12, 1.0));
    }
    // The sound buttons (sound_ui.rs) are left of these two.
    let pause_c = vec2(VIEW_W - 24.0, 24.0);
    if app.paused {
        draw_circle(pause_c.x, pause_c.y, 22.0, GILT);
    }
    if ui::round("round_pause", pause_c, 38.0, mouse, click) {
        app.paused = !app.paused;
        app.board = app.paused;
        app.sure = false;
        click = false;
    }
    let speed_c = vec2(VIEW_W - 68.0, 24.0);
    if ui::round(if app.fast { "round_speed_2" } else { "round_speed_1" }, speed_c, 38.0, mouse, click) {
        app.fast = !app.fast;
        click = false;
    }
    text_outline(if app.fast { "20x" } else { "1x" }, speed_c.x, speed_c.y + 29.0, 13.0, WHITE);

    // ---- bottom bar
    ui::bar(true);
    ui::sign("flame", vec2(20.0, 555.0), 25.0, WHITE);
    ui::bold(&b.arcana.to_string(), 34.0, 563.0, 23.0, INK);
    if b.arcana < 1000 {
        text("Arcana", 112.0 - ui::width("Arcana", 12.0), 562.0, 12.0, WOOD);
    }
    ui::sign("hourglass", vec2(20.0, 581.0), 19.0, WHITE);
    let next = if !b.started {
        "ready?".to_string()
    } else if b.rows_left() > 0 {
        format!("next {:.0}s", b.call_next.max(0.0))
    } else {
        "all called".to_string()
    };
    text(&next, 32.0, 586.0, 14.0, INK);
    let wave = format!("{}/{}", b.current_wave(), b.waves_total());
    ui::bold(&wave, 112.0 - ui::bold_width(&wave, 14.0), 586.0, 14.0, INK);
    ui::sign("card_back", vec2(20.0, 602.0), 17.0, WHITE);
    let draw_info = if b.deck.is_empty() {
        "deck empty".to_string()
    } else if b.hand.len() >= HAND_MAX {
        format!("{}, hand full", b.deck.len())
    } else {
        format!("{}, draw in {:.0}s", b.deck.len(), b.draw_timer.max(0.0))
    };
    text(&draw_info, 32.0, 607.0, 14.0, INK);
    // How much of the stage has come, with his skull at the front.
    let frac = if b.total_enemies > 0 { b.spawned as f32 / b.total_enemies as f32 } else { 1.0 };
    ui::gauge(Rect::new(8.0, 617.0, 110.0, 14.0), frac, Color::new(0.80, 0.20, 0.14, 1.0));
    ui::sign("skull", vec2(13.0 + 100.0 * frac, 624.0), 17.0, WHITE);

    // ---- hand
    let mut hovered_card = None;
    for i in 0..b.hand.len() {
        let sel = app.selected_card == Some(i);
        let r = hand_rect(i, sel);
        if r.contains(mouse) {
            hovered_card = Some(i);
        }
        let mut shown = b.hand[i].clone();
        shown.cost_delta += b.cost_of(&b.hand[i]) - b.hand[i].cost();
        draw_card(&shown, r, b.can_afford(&b.hand[i]), sel);
    }

    // ---- ghost of the selected card
    let in_field = mouse.y < FIELD_H && mouse.x >= 0.0 && mouse.x < FIELD_W;
    if let (Some(i), true) = (app.selected_card, in_field) {
        let card = &b.hand[i];
        if card.kind.is_hero() {
            // The preview is the hero itself, drawn by the same code and at
            // the same point (the spot play_card will use), so the hero lands
            // exactly where the preview shows it.
            let kind = UnitKind::Hero(card.kind);
            const HERO_RADIUS: f32 = 12.0; // Unit::radius() for heroes
            match b.hero_spot(card, mouse) {
                Ok(p) => {
                    let st = card.hero_stats();
                    if st.range > 0.0 {
                        draw_range(p, st.range, 0.08, 0.6);
                    }
                    if !sprites::draw_ghost(kind, p, HERO_RADIUS, true) {
                        draw_circle(p.x, p.y, 13.0, Color::new(0.4, 1.0, 0.4, 0.5));
                    }
                }
                Err(_) => {
                    if !sprites::draw_ghost(kind, mouse, HERO_RADIUS, false) {
                        draw_circle(mouse.x, mouse.y, 13.0, Color::new(1.0, 0.3, 0.3, 0.5));
                    }
                }
            }
        } else if card.kind.is_evolution() {
            // Every hero it fits glows; the one under the pointer shows the
            // reach it would have.
            let on = b.evolve_target(card.kind, mouse);
            for ui in b.evolvable(card.kind) {
                let u = &b.units[ui];
                let r = u.radius() + 9.0 + (app.time * 5.0).sin() * 2.0;
                draw_ellipse(u.pos.x, u.pos.y, r, r * PERSPECTIVE, 0.0, Color::new(1.0, 0.8, 0.25, if on == Some(ui) { 0.45 } else { 0.2 }));
                draw_ellipse_lines(u.pos.x, u.pos.y, r, r * PERSPECTIVE, 0.0, if on == Some(ui) { 4.0 } else { 2.5 }, GILT);
            }
            match on {
                Some(ui) => {
                    let mut next = b.units[ui].clone();
                    next.evolve(card.kind);
                    draw_range(next.pos, next.range, 0.08, 0.6);
                }
                None => draw_circle_lines(mouse.x, mouse.y, 10.0, 2.0, GILT),
            }
        } else if card.kind == CardKind::Thunder {
            // Thunder strikes a monster: 100 px around the one under the cursor.
            match b.thunder_target(mouse) {
                Some(ti) => {
                    let c = b.enemies[ti].pos;
                    draw_circle(c.x, c.y, 100.0, Color::new(1.0, 0.95, 0.4, 0.15));
                    draw_circle_lines(c.x, c.y, 100.0, 2.0, Color::new(1.0, 0.95, 0.4, 0.8));
                    draw_circle_lines(c.x, c.y, b.enemies[ti].radius() + 6.0, 3.0, Color::new(1.0, 1.0, 0.6, 1.0));
                }
                None => draw_circle_lines(mouse.x, mouse.y, 10.0, 2.0, Color::new(1.0, 0.95, 0.4, 0.8)),
            }
        } else if let Some(ui) = b.spell_target(mouse) {
            let u = &b.units[ui];
            draw_circle_lines(u.pos.x, u.pos.y, u.radius() + 8.0, 3.0, spell_color(card.kind));
        } else {
            draw_circle_lines(mouse.x, mouse.y, 10.0, 2.0, spell_color(card.kind));
        }
    }

    // ---- the picked card's discard button
    let mut discard_clicked = false;
    if let Some(i) = app.selected_card {
        let r = discard_rect(i);
        let label = if b.deck.is_empty() {
            "Deck empty".to_string()
        } else if b.discard_wait > 0.0 {
            format!("Wait {:.0}s", b.discard_wait.ceil())
        } else {
            "Discard (D)".to_string()
        };
        discard_clicked = click && r.contains(mouse);
        if button(r, &label, mouse, click, b.can_discard()) || is_key_pressed(KeyCode::D) {
            let name = b.hand[i].kind.name();
            let flying = b.projectiles.len();
            if b.discard(i) {
                let how = if b.projectiles.len() > flying { "is thrown, then goes under" } else { "goes under" };
                app.toast = Some((format!("{name} {how} the deck. You draw {}.", b.hand[i].kind.name()), 2.0));
                app.selected_card = None;
            }
        }
    }

    // ---- selected unit's upgrade and sacrifice buttons
    let mut sac_clicked = false;
    if let Some(id) = app.selected_hero {
        if let Some(idx) = b.units.iter().position(|u| u.id == id) {
            let (up, sac) = unit_buttons(b.units[idx].pos, b.units[idx].is_summoner());
            let price = b.units[idx].upgrade_price();
            let label = price.map(|p| format!("Upgrade {p}")).unwrap_or("Top level".into());
            let pressed = ui::plaque(up, &label, Some("sign_upgrade"), mouse, click, b.can_upgrade(idx));
            if up.contains(mouse) && price.is_some() {
                let tip = upgrade_tip(&b.units[idx]);
                let w = ui::width(&tip, 15.0) + 28.0;
                let x = (up.x + up.w / 2.0 - w / 2.0).clamp(4.0, FIELD_W - w - 4.0);
                let y = if up.y < 40.0 { up.y + up.h + 5.0 } else { up.y - 35.0 };
                ui::note(Rect::new(x, y, w, 30.0), 1.0);
                text(&tip, x + 14.0, y + 20.0, 15.0, INK);
            }
            // A click on a button never reaches the field behind it.
            sac_clicked = click && (up.contains(mouse) || sac.is_some_and(|r| r.contains(mouse)));
            if pressed || is_key_pressed(KeyCode::U) {
                if !b.upgrade(idx) && price.is_some() {
                    app.toast = Some(("Not enough Arcana".into(), 2.0));
                }
            } else if sac_clicked && b.outcome.is_none() && price.is_some_and(|p| b.arcana < p) && up.contains(mouse) {
                app.toast = Some(("Not enough Arcana".into(), 2.0));
            }
            if let Some(r) = sac {
                if ui::plaque(r, &format!("Sacrifice +{}", b.mods.sacrifice), Some("sign_sacrifice"), mouse, click, b.outcome.is_none()) {
                    b.sacrifice(idx);
                    app.selected_hero = None;
                }
            }
        } else {
            app.selected_hero = None;
        }
    }

    // ---- clicks
    if b.outcome.is_none() && !sac_clicked && !discard_clicked {
        if click {
            if let Some(i) = hovered_card {
                app.selected_card = if app.selected_card == Some(i) { None } else { Some(i) };
                app.selected_hero = None;
                play(Sfx::CardPick);
            } else if in_field {
                if let Some(i) = app.selected_card {
                    let kind = b.hand[i].kind;
                    match b.play_card(i, mouse) {
                        Ok(()) => {
                            // Keep Thunder selected while it still has charges.
                            let still = kind == CardKind::Thunder && b.hand.get(i).map(|c| c.kind) == Some(CardKind::Thunder);
                            if !still {
                                app.selected_card = None;
                            }
                        }
                        Err(e) => app.toast = Some((e, 2.0)),
                    }
                } else if let Some(hi) = b.unit_at(mouse) {
                    let id = b.units[hi].id;
                    app.selected_hero = if app.selected_hero == Some(id) { None } else { Some(id) };
                } else {
                    app.selected_hero = None;
                }
            }
        }
        if rclick {
            if app.selected_card.is_some() {
                app.selected_card = None;
            } else if in_field {
                if let Some(hi) = b.hero_at(mouse) {
                    b.sacrifice(hi);
                    app.selected_hero = None;
                }
            }
        }
    }

    // ---- simulate
    if !app.paused {
        let steps = if app.fast { 20 } else { 1 };
        for _ in 0..steps {
            b.update(dt);
        }
    }
    if !b.started && b.outcome.is_none() && !(app.paused && app.board) {
        let r = start_board();
        ui::note(r, 0.96);
        ui::bold("Time stands still", r.x + 74.0, r.y + 27.0, 22.0, ui::TITLE);
        text("Play cards now if you like, then press", r.x + 74.0, r.y + 46.0, 15.0, INK);
        text("the button (or N) for the first wave.", r.x + 74.0, r.y + 61.0, 15.0, INK);
        let c = start_button();
        if c.distance(mouse) < 27.0 {
            draw_circle(c.x, c.y, 31.0, Color::new(1.0, 0.82, 0.25, 0.75));
        }
        ui::sign("first_wave", c, 50.0, WHITE);
    }
    // A card explains itself while the pointer is on it.
    if let (Some(i), None) = (hovered_card, b.outcome) {
        if let Some(c) = b.hand.get(i) {
            let sel = app.selected_card == Some(i);
            let r = hand_rect(i, sel);
            let mut shown = c.clone();
            shown.cost_delta += b.cost_of(c) - c.cost();
            ui::card_note(&shown, vec2(r.x + r.w / 2.0, r.y - if sel { 32.0 } else { 6.0 }));
        }
    }

    between::artifact_tips(&artifacts, vec2(17.0, 46.0), 9.5, mouse);

    // ---- pause board
    if app.paused && b.outcome.is_none() {
        if !app.board {
            let r = Rect::new(660.0, 62.0, 134.0, 26.0);
            ui::plaque(r, "Paused (Space)", None, vec2(-1.0, -1.0), false, true);
        } else {
            match pause_board(mouse, board_click, app.sure) {
                Some(0) => {
                    let on = ambient::toggle();
                    app.toast = Some((format!("Map motion {}", if on { "on" } else { "off" }), 1.5));
                }
                Some(1) => {
                    app.paused = false;
                    app.board = false;
                }
                Some(2) if app.sure => {
                    app.new_run();
                    return;
                }
                Some(2) => app.sure = true,
                Some(_) => app.deck_open = true,
                None => {}
            }
        }
    }

    // ---- stage end banner
    if let Some(outcome) = b.outcome {
        app.end_timer += dt;
        app.selected_card = None;
        app.selected_hero = None;
        let r = Rect::new(250.0, 130.0, 300.0, 230.0);
        ui::board(r);
        if outcome == Outcome::Won {
            ui::title("Stage Clear", 400.0, 190.0, 36.0);
            let rows = [
                ("skull", format!("{} monsters down", b.kills)),
                ("flame", format!("{} Arcana left", b.arcana)),
                ("orb_arcana", format!("{} still in the wells", b.ring_arcana_left())),
            ];
            for (i, (icon, words)) in rows.iter().enumerate() {
                let y = 226.0 + i as f32 * 32.0;
                ui::sign(icon, vec2(310.0, y), 24.0, WHITE);
                text(words, 332.0, y + 6.0, 19.0, INK);
            }
            ui::divider(400.0, 326.0, 230.0);
        } else {
            ui::title("You lose", 400.0, 196.0, 38.0);
            text_c("The Summoner fell.", 400.0, 236.0, 20.0, INK);
            text_c("The run is over.", 400.0, 260.0, 20.0, INK);
            ui::sign("skull", vec2(400.0, 298.0), 28.0, WHITE);
        }
        if app.end_timer > 2.2 {
            app.end_timer = 0.0;
            run.finish_stage();
            if run.result.is_some() {
                app.screen = Screen::Results;
                if run.result == Some(Outcome::Won) {
                    play(Sfx::Victory);
                }
            }
        }
    }
}

/// The board before the first wave, and the button on it.
fn start_board() -> Rect {
    Rect::new(244.0, 50.0, 330.0, 76.0)
}

fn start_button() -> Vec2 {
    let r = start_board();
    vec2(r.x + 40.0, r.y + r.h / 2.0)
}

/// His pause board: map motion, resume, restart (asks once) and the deck.
/// Returns the button clicked.
fn pause_board(mouse: Vec2, click: bool, sure: bool) -> Option<usize> {
    let r = PAUSE;
    ui::board(r);
    ui::title("Pause", r.x + r.w / 2.0, r.y + 74.0, 44.0);
    let mut hit = None;
    let restart = if sure { "Sure?" } else { "Restart" };
    for (i, (icon, label)) in [("round_map", "Motion"), ("round_resume", "Resume"), ("round_restart", restart), ("round_deck", "Deck")].into_iter().enumerate() {
        let c = vec2(r.x + 55.0 + i as f32 * 63.0, r.y + 128.0);
        if ui::round(icon, c, 48.0, mouse, click) {
            hit = Some(i);
        }
        ui::bold_c(label, c.x, c.y + 42.0, 15.0, if sure && i == 2 { ui::RED } else { ui::TITLE });
    }
    ui::divider(r.x + r.w / 2.0, r.y + 190.0, 230.0);
    text_c("Click past the board to place cards", r.x + r.w / 2.0, r.y + 216.0, 15.0, WOOD);
    text_c("while time stands still.", r.x + r.w / 2.0, r.y + 232.0, 15.0, WOOD);
    hit
}
