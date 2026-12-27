//! REMAKE CHANGE 22: the designer's own cards, boards, buttons and signs. The
//! pictures are cut from his art by tools/import_ui.py and drawn here; every
//! screen uses these pieces. Sizes are in game pixels, half the pictures'.

use crate::battle::UnitKind;
use crate::data::*;
use crate::draw::{fmt_num, text_wrap, INK, WOOD};
use crate::ui_art::ART;
use macroquad::prelude::*;
use std::cell::RefCell;
use std::collections::HashMap;

/// The brown of his titles.
pub const TITLE: Color = Color::new(0.33, 0.22, 0.13, 1.0);
pub const RED: Color = Color::new(0.68, 0.13, 0.10, 1.0);

#[derive(Default)]
struct Store {
    art: HashMap<&'static str, Texture2D>,
    bold: Option<Font>,
}

thread_local! {
    static STORE: RefCell<Store> = RefCell::new(Store::default());
}

/// Loads the pictures and the lettering. Call it once, before the first frame.
pub fn init() {
    let mut s = Store::default();
    for (name, png) in ART {
        if let Some(t) = crate::sprites::load_png(png) {
            s.art.insert(name, t);
        }
    }
    let font = |ttf: &[u8]| {
        let mut f = load_ttf_font_from_bytes(ttf).ok()?;
        f.set_filter(FilterMode::Linear);
        Some(f)
    };
    if let Some(f) = font(include_bytes!("../assets/fonts/Amaranth-Regular.ttf")) {
        set_default_font(f);
    }
    s.bold = font(include_bytes!("../assets/fonts/Amaranth-Bold.ttf"));
    STORE.with(|c| *c.borrow_mut() = s);
}

fn with<R>(name: &str, f: impl FnOnce(&Texture2D) -> R) -> Option<R> {
    STORE.with(|c| c.borrow().art.get(name).map(f))
}

// ------------------------------------------------------------------ words

/// The game is drawn at twice its size, so letters are too, or they'd blur.
fn put(s: &str, x: f32, y: f32, size: f32, c: Color, bold: bool) {
    STORE.with(|st| {
        let st = st.borrow();
        let font = if bold { st.bold.as_ref() } else { None };
        // Letter by letter: the engine's kerning ignores font_scale, which
        // pushes full stops under the letter before them.
        let (font_size, mut x) = ((size * 2.0).round() as u16, x);
        for ch in s.chars() {
            let mut buf = [0; 4];
            let ch: &str = ch.encode_utf8(&mut buf);
            let d = draw_text_ex(ch, x, y, TextParams { font, font_size, font_scale: 0.5, color: c, ..Default::default() });
            x += d.width;
        }
    });
}

fn wide(s: &str, size: f32, bold: bool) -> f32 {
    STORE.with(|st| {
        let st = st.borrow();
        let font = if bold { st.bold.as_ref() } else { None };
        s.chars().map(|ch| measure_text(ch.encode_utf8(&mut [0; 4]), font, (size * 2.0).round() as u16, 0.5).width).sum()
    })
}

pub fn text(s: &str, x: f32, y: f32, size: f32, c: Color) {
    put(s, x, y, size, c, false);
}

pub fn width(s: &str, size: f32) -> f32 {
    wide(s, size, false)
}

pub fn bold(s: &str, x: f32, y: f32, size: f32, c: Color) {
    put(s, x, y, size, c, true);
}

pub fn bold_c(s: &str, cx: f32, y: f32, size: f32, c: Color) {
    put(s, cx - wide(s, size, true) / 2.0, y, size, c, true);
}

pub fn bold_width(s: &str, size: f32) -> f32 {
    wide(s, size, true)
}

/// Bold and centred, made smaller when it's wider than `max`.
pub fn bold_fit(s: &str, cx: f32, y: f32, size: f32, max: f32, c: Color) {
    let w = wide(s, size, true);
    let size = if w > max { size * max / w } else { size };
    bold_c(s, cx, y, size, c);
}

