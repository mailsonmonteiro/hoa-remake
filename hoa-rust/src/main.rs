//! Heroes of Arcana, Rust remake. First playable slice.

mod ambient;
mod battle;
mod data;
mod draw;
mod map;
mod rng;
mod run;
mod scenery;
mod sprites;
mod hero_sheets;
mod waves_table;
#[cfg(test)]
mod sim_tests;

use battle::{Outcome, UnitKind};
use data::*;
use draw::*;
use macroquad::prelude::*;
use map::*;
use run::{Offer, Run};

fn window_conf() -> Conf {
    Conf {
        window_title: "Heroes of Arcana".to_owned(),
        window_width: VIEW_W as i32,
        window_height: VIEW_H as i32,
        high_dpi: true,
        ..Default::default()
    }
}

#[derive(PartialEq)]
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
    rune_slot: Option<usize>,
    paused: bool,
    fast: bool,
    toast: Option<(String, f32)>,
    end_timer: f32,
    time: f32,
}

impl App {
    fn new() -> Self {
        App {
            screen: Screen::Title,
            run: None,
            selected_card: None,
            selected_hero: None,
            rune_slot: None,
            paused: false,
            fast: false,
            toast: None,
            end_timer: 0.0,
            time: 0.0,
        }
    }

    fn new_run(&mut self) {
        let seed = (miniquad::date::now() * 1000.0) as u64;
        self.run = Some(Run::new(seed));
        self.screen = Screen::Play;
        self.selected_card = None;
        self.selected_hero = None;
        self.rune_slot = None;
        self.paused = false;
        self.end_timer = 0.0;
    }
}

const HAND_X: f32 = 158.0;
const HAND_Y: f32 = 528.0;
const CARD_W: f32 = 84.0;
const CARD_H: f32 = 110.0;
const CARD_GAP: f32 = 4.0;

fn hand_rect(i: usize, selected: bool) -> Rect {
    Rect::new(HAND_X + i as f32 * (CARD_W + CARD_GAP), HAND_Y - if selected { 14.0 } else { 0.0 }, CARD_W, CARD_H)
}