/// White digits with a dark edge, for numbers on an orb.
fn bold_edge(s: &str, cx: f32, y: f32, size: f32, c: Color) {
    let e = Color::new(0.03, 0.10, 0.22, 1.0);
    for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0), (-0.7, 0.7), (0.7, 0.7), (-0.7, -0.7), (0.7, -0.7)] {
        bold_c(s, cx + dx, y + dy, size, e);
    }
    bold_c(s, cx, y, size, c);
}

/// A screen's title, underlined as on his boards.
pub fn title(s: &str, cx: f32, y: f32, size: f32) {
    bold_c(s, cx, y, size, TITLE);
    let w = wide(s, size, true);
    draw_line(cx - w / 2.0 - 4.0, y + size * 0.17, cx + w / 2.0 + 4.0, y + size * 0.17, (size / 16.0).max(1.2), TITLE);
}

// ----------------------------------------------------------------- pieces

/// A whole picture in `r`.
pub fn pic(name: &str, r: Rect, tint: Color) {
    with(name, |t| draw_texture_ex(t, r.x, r.y, tint, DrawTextureParams { dest_size: Some(vec2(r.w, r.h)), ..Default::default() }));
}

/// A picture centred on `c` that keeps its shape and is `h` tall.
pub fn sign(name: &str, c: Vec2, h: f32, tint: Color) {
    with(name, |t| {
        let w = h * t.width() / t.height();
        draw_texture_ex(t, c.x - w / 2.0, c.y - h / 2.0, tint, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
    });
}

/// The same, turned by `turn`.
pub fn spin(name: &str, c: Vec2, h: f32, turn: f32) {
    with(name, |t| {
        let w = h * t.width() / t.height();
        draw_texture_ex(t, c.x - w / 2.0, c.y - h / 2.0, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), rotation: turn, ..Default::default() });
    });
}

/// A picture stretched in the middle only: its border is `m` picture pixels
/// wide and drawn `d` game pixels wide.
fn slice(name: &str, r: Rect, m: f32, d: f32, tint: Color) {
    let d = d.min(r.w / 2.0).min(r.h / 2.0);
    with(name, |t| {
        let (tw, th) = (t.width(), t.height());
        let sx = [0.0, m, tw - m, tw];
        let sy = [0.0, m, th - m, th];
        let dx = [r.x, r.x + d, r.x + r.w - d, r.x + r.w];
        let dy = [r.y, r.y + d, r.y + r.h - d, r.y + r.h];
        for i in 0..3 {
            for j in 0..3 {
                let size = vec2(dx[i + 1] - dx[i], dy[j + 1] - dy[j]);
                if size.x <= 0.0 || size.y <= 0.0 {
                    continue;
                }
                draw_texture_ex(t, dx[i], dy[j], tint, DrawTextureParams {
                    dest_size: Some(size),
                    source: Some(Rect::new(sx[i], sy[j], sx[i + 1] - sx[i], sy[j + 1] - sy[j])),
                    ..Default::default()
                });
            }
        }
    });
}

fn shade(r: Rect, by: f32) {
    draw_rectangle(r.x + by, r.y + by, r.w, r.h, Color::new(0.10, 0.05, 0.02, 0.28));
}

/// The big wooden board with paper, for windows.
pub fn board(r: Rect) {
    shade(r, 5.0);
    slice("panel", r, 64.0, 34.0, WHITE);
}

/// The thin frame with paper, for choices and lists.
pub fn frame(r: Rect, lit: bool, chosen: bool) {
    shade(r, 3.0);
    if lit || chosen {
        glow(r, 4.0, if chosen { 1.0 } else { 0.7 });
    }
    slice("frame", r, 20.0, 10.0, WHITE);
    if lit {
        draw_rectangle(r.x + 3.0, r.y + 3.0, r.w - 6.0, r.h - 6.0, Color::new(1.0, 0.96, 0.78, 0.28));
    }
}

/// Golden light around a piece.
fn glow(r: Rect, by: f32, k: f32) {
    for i in 0..3 {
        let g = by * (i as f32 + 1.0) / 3.0;
        draw_rectangle(r.x - g, r.y - g, r.w + g * 2.0, r.h + g * 2.0, Color::new(1.0, 0.80, 0.22, 0.42 * k));
    }
}

/// The torn paper of his tooltips.
pub fn note(r: Rect, alpha: f32) {
    draw_rectangle(r.x + 4.0, r.y + 5.0, r.w - 4.0, r.h - 4.0, Color::new(0.10, 0.05, 0.02, 0.28 * alpha));
    slice("tooltip", r, 14.0, 7.0, Color::new(1.0, 1.0, 1.0, alpha));
}

/// The parchment page behind the screens between battles.
pub fn page() {
    pic("paper", Rect::new(0.0, 0.0, 800.0, 640.0), WHITE);
    pic("runes", Rect::new(10.0, 3.0, 780.0, 18.0), Color::new(1.0, 1.0, 1.0, 0.75));
}

/// A line of his runes.
pub fn divider(cx: f32, y: f32, w: f32) {
    pic("runes", Rect::new(cx - w / 2.0, y - w * 0.0115, w, w * 0.023), Color::new(1.0, 1.0, 1.0, 0.7));
}

/// The bar along the bottom: seven card slots, or one long one.
pub fn bar(slots: bool) {
    draw_rectangle(131.0, 556.0, 669.0, 6.0, Color::new(0.10, 0.05, 0.02, 0.25));
    pic(if slots { "bar" } else { "bar_plain" }, Rect::new(0.0, 527.0, 800.0, 113.0), WHITE);
}

/// The see-through slider of his boards, filled up to `k`.
pub fn gauge(r: Rect, k: f32, color: Color) {
    let k = k.clamp(0.0, 1.0);
    slice("gauge", r, 12.0, r.h / 2.0, WHITE);
    let i = r.h * 0.26;
    if k > 0.0 {
        let w = ((r.w - i * 2.0) * k).max(r.h * 0.3);
        draw_rectangle(r.x + i, r.y + i, w, r.h - i * 2.0, color);
        draw_rectangle(r.x + i, r.y + i, w, (r.h - i * 2.0) * 0.4, Color::new(1.0, 1.0, 1.0, 0.25));
    }
}

/// One of his round buttons. Returns true when clicked this frame.
pub fn round(name: &str, c: Vec2, d: f32, mouse: Vec2, clicked: bool) -> bool {
    let hover = c.distance(mouse) <= d / 2.0;
    draw_circle(c.x + 1.5, c.y + 2.5, d / 2.0, Color::new(0.08, 0.04, 0.02, 0.35));
    if hover {
        draw_circle(c.x, c.y, d / 2.0 + 3.0, Color::new(1.0, 0.82, 0.25, 0.75));
    }
    sign(name, c, if hover { d + 2.0 } else { d }, WHITE);
    if hover && clicked {
        crate::audio::play(crate::audio::Sfx::Click);
    }
    hover && clicked
}

/// His Play plaque with other words; they are underlined under the pointer,
/// as his are. Returns true when clicked this frame.
pub fn plaque(r: Rect, label: &str, icon: Option<&str>, mouse: Vec2, clicked: bool, enabled: bool) -> bool {
    let hover = enabled && r.contains(mouse);
    shade(r, 2.5);
    let tint = if !enabled { Color::new(0.72, 0.69, 0.66, 1.0) } else if hover { WHITE } else { Color::new(0.96, 0.95, 0.93, 1.0) };
    slice("button", r, 16.0, if r.h < 30.0 { 6.0 } else { 9.0 }, tint);
    let size = if r.h < 26.0 { 14.0 } else if r.h < 40.0 { 18.0 } else { 22.0 };
    let left = if icon.is_some() { r.h * 0.95 } else { 0.0 };
    let room = r.w - left - 10.0;
    let w = bold_width(label, size);
    let size = if w > room { size * room / w } else { size };
    let c = if enabled { TITLE } else { Color::new(0.42, 0.36, 0.31, 1.0) };
    let cx = r.x + left + (r.w - left) / 2.0;
    let y = r.y + r.h / 2.0 + size * 0.33;
    bold_c(label, cx, y, size, c);
    if hover {
        let w = bold_width(label, size);
        draw_line(cx - w / 2.0, y + size * 0.18, cx + w / 2.0, y + size * 0.18, (size / 13.0).max(1.0), c);
    }
    if let Some(i) = icon {
        sign(i, vec2(r.x + r.h * 0.55, r.y + r.h / 2.0), r.h - 3.0, if enabled { WHITE } else { Color::new(0.7, 0.7, 0.7, 1.0) });
    }
    if hover && clicked {
        crate::audio::play(crate::audio::Sfx::Click);
    }
    hover && clicked
}