fn sacrifice_rect(pos: Vec2) -> Rect {
    Rect::new(pos.x - 52.0, pos.y - 50.0, 104.0, 22.0)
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

    let mut app = App::new();
    let obstacles = obstacles();

    loop {
        let scale = f32::min(screen_width() / VIEW_W, screen_height() / VIEW_H);
        let ox = (screen_width() - VIEW_W * scale) * 0.5;
        let oy = (screen_height() - VIEW_H * scale) * 0.5;
        let (mx, my) = mouse_position();
        let mouse = vec2((mx - ox) / scale, (my - oy) / scale);
        let click = is_mouse_button_pressed(MouseButton::Left);
        let rclick = is_mouse_button_pressed(MouseButton::Right);
        let dt = get_frame_time().min(1.0 / 20.0);
        app.time += dt;
        ambient::tick(&obstacles, dt);
        if is_key_pressed(KeyCode::M) {
            let on = ambient::toggle();
            app.toast = Some((format!("Map motion {}", if on { "on" } else { "off" }), 1.5));
        }

        set_camera(&cam);
        clear_background(BLACK);

        match app.screen {
            Screen::Title => title_screen(&mut app, &obstacles, mouse, click),
            Screen::Play => play_screen(&mut app, &obstacles, mouse, click, rclick, dt),
            Screen::Results => results_screen(&mut app, &obstacles, mouse, click),
        }

        if let Some((msg, t)) = app.toast.as_mut() {
            *t -= dt;
            let a = t.clamp(0.0, 1.0);
            let m = measure_text(&*msg, None, 20, 1.0);
            let r = Rect::new(400.0 - m.width / 2.0 - 12.0, 470.0, m.width + 24.0, 30.0);
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.1, 0.07, 0.05, 0.8 * a));
            text_c(&*msg, 400.0, 491.0, 20.0, Color::new(1.0, 0.9, 0.7, a));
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

fn title_screen(app: &mut App, obstacles: &[Obstacle], mouse: Vec2, click: bool) {
    draw_map(obstacles, app.time);
    draw_rectangle(0.0, 0.0, VIEW_W, VIEW_H, Color::new(0.03, 0.06, 0.12, 0.55));
    draw_rectangle(0.0, FIELD_H, VIEW_W, VIEW_H - FIELD_H, WOOD_DARK);
    text_outline("heroes of", 400.0, 120.0, 40.0, Color::new(0.85, 0.94, 1.0, 1.0));
    text_outline("ARCANA", 400.0, 190.0, 88.0, Color::new(0.55, 0.80, 1.0, 1.0));
    text_c("Rust remake  ·  first playable", 400.0, 222.0, 20.0, Color::new(0.85, 0.9, 1.0, 1.0));

    let lines = [
        "Protect your Summoner. If it falls, the run ends.",
        "Click a card, then click the field to summon a hero or cast a spell.",
        "Clerics must stand on an empty Arcana well (the glowing circles).",
        "Monsters come from 6 spots around the map and go for the nearest unit.",
        "Click a hero to sacrifice it for +50 Arcana (or right-click it).",
        "Unspent Arcana turns into crystals. Crystals buy runes and cards.",
        "Clear 8 stages. Your score is every crystal you collected.",
        "Keys: 1-7 cards, Esc cancel, Space pause, F/S speed 20x, N start, M map motion.",
    ];
    for (i, l) in lines.iter().enumerate() {
        text_c(l, 400.0, 262.0 + i as f32 * 25.0, 19.0, Color::new(0.95, 0.93, 0.85, 1.0));
    }
    // A few heroes for decoration.
    for (i, k) in [UnitKind::Hero(CardKind::Archer), UnitKind::Hero(CardKind::Warrior), UnitKind::Summoner,
                   UnitKind::Hero(CardKind::Mage), UnitKind::Hero(CardKind::Cleric)].iter().enumerate() {
        let x = 240.0 + i as f32 * 80.0;
        let bob = (app.time * 3.0 + i as f32).sin() * 3.0;
        draw_hero_icon(*k, vec2(x, 470.0 + bob), 18.0, vec2(0.0, 1.0), 0.0);
    }
    if button(Rect::new(310.0, 548.0, 180.0, 48.0), "Start run", mouse, click, true) {
        app.new_run();
    }
}

// ---------------------------------------------------------------- results

fn results_screen(app: &mut App, obstacles: &[Obstacle], mouse: Vec2, click: bool) {
    draw_map(obstacles, app.time);
    draw_rectangle(0.0, FIELD_H, VIEW_W, VIEW_H - FIELD_H, WOOD_DARK);
    let Some(run) = app.run.as_ref() else {
        app.screen = Screen::Title;
        return;
    };
    let won = run.result == Some(Outcome::Won);
    panel(Rect::new(200.0, 110.0, 400.0, 330.0));
    text_c(if won { "Victory!" } else { "The Summoner fell" }, 400.0, 165.0, 40.0, INK);
    text_c("Run results", 400.0, 195.0, 20.0, WOOD);
    let cleared = if won { run.stages() } else { run.stage };
    let rows = [
        ("Score (crystals collected)", run.collected.to_string()),
        ("Stages cleared", format!("{cleared} / {}", run.stages())),
        ("Challenge level", run.challenge.to_string()),
        ("Crystals left unspent", run.crystals.to_string()),
        ("Cards in deck", run.deck.len().to_string()),
    ];
    for (i, (k, v)) in rows.iter().enumerate() {
        let y = 240.0 + i as f32 * 30.0;
        text(k, 230.0, y, 20.0, INK);
        let m = measure_text(v, None, 22, 1.0);
        text(v, 570.0 - m.width, y, 22.0, INK);
    }
    if button(Rect::new(310.0, 470.0, 180.0, 46.0), "New run", mouse, click, true) {
        app.new_run();
    }
    if button(Rect::new(330.0, 560.0, 140.0, 34.0), "Title", mouse, click, true) {
        app.screen = Screen::Title;
    }
}

// ------------------------------------------------------------------- play

fn play_screen(app: &mut App, obstacles: &[Obstacle], mouse: Vec2, click: bool, rclick: bool, dt: f32) {
    let in_battle = app.run.as_ref().map(|r| r.battle.is_some()).unwrap_or(false);
    if in_battle {
        battle_frame(app, mouse, click, rclick, dt);
    } else {
        shop_frame(app, obstacles, mouse, click);
    }
}

fn battle_frame(app: &mut App, mouse: Vec2, mut click: bool, rclick: bool, dt: f32) {
    // ---- keyboard
    if is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::P) {
        app.paused = !app.paused;
    }
    if is_key_pressed(KeyCode::F) || is_key_pressed(KeyCode::S) {
        app.fast = !app.fast;
    }
    if is_key_pressed(KeyCode::Escape) {
        app.selected_card = None;
        app.selected_hero = None;
    }
    let keys = [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4, KeyCode::Key5, KeyCode::Key6, KeyCode::Key7];

    let run = app.run.as_mut().unwrap();
    let stage = run.stage;
    let stages = run.stages();
    let crystals = run.crystals;
    let challenge = run.challenge;
    let b = run.battle.as_mut().unwrap();

    for (i, k) in keys.iter().enumerate() {
        if is_key_pressed(*k) && i < b.hand.len() {
            app.selected_card = if app.selected_card == Some(i) { None } else { Some(i) };
            app.selected_hero = None;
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
    draw_spawn_marks(app.time);
    let cleric_selected = app.selected_card.map(|i| b.hand[i].kind == CardKind::Cleric).unwrap_or(false);
    for (i, r) in b.rings.iter().enumerate() {
        let occupied = b.ring_occupied(i);
        draw_ring(i, r, occupied, cleric_selected && !occupied);
    }
    let mut actors: Vec<(Vec2, f32, bool)> = Vec::new();
    let mut drawables: Vec<(f32, u8, usize)> = Vec::new();
    for (i, u) in b.units.iter().enumerate() {
        actors.push((u.pos, u.radius(), false));
        drawables.push((u.pos.y + u.radius() * 0.8, 0, i));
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
            }
            1 => draw_enemy(&b.enemies[i]),
            _ => ambient::draw_prop(i),
        }
    }
    for p in &b.projectiles {
        draw_projectile(p);
    }
    for e in &b.effects {
        draw_effect(e);
    }
    ambient::draw_sky();

    // ---- top bar
    draw_rectangle(0.0, 0.0, 330.0, 26.0, Color::new(0.1, 0.07, 0.05, 0.6));
    text(&format!("Stage {}/{}   Crystals {}   Challenge {}", stage + 1, stages, crystals, challenge), 8.0, 18.0, 18.0, PARCHMENT);
    let pause_r = Rect::new(VIEW_W - 50.0, 6.0, 42.0, 28.0);
    let fast_r = Rect::new(VIEW_W - 100.0, 6.0, 44.0, 28.0);
    if button(pause_r, if app.paused { ">" } else { "II" }, mouse, click, true) {
        app.paused = !app.paused;
        click = false;
    }
    if button(fast_r, if app.fast { "20x" } else { "1x" }, mouse, click, true) {
        app.fast = !app.fast;
        click = false;
    }

    // ---- bottom panel
    draw_rectangle(0.0, FIELD_H, VIEW_W, VIEW_H - FIELD_H, WOOD);
    draw_rectangle(0.0, FIELD_H, VIEW_W, 4.0, WOOD_DARK);
    draw_rectangle(4.0, FIELD_H + 6.0, 146.0, 100.0, PARCHMENT);
    draw_rectangle_lines(4.0, FIELD_H + 6.0, 146.0, 100.0, 2.0, INK);
    draw_circle(22.0, FIELD_H + 27.0, 10.0, ARCANE);
    draw_circle(19.0, FIELD_H + 24.0, 3.0, WHITE);
    text(&format!("{}", b.arcana), 38.0, FIELD_H + 35.0, 28.0, INK);
    text("Arcana", 96.0, FIELD_H + 33.0, 16.0, WOOD);
    text(&format!("Wave {}/{}", b.current_wave(), b.waves_total()), 12.0, FIELD_H + 54.0, 18.0, INK);
    let wave_r = Rect::new(92.0, FIELD_H + 40.0, 54.0, 20.0);
    if !b.started {
        text("ready?", 12.0, FIELD_H + 71.0, 16.0, WOOD);
        if button(wave_r, "Start", mouse, click, b.outcome.is_none()) {
            b.start();
            click = false;
        }
    } else if b.rows_left() > 0 {
        text(&format!("next group {:.0}s", b.call_next.max(0.0)), 12.0, FIELD_H + 71.0, 16.0, WOOD);
    } else {
        text("all called", 12.0, FIELD_H + 71.0, 16.0, WOOD);
    }
    // Skull progress bar.
    let frac = if b.total_enemies > 0 { b.spawned as f32 / b.total_enemies as f32 } else { 1.0 };
    draw_rectangle(12.0, FIELD_H + 78.0, 130.0, 8.0, Color::new(0.3, 0.2, 0.15, 1.0));
    draw_rectangle(12.0, FIELD_H + 78.0, 130.0 * frac, 8.0, Color::new(0.75, 0.2, 0.2, 1.0));
    draw_circle(12.0 + 130.0 * frac, FIELD_H + 82.0, 6.0, WHITE);
    draw_circle(10.5 + 130.0 * frac, FIELD_H + 81.0, 1.5, INK);
    draw_circle(13.5 + 130.0 * frac, FIELD_H + 81.0, 1.5, INK);
    let draw_info = if b.deck.is_empty() {
        "deck empty".to_string()
    } else if b.hand.len() >= HAND_MAX {
        format!("deck {} · hand full", b.deck.len())
    } else {
        format!("deck {} · draw {:.0}s", b.deck.len(), b.draw_timer.max(0.0))
    };
    text(&draw_info, 12.0, FIELD_H + 100.0, 15.0, WOOD);

    // ---- hand
    let mut hovered_card = None;
    for i in 0..b.hand.len() {
        let sel = app.selected_card == Some(i);
        let r = hand_rect(i, sel);
        if r.contains(mouse) {
            hovered_card = Some(i);
        }
        draw_card(&b.hand[i], r, b.can_afford(&b.hand[i]), sel);
        text(&format!("{}", i + 1), r.x + r.w - 12.0, r.y + r.h - 4.0, 13.0, WOOD);
    }

    // ---- ghost of the selected card
    let in_field = mouse.y < FIELD_H && mouse.x >= 0.0 && mouse.x < FIELD_W;
    if let (Some(i), true) = (app.selected_card, in_field) {
        let card = &b.hand[i];
        if card.kind.is_hero() {
            match b.hero_spot(card, mouse) {
                Ok(p) => {
                    let st = card.hero_stats();
                    if st.range > 0.0 {
                        draw_range(p, st.range, 0.08, 0.6);
                    }
                    draw_circle(p.x, p.y, 13.0, Color::new(0.4, 1.0, 0.4, 0.5));
                }
                Err(_) => {
                    draw_circle(mouse.x, mouse.y, 13.0, Color::new(1.0, 0.3, 0.3, 0.5));
                }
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

    // ---- selected hero's sacrifice button
    let mut sac_clicked = false;
    if let Some(id) = app.selected_hero {
        if let Some(idx) = b.units.iter().position(|u| u.id == id) {
            let r = sacrifice_rect(b.units[idx].pos);
            if button(r, &format!("Sacrifice +{SACRIFICE_ARCANA}"), mouse, click, b.outcome.is_none()) {
                b.sacrifice(idx);
                app.selected_hero = None;
                sac_clicked = true;
            }
        } else {
            app.selected_hero = None;
        }
    }

    // ---- clicks
    if b.outcome.is_none() && !sac_clicked {
        if click {
            if let Some(i) = hovered_card {
                app.selected_card = if app.selected_card == Some(i) { None } else { Some(i) };
                app.selected_hero = None;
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
                } else if let Some(hi) = b.hero_at(mouse) {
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
    } else {
        draw_rectangle(0.0, 0.0, FIELD_W, FIELD_H, Color::new(0.0, 0.0, 0.0, 0.35));
        text_outline("Paused", 400.0, 250.0, 48.0, PARCHMENT);
        text_c("Space or the button to resume", 400.0, 282.0, 20.0, PARCHMENT);
    }
    if !b.started && b.outcome.is_none() {
        draw_rectangle(0.0, 214.0, FIELD_W, 70.0, Color::new(0.05, 0.04, 0.03, 0.55));
        text_outline("Time stands still", 400.0, 246.0, 32.0, PARCHMENT);
        text_c("Play cards now if you like, then press Start (or N) for the first wave", 400.0, 272.0, 18.0, PARCHMENT);
    }

    // ---- stage end banner
    if let Some(outcome) = b.outcome {
        app.end_timer += dt;
        app.selected_card = None;
        app.selected_hero = None;
        draw_rectangle(0.0, 200.0, FIELD_W, 100.0, Color::new(0.05, 0.04, 0.03, 0.7));
        let (title, sub) = match outcome {
            Outcome::Won => ("Stage cleared!", format!("{} Arcana left · {} in the rings", b.arcana, b.ring_arcana_left())),
            Outcome::Lost => ("The Summoner fell", "The run is over".to_string()),
        };
        text_outline(title, 400.0, 250.0, 44.0, if outcome == Outcome::Won { GILT } else { Color::new(1.0, 0.5, 0.45, 1.0) });
        text_c(&sub, 400.0, 282.0, 20.0, PARCHMENT);
        if app.end_timer > 2.2 {
            app.end_timer = 0.0;
            run.finish_stage();
            if run.result.is_some() {
                app.screen = Screen::Results;
            }
        }
    }
}

// ------------------------------------------------------------------- shop

fn shop_frame(app: &mut App, obstacles: &[Obstacle], mouse: Vec2, click: bool) {
    let run = app.run.as_mut().unwrap();
    draw_map(obstacles, app.time);
    draw_rectangle(0.0, 0.0, VIEW_W, VIEW_H, Color::new(0.05, 0.04, 0.03, 0.55));
    draw_rectangle(0.0, FIELD_H, VIEW_W, VIEW_H - FIELD_H, WOOD_DARK);

    text_outline(&format!("Stage {} cleared", run.summary.stage), 400.0, 40.0, 34.0, GILT);

    // Summary.
    panel(Rect::new(14.0, 60.0, 216.0, 196.0));
    let s = &run.summary;
    let mut rows = vec![
        ("Interest (20%)", s.interest),
        ("Crystallized Arcana", s.crystallized),
        ("Uncollected (rings)", s.uncollected),
    ];
    if s.challenge_bonus > 0 {
        rows.push(("Challenge bonus", s.challenge_bonus));
    }
    for (i, (k, v)) in rows.iter().enumerate() {
        let y = 86.0 + i as f32 * 24.0;
        text(k, 24.0, y, 17.0, INK);
        let vs = format!("+{v}");
        let m = measure_text(&vs, None, 17, 1.0);
        text(&vs, 220.0 - m.width, y, 17.0, INK);
    }
    draw_line(24.0, 186.0, 220.0, 186.0, 2.0, WOOD);
    text("Crystals gained", 24.0, 206.0, 18.0, INK);
    let vs = format!("+{}", s.total);
    let m = measure_text(&vs, None, 20, 1.0);
    text(&vs, 220.0 - m.width, 206.0, 20.0, INK);
    text(&format!("{} kills · {} Arcana spent", s.kills, s.spent), 24.0, 232.0, 15.0, WOOD);
    text(&format!("Score so far: {}", run.collected), 24.0, 250.0, 15.0, WOOD);

    // Offers.
    let mut buy_slot = None;
    for i in 0..run.shop.len() {
        let r = Rect::new(244.0 + i as f32 * 109.0, 60.0, 101.0, 150.0);
        let slot = run.shop[i];
        let picking = app.rune_slot == Some(i);
        match slot.offer {
            None => {
                draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, Color::new(0.8, 0.7, 0.5, 0.5));
                text_c("Sold", r.x + r.w / 2.0, r.y + r.h / 2.0, 20.0, Color::new(0.9, 0.8, 0.6, 0.7));
            }
            Some(offer) => {
                // A new card needs more crystals than its price; a rune needs at least the price.
                let afford = match offer {
                    Offer::NewCard(_) => run.crystals > offer.price(),
                    Offer::Rune { .. } => run.crystals >= offer.price(),
                };
                match offer {
                    Offer::NewCard(k) => draw_card(&Card::new(k), Rect::new(r.x, r.y, r.w, r.h - 18.0), afford, picking),
                    Offer::Rune { tier, stat } => draw_rune(tier, stat, Rect::new(r.x, r.y, r.w, r.h - 18.0), afford, picking),
                }
                // Price tag.
                draw_rectangle(r.x, r.y + r.h - 18.0, r.w, 18.0, WOOD_DARK);
                draw_circle(r.x + 12.0, r.y + r.h - 9.0, 6.0, Color::new(0.6, 0.9, 1.0, 1.0));
                text(&format!("{}", offer.price()), r.x + 24.0, r.y + r.h - 4.0, 17.0, if afford { PARCHMENT } else { Color::new(0.9, 0.5, 0.4, 1.0) });
                if slot.locked {
                    text("locked", r.x + r.w - 46.0, r.y + r.h - 5.0, 14.0, GILT);
                }
                if click && r.contains(mouse) && app.rune_slot.is_none() {
                    buy_slot = Some(i);
                }
                let lr = Rect::new(r.x + 8.0, r.y + r.h + 6.0, r.w - 16.0, 22.0);
                if button(lr, if slot.locked { "Unlock" } else { "Lock" }, mouse, click, app.rune_slot.is_none()) {
                    run.toggle_lock(i);
                }
            }
        }
    }
    if let Some(i) = buy_slot {
        match run.shop[i].offer {
            Some(o @ Offer::NewCard(_)) => {
                if run.buy_card(i) {
                    app.toast = Some((format!("{} added to your deck", o.title()), 2.0));
                } else {
                    app.toast = Some(("Not enough crystals".into(), 2.0));
                }
            }
            Some(o @ Offer::Rune { .. }) => {
                if run.crystals < o.price() {
                    app.toast = Some(("Not enough crystals".into(), 2.0));
                } else if run.rune_targets(i).is_empty() {
                    app.toast = Some(("No card in your deck can take this rune".into(), 2.0));
                } else {
                    app.rune_slot = Some(i);
                }
            }
            None => {}
        }
    }

    // Crystals and reroll.
    draw_circle(262.0, 268.0, 10.0, Color::new(0.6, 0.9, 1.0, 1.0));
    text(&format!("{} crystals", run.crystals), 280.0, 276.0, 24.0, PARCHMENT);
    if button(Rect::new(640.0, 252.0, 140.0, 30.0), &format!("Reroll ({REROLL_COST})"), mouse, click, run.crystals >= REROLL_COST && app.rune_slot.is_none()) {
        run.reroll();
    }

    // Deck.
    let picking = app.rune_slot;
    let targets = picking.map(|s| run.rune_targets(s)).unwrap_or_default();
    let header = match picking {
        Some(s) => format!("Pick a card for the {}", run.shop[s].offer.map(|o| o.title()).unwrap_or_default()),
        None => format!("Your deck ({} cards)", run.deck.len()),
    };
    text(&header, 16.0, 312.0, 20.0, if picking.is_some() { GILT } else { PARCHMENT });
    let mut apply = None;
    for (d, card) in run.deck.iter().enumerate() {
        let col = d % 8;
        let row = d / 8;
        let r = Rect::new(16.0 + col as f32 * 97.0, 324.0 + row as f32 * 64.0, 90.0, 58.0);
        let eligible = picking.is_none() || targets.contains(&d);
        draw_card(card, r, eligible, picking.is_some() && eligible && r.contains(mouse));
        if picking.is_some() && eligible && click && r.contains(mouse) {
            apply = Some(d);
        }
    }
    if let (Some(slot), Some(d)) = (picking, apply) {
        let name = run.deck[d].kind.name();
        if run.apply_rune_from_shop(slot, d) {
            app.toast = Some((format!("Rune set on {name}"), 2.0));
        }
        app.rune_slot = None;
    }

    // Bottom buttons.
    if picking.is_some() {
        if button(Rect::new(320.0, 562.0, 160.0, 40.0), "Cancel", mouse, click, true) {
            app.rune_slot = None;
        }
        return;
    }
    let next = run.stage + 1;
    text(&format!("Next: stage {next} of {}", run.stages()), 16.0, 560.0, 20.0, PARCHMENT);
    text(&format!("Challenge {} · each level adds 1 to every wave tier (the original's button adds 3)", run.challenge), 16.0, 584.0, 15.0, Color::new(0.9, 0.85, 0.75, 1.0));
    if button(Rect::new(420.0, 596.0, 170.0, 36.0), "Next stage", mouse, click, true) {
        run.next_stage(false);
        app.selected_card = None;
    } else if button(Rect::new(600.0, 596.0, 186.0, 36.0), &format!("Challenge +{CHALLENGE_STEP}"), mouse, click, true) {
        run.next_stage(true);
        app.selected_card = None;
    }
}

fn draw_rune(tier: u8, stat: RuneStat, r: Rect, affordable: bool, selected: bool) {
    draw_rectangle(r.x, r.y, r.w, r.h, WOOD);
    draw_rectangle(r.x + 3.0, r.y + 3.0, r.w - 6.0, r.h - 6.0, PARCHMENT);
    draw_rectangle_lines(r.x, r.y, r.w, r.h, if selected { 4.0 } else { 2.0 }, if selected { GILT } else { INK });
    let c = vec2(r.x + r.w / 2.0, r.y + 52.0);
    let s = if tier == 2 { 24.0 } else { 19.0 };
    let glow = if tier == 2 { Color::new(0.7, 0.4, 1.0, 0.35) } else { Color::new(0.4, 0.8, 1.0, 0.35) };
    draw_circle(c.x, c.y, s + 8.0, glow);
    let top = if tier == 2 { Color::new(0.8, 0.6, 1.0, 1.0) } else { Color::new(0.55, 0.9, 1.0, 1.0) };
    let bot = if tier == 2 { Color::new(0.5, 0.3, 0.85, 1.0) } else { Color::new(0.25, 0.6, 0.9, 1.0) };
    draw_triangle(vec2(c.x, c.y - s), vec2(c.x - s * 0.7, c.y), vec2(c.x + s * 0.7, c.y), top);
    draw_triangle(vec2(c.x, c.y + s), vec2(c.x - s * 0.7, c.y), vec2(c.x + s * 0.7, c.y), bot);
    text_c(&format!("Rune {}", if tier == 1 { "I" } else { "II" }), c.x, r.y + 18.0, 15.0, INK);
    let (gain, cost) = rune_text(tier, stat);
    text_c(&gain, c.x, r.y + r.h - 24.0, 13.0, INK);
    text_c(&cost, c.x, r.y + r.h - 9.0, 11.0, WOOD);
    if !affordable {
        draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.1, 0.1, 0.1, 0.45));
    }
}