// ------------------------------------------------------------------ cards

/// The shape of a card, as wide and tall as in the hand.
pub const CARD: Vec2 = Vec2::new(87.0, 110.0);

fn hero_art(k: CardKind) -> &'static str {
    match k {
        CardKind::Archer => "hero_archer",
        CardKind::Warrior => "hero_warrior",
        CardKind::Mage => "hero_mage",
        CardKind::Hunter => "hero_hunter",
        CardKind::Barbarian => "hero_barbarian",
        CardKind::FireMage => "hero_fire_mage",
        CardKind::Alchemist => "hero_alchemist",
        CardKind::Druid => "hero_druid",
        CardKind::Necromancer => "hero_necromancer",
        CardKind::Jester => "hero_jester",
        CardKind::Pirate => "hero_pirate",
        CardKind::Outlaw => "hero_outlaw",
        _ => "hero_cleric",
    }
}

fn spell_art(k: CardKind) -> &'static str {
    match k {
        CardKind::Thunder => "spell_thunder",
        CardKind::Cure => "spell_cure",
        CardKind::Endurance => "spell_endurance",
        CardKind::Curse => "spell_curse",
        _ => "spell_eagle_eyes",
    }
}

/// The picture on a card, without the card: standing on `foot`, inside a box
/// `w` wide and `h` tall.
fn card_picture(k: CardKind, foot: Vec2, w: f32, h: f32, tint: Color) {
    let name = if k.is_spell() { spell_art(k) } else { hero_art(k) };
    with(name, |t| {
        let s = (w / t.width()).min(h / t.height());
        let (pw, ph) = (t.width() * s, t.height() * s);
        draw_texture_ex(t, foot.x - pw / 2.0, foot.y - ph, tint, DrawTextureParams { dest_size: Some(vec2(pw, ph)), ..Default::default() });
    });
}

/// The same picture centred on `c` and `h` tall, for prizes and shops.
pub fn card_icon(k: CardKind, c: Vec2, h: f32) {
    card_picture(k, c + vec2(0.0, h / 2.0), h * 1.35, h, WHITE);
    if k.is_evolution() {
        sign("star", c + vec2(-h * 0.62, -h * 0.30), h * 0.34, WHITE);
    }
}

fn runes(card: &Card, x: f32, y: f32, s: f32) {
    // More than five would run into the numbers: then one gem with a count.
    let n = card.runes;
    let gem = |y: f32| {
        for (g, a, b) in [(1.2, Color::new(0.05, 0.16, 0.30, 1.0), Color::new(0.05, 0.16, 0.30, 1.0)), (0.0, Color::new(0.55, 0.95, 1.0, 1.0), Color::new(0.20, 0.60, 0.92, 1.0))] {
            let k = 4.2 * s + g;
            draw_triangle(vec2(x, y - k * 1.2), vec2(x - k, y), vec2(x + k, y), a);
            draw_triangle(vec2(x, y + k * 1.2), vec2(x - k, y), vec2(x + k, y), b);
        }
    };
    if n > 4 {
        gem(y);
        bold_c(&format!("x{n}"), x - 1.0 * s, y + 16.0 * s, 11.0 * s, INK);
    } else {
        (0..n).for_each(|i| gem(y + i as f32 * 11.0 * s));
    }
}

fn cost_orb(cost: i32, c: Vec2, d: f32) {
    sign("orb_arcana", c, d, WHITE);
    let s = cost.to_string();
    let size = if s.len() > 2 { d * 0.50 } else { d * 0.62 };
    bold_edge(&s, c.x, c.y + size * 0.36, size, WHITE);
}

/// A card. `r` taller than wide gives the full card, any size; wider than
/// tall gives the short one for long lists.
pub fn card(card: &Card, r: Rect, usable: bool, selected: bool) {
    if r.w > r.h {
        return short_card(card, r, usable, selected);
    }
    let k = r.w / CARD.x;
    let at = |x: f32, y: f32| vec2(r.x + x * k, r.y + y * k);
    // A card you can't pay for or pick is in the shade.
    let tint = if usable { WHITE } else { Color::new(0.70, 0.67, 0.65, 1.0) };
    draw_rectangle(r.x + 3.0, r.y + 4.0, r.w - 1.0, r.h - 2.0, Color::new(0.10, 0.05, 0.02, 0.35));
    if selected {
        glow(r, 5.0, 1.0);
    }
    let kind = card.kind;
    let face = if kind.is_spell() { "card_spell" } else if kind == CardKind::Cleric { "card_worker" } else { "card_hero" };
    pic(face, r, tint);

    let ink = if usable { INK } else { Color::new(0.07, 0.05, 0.04, 1.0) };
    if kind.is_spell() {
        let c = at(43.5, 41.5);
        with(spell_art(kind), |t| {
            // Tall or wide, they fill the same room.
            let s = (46.0 * k / t.height()).min(48.0 * k / t.width());
            let (w, h) = (t.width() * s, t.height() * s);
            draw_texture_ex(t, c.x - w / 2.0, c.y - h / 2.0, tint, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
        });
        let c = at(43.5, 74.0);
        text_wrap(card_words(kind), c.x, c.y, 78.0 * k, 11.0 * k, ink, false);
    } else {
        card_picture(kind, at(42.0, 76.0), 72.0 * k, 52.0 * k, tint);
        let st = card.hero_stats();
        let y = 101.5;
        let number = |s: String, x: f32, w: f32| {
            let c = at(x, y);
            bold_fit(&s, c.x, c.y, 12.5 * k, w * k, ink);
        };
        number(fmt_num(st.hp), 14.0, 19.0);
        if kind == CardKind::Cleric {
            number(format!("+{CLERIC_DRAW} every 5 s"), 54.0, 52.0);
        } else {
            number(fmt_num(st.range), 35.5, 20.0);
            let roll = crate::jester::roll_text(kind, st.dmg, crate::jester::JESTER_SPREAD).map(|s| s.replace(" to ", "-"));
            number(roll.unwrap_or(fmt_num(st.dmg)), 55.0, 17.0);
            number(fmt_short(st.delay), 74.0, 19.5);
        }
    }
    if kind.is_evolution() {
        sign("star", at(11.0, 36.0), 13.0 * k, tint);
    }
    if kind == CardKind::Thunder {
        // The strikes left, as the orbs on his spell cards.
        for i in 0..3 {
            let on = i < card.charges;
            sign("orb_arcana", at(77.0, 32.0 + i as f32 * 12.0), 10.5 * k, if on { tint } else { Color::new(0.35, 0.33, 0.33, 0.55) });
        }
    }
    runes(card, r.x + 80.0 * k, r.y + 29.0 * k, k);
    let n = at(56.0, 17.5);
    bold_fit(kind.name(), n.x, n.y, 13.5 * k, 52.0 * k, if usable { TITLE } else { ink });
    cost_orb(card.cost(), at(16.0, 16.0), 27.0 * k);
}

/// Seconds with no more decimals than they need: 1.15, 0.9.
fn fmt_short(x: f32) -> String {
    let s = format!("{x:.2}");
    s.strip_suffix('0').map(str::to_string).unwrap_or(s)
}

/// The spells' words for the card; the full ones are on its note.
fn card_words(k: CardKind) -> &'static str {
    match k {
        CardKind::Curse => "-1 damage. Hits curse an area: +50% taken",
        CardKind::Thunder => "Free: 5 damage around, 3 uses",
        _ => k.blurb(),
    }
}

fn short_card(card: &Card, r: Rect, usable: bool, selected: bool) {
    let tint = if usable { WHITE } else { Color::new(0.70, 0.67, 0.65, 1.0) };
    draw_rectangle(r.x + 2.0, r.y + 3.0, r.w, r.h, Color::new(0.10, 0.05, 0.02, 0.3));
    if selected {
        glow(r, 4.0, 1.0);
    }
    slice("frame", r, 14.0, 5.0, tint);
    let kind = card.kind;
    let c = vec2(r.x + r.w / 2.0 + 2.0, r.y + r.h * 0.60);
    card_picture(kind, c + vec2(0.0, r.h * 0.33), r.w * 0.6, r.h * 0.62, tint);
    if kind.is_evolution() {
        sign("star", vec2(r.x + 10.0, r.y + r.h - 11.0), 11.0, tint);
    }
    bold_fit(kind.name(), r.x + r.w / 2.0 + 8.0, r.y + 14.0, 12.0, r.w - 28.0, INK);
    runes(card, r.x + r.w - 9.0, r.y + 25.0, 0.8);
    cost_orb(card.cost(), vec2(r.x + 10.0, r.y + 10.0), 19.0);
}

/// Everything about a card in full words. It stands on `foot`, kept on screen.
pub fn card_note(card: &Card, foot: Vec2) {
    let kind = card.kind;
    let st = card.hero_stats();
    let mut rows: Vec<(&str, String)> = Vec::new();
    if !kind.is_spell() {
        rows.push(("orb_hp", format!("Health {}", fmt_num(st.hp))));
        if st.dmg > 0.0 {
            rows.push(("orb_range", format!("Range {}", fmt_num(st.range))));
            rows.push(("orb_dmg", format!("Damage {}", crate::jester::roll_text(kind, st.dmg, crate::jester::JESTER_SPREAD).unwrap_or(fmt_num(st.dmg)))));
            rows.push(("orb_speed", format!("Hits every {:.2} s", st.delay)));
        }
    }
    let mut foot_line = format!("Costs {} Arcana", card.cost());
    if card.runes > 0 {
        foot_line += &format!(", {} rune{}", card.runes, if card.runes == 1 { "" } else { "s" });
    }
    let w = 236.0;
    let words = lines(kind.blurb(), w - 28.0, 15.0) as f32;
    let h = 50.0 + words * 15.0 + rows.len().div_ceil(2) as f32 * 19.0 + 4.0;
    let r = Rect::new((foot.x - w / 2.0).clamp(4.0, 796.0 - w), (foot.y - h).max(4.0), w, h);
    note(r, 1.0);
    bold(kind.name(), r.x + 14.0, r.y + 23.0, 18.0, TITLE);
    let y = text_wrap(kind.blurb(), r.x + 14.0, r.y + 41.0, w - 28.0, 15.0, INK, true);
    for (i, (orb, s)) in rows.iter().enumerate() {
        let at = vec2(r.x + 21.0 + (i % 2) as f32 * 90.0, y + 1.0 + (i / 2) as f32 * 19.0);
        sign(orb, at, 16.0, WHITE);
        text(s, at.x + 11.0, at.y + 5.0, 14.0, INK);
    }
    text(&foot_line, r.x + 14.0, r.y + h - 11.0, 14.0, WOOD);
}

/// How many lines `text_wrap` makes of `s`.
pub fn lines(s: &str, max: f32, size: f32) -> usize {
    let mut n = 1;
    let mut line = String::new();
    for w in s.split(' ') {
        let next = if line.is_empty() { w.to_string() } else { format!("{line} {w}") };
        if !line.is_empty() && width(&next, size) > max {
            n += 1;
            line = w.to_string();
        } else {
            line = next;
        }
    }
    n
}

/// A rune's stone, `h` tall; the strong ones glow violet.
pub fn rune(tier: u8, stat: RuneStat, c: Vec2, h: f32) {
    if tier == 2 {
        for i in 0..3 {
            draw_circle(c.x, c.y, h * (0.56 + 0.06 * i as f32), Color::new(0.62, 0.25, 1.0, 0.22));
        }
    }
    let name = match stat {
        RuneStat::Damage => "rune_dmg",
        RuneStat::Range => "rune_range",
        RuneStat::Health => "rune_hp",
        RuneStat::AttackSpeed => "rune_speed",
        RuneStat::Cost => "rune_cost",
    };
    sign(name, c, h, WHITE);
}

/// A hero of the title screen, `h` tall, standing on `foot`.
pub fn big_hero(kind: UnitKind, foot: Vec2, h: f32) {
    if let UnitKind::Hero(k) = kind {
        draw_ellipse(foot.x, foot.y - 2.0, h * 0.40, h * 0.09, 0.0, Color::new(0.10, 0.05, 0.02, 0.30));
        card_picture(k, foot, h * 2.0, h, WHITE);
    }
}
