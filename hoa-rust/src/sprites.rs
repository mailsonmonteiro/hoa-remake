//! Animated hero sprites (change 4, looks only).
//!
//! The frames come from tools/import_sheets.py, which copies the sheets into
//! assets/heroes/ and writes src/hero_sheets.rs. Until that has run, the
//! table is empty and every hero is drawn from shapes as before.
//!
//! Timing follows the battle's own attack cycle, so the drawn hit lands on
//! the frame where the damage is dealt (battle.rs: `hit_frame`, at 60 fps):
//! - wind-up: the clip's frames before its hit, squeezed into the game's
//!   pre-hit window when they don't fit, and started early during the
//!   cooldown when they can be;
//! - follow-through: the rest of the clip, sped up when the next attack
//!   comes sooner than the clip would end;
//! - then idle until the next wind-up.
//!
//! The Cleric works in a calm loop and jumps once per draw, at the top of the
//! jump when the Arcana comes in (`collect_pose`, change 20). With no "collect"
//! clip, the "work" clip loops with its hit frame on each draw.

use crate::battle::{Unit, UnitKind};
use crate::data::{CardKind, ATTACK_END_FRAME};
use crate::hero_sheets::SHEETS;
use macroquad::prelude::*;
use std::cell::RefCell;

/// One animation in a sheet: cell rectangles in play order.
pub struct ClipDef {
    pub frames: &'static [[u16; 4]],
    pub fps: f32,
    /// Frames (in this clip, at `fps`) where a blow or a draw lands. The
    /// first one is lined up with the game's hit.
    pub hits: &'static [f32],
}

/// The attack or draw effect, kept apart from the body so it can be sent
/// toward the target. Its cells line up frame for frame with the body clip
/// it belongs to, drawn for a hero facing right.
pub struct FxDef {
    pub png: &'static [u8],
    pub cell: [f32; 2],
    /// Where the effect starts from (a hand, a staff tip), in cell pixels.
    pub pivot: [f32; 2],
    /// The middle of the drawn effect, in cell pixels (for upright parts).
    pub centre: [f32; 2],
    /// True for parts that turn with the direction (a streak, a star).
    /// False for upright parts (a pillar, crystals), which move to that
    /// side but stay upright.
    pub rotates: bool,
    /// Show only up to the hit frame (the Archer: the real arrow takes over).
    pub until_hit: bool,
    pub attack: Option<&'static [[u16; 4]]>,
    pub work: Option<&'static [[u16; 4]]>,
}

pub struct SheetDef {
    pub hero: &'static str,
    pub png: &'static [u8],
    pub cell: [f32; 2],
    /// The point between the feet, in cell pixels.
    pub anchor: [f32; 2],
    pub faces_right: bool,
    /// How tall a whole cell is drawn on the map, in game pixels.
    pub draw_height: f32,
    pub attack: Option<ClipDef>,
    pub idle: Option<ClipDef>,
    pub work: Option<ClipDef>,
    /// Played once each time Arcana is collected, its hit frame on that moment.
    pub collect: Option<ClipDef>,
    /// Effect layers, up to one turning and one upright per hero.
    pub fx: &'static [FxDef],
}

/// Which frame of which clip to show.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pose {
    Attack(f32),
    Work(f32),
    Collect(f32),
    Idle(f32),
}

// ------------------------------------------------------------ timing (pure)

/// The attack clip's frame for this moment of the attack cycle, or None when
/// the unit should idle. `len` and `hit` are in clip frames at `fps`;
/// `game_hit` is the battle's hit frame at 60 fps.
#[allow(clippy::too_many_arguments)]
pub fn attack_frame(
    len: f32,
    hit: f32,
    fps: f32,
    game_hit: f32,
    delay: f32,
    anim: Option<f32>,
    cooldown: f32,
    has_attacked: bool,
    has_target: bool,
) -> Option<f32> {
    let hit = hit.clamp(0.0, len);
    let pre_window = game_hit / 60.0;
    // Wind-up time that doesn't fit before the game's hit.
    let lead = (hit / fps - pre_window).max(0.0);

    let since_hit = match anim {
        Some(t) => {
            let to_hit = pre_window - t;
            if to_hit > 0.0 {
                let natural = hit - to_hit * fps;
                let squeezed = if pre_window > 0.0 { hit * (t / pre_window) } else { hit };
                return Some(natural.max(squeezed).clamp(0.0, hit));
            }
            -to_hit
        }
        None => {
            if !has_attacked {
                return None;
            }
            (ATTACK_END_FRAME - game_hit) / 60.0 + (delay - cooldown.max(0.0)).max(0.0)
        }
    };

    // Follow-through: fit it before the next wind-up starts.
    let post = (len - hit).max(0.0);
    let budget = ((ATTACK_END_FRAME - game_hit) / 60.0 + delay - lead).max(0.05);
    let speed = (post / fps / budget).max(1.0);
    let f = hit + since_hit * fps * speed;
    if f < len {
        return Some(f);
    }

    // Early wind-up for the next blow while the cooldown runs out.
    if anim.is_none() && cooldown > 0.0 && has_target {
        let natural = hit - (cooldown + pre_window) * fps;
        if natural >= 0.0 {
            return Some(natural);
        }
    }
    None
}

/// The Hunter looses both arrows at once, the second 30 px behind the first,
/// so its second drawn shot comes this many seconds after the first.
const SECOND_ARROW: f32 = 30.0 / 600.0;

/// How many clip frames to skip through quickly so a clip with two drawn shots
/// (at `first` and `second`) looses them `SECOND_ARROW` apart.
fn double_shot_cut(first: f32, second: f32, fps: f32) -> f32 {
    (second - first - SECOND_ARROW * fps).max(0.0)
}

/// Turns a frame of the shortened clip back into a frame of the drawn one.
fn double_shot_frame(f: f32, first: f32, second: f32, fps: f32) -> f32 {
    let cut = double_shot_cut(first, second, fps);
    let quick = SECOND_ARROW * fps;
    if cut <= 0.0 || f <= first {
        f
    } else if f < first + quick {
        first + (f - first) * (second - first) / quick
    } else {
        f + cut
    }
}

/// The work clip's frame, looping so that `hit` lands when `time_left`
/// (seconds to the next draw) reaches zero.
pub fn work_frame(len: f32, hit: f32, fps: f32, time_left: f32) -> f32 {
    if len <= 0.0 {
        return 0.0;
    }
    (hit - time_left.max(0.0) * fps).rem_euclid(len)
}

/// What a hero with a "collect" clip shows while it draws Arcana. The jump's
/// hit frame lands when the Arcana is collected; between jumps the work loop
/// plays a whole number of times, so it starts and ends on its first frame,
/// where the jump does. None: the well is dry, so it rests.
/// `time_left`: seconds to the next draw. `since`: seconds since the last one
/// that brought Arcana. Draws closer together than the jump speed it up.
pub fn collect_pose(work: &ClipDef, collect: &ClipDef, time_left: f32, since: Option<f32>, well_has_arcana: bool) -> Option<Pose> {
    let (len, hit) = (clip_len(collect), first_hit(collect));
    let time_left = time_left.max(0.0);
    let squeeze = since.map_or(1.0, |s| ((s + time_left) * collect.fps / len).clamp(0.01, 1.0));
    let fps = collect.fps / squeeze;
    let (pre, post) = (hit / fps, (len - hit) / fps);
    if let Some(s) = since.filter(|s| *s < post) {
        return Some(Pose::Collect((hit + s * fps).min(len - 0.001)));
    }
    if !well_has_arcana {
        return None;
    }
    if time_left < pre {
        return Some(Pose::Collect(hit - time_left * fps));
    }
    let (n, to_jump) = (clip_len(work), time_left - pre);
    Some(Pose::Work(match since {
        Some(s) => {
            let done = s - post;
            let span = (done + to_jump).max(1e-3);
            let loops = (span * work.fps / n).round().max(1.0);
            (done / span * loops * n).rem_euclid(n)
        }
        None => (-to_jump * work.fps).rem_euclid(n),
    }))
}

pub fn idle_frame(len: f32, fps: f32, time: f32) -> f32 {
    if len <= 0.0 { 0.0 } else { (time * fps).rem_euclid(len) }
}

// ------------------------------------------------------- facing (pure)

/// How close to straight up or down a target can be before the hero keeps
/// the side it already faces (as a share of the unit direction).
pub const SIDE_DEADZONE: f32 = 0.2;

/// Which side to face: true for right. Keeps `prev` when the target is
/// nearly straight above or below, so the hero doesn't snap back to the right.
pub fn face_right(prev: bool, to_target: Vec2) -> bool {
    let d = to_target.normalize_or_zero();
    if d.x > SIDE_DEADZONE {
        true
    } else if d.x < -SIDE_DEADZONE {
        false
    } else {
        prev
    }
}

/// The closest of 8 directions (0 = right, then clockwise on screen, since
/// y grows downward: 2 = down, 4 = left, 6 = up), and its unit vector.
pub fn dir8(to_target: Vec2) -> (usize, Vec2) {
    let step = std::f32::consts::FRAC_PI_4;
    let a = to_target.y.atan2(to_target.x);
    let i = ((a / step).round() as i32).rem_euclid(8) as usize;
    let b = i as f32 * step;
    (i, vec2(b.cos(), b.sin()))
}

/// How to draw an effect made for facing right so it points along `dir`:
/// whether to mirror it, the turn in radians about its pivot, and for
/// upright parts the shift that moves its middle to that side.
/// `centre` is the effect's middle relative to its pivot, in screen pixels.
pub fn fx_transform(dir: Vec2, rotates: bool, centre: Vec2) -> (bool, f32, Vec2) {
    let a = dir.y.atan2(dir.x);
    let left = dir.x < -1e-4;
    if rotates {
        // Mirror for the left half so the effect is never upside down.
        let rot = if left { a - std::f32::consts::PI } else { a };
        (left, rot, Vec2::ZERO)
    } else {
        let drawn = if left { vec2(-centre.x, centre.y) } else { centre };
        let len = centre.length();
        let want = dir * len;
        (left, 0.0, want - drawn)
    }
}

pub(crate) fn clip_len(c: &ClipDef) -> f32 {
    c.frames.len() as f32
}

pub(crate) fn first_hit(c: &ClipDef) -> f32 {
    c.hits.first().copied().unwrap_or(clip_len(c) * 0.5)
}

/// What a unit on the map should show right now.
pub fn pose_for(sheet: &SheetDef, u: &Unit, target_alive: bool, drawing: bool, time: f32) -> Pose {
    let phase = time + u.id as f32 * 0.37;
    if let (Some(w), Some(c)) = (sheet.work.as_ref(), sheet.collect.as_ref()) {
        if let Some(p) = collect_pose(w, c, u.work_timer, u.since_collect, drawing) {
            return p;
        }
    } else if drawing {
        if let Some(w) = sheet.work.as_ref().or(if u.is_worker() { sheet.attack.as_ref() } else { None }) {
            return Pose::Work(work_frame(clip_len(w), first_hit(w), w.fps, u.work_timer));
        }
    }
    if !u.is_worker() && u.range > 0.0 {
        if let Some(a) = sheet.attack.as_ref() {
            let second = match a.hits {
                [_, second, ..] if u.kind == UnitKind::Hero(CardKind::Hunter) => *second,
                _ => first_hit(a),
            };
            if let Some(f) = attack_frame(
                clip_len(a) - double_shot_cut(first_hit(a), second, a.fps),
                first_hit(a),
                a.fps,
                u.hit_frame,
                u.delay,
                u.anim,
                u.cooldown,
                u.has_attacked(),
                target_alive,
            ) {
                return Pose::Attack(double_shot_frame(f, first_hit(a), second, a.fps));
            }
        }
    }
    match sheet.idle.as_ref() {
        Some(i) => Pose::Idle(idle_frame(clip_len(i), i.fps, phase)),
        None => Pose::Idle(phase),
    }
}

// ------------------------------------------------------------- drawing

struct Loaded {
    tex: Texture2D,
    fx: Vec<Option<Texture2D>>,
}

/// What each unit last faced, so a target straight above or below, or one
/// that just died, doesn't make it turn. Looks only.
#[derive(Clone, Copy)]
struct Look {
    right: bool,
    dir: Vec2,
}

thread_local! {
    static TEX: RefCell<Option<Vec<Option<Loaded>>>> = const { RefCell::new(None) };
    static LOOK: RefCell<Vec<(u32, Look)>> = const { RefCell::new(Vec::new()) };
}

fn look_for(id: u32, start_right: bool, to_target: Option<Vec2>) -> Look {
    LOOK.with(|cell| {
        let mut v = cell.borrow_mut();
        let i = match v.iter().position(|(k, _)| *k == id) {
            Some(i) => i,
            None => {
                if v.len() > 256 {
                    v.remove(0);
                }
                v.push((id, Look { right: start_right, dir: vec2(if start_right { 1.0 } else { -1.0 }, 0.0) }));
                v.len() - 1
            }
        };
        if let Some(d) = to_target.filter(|d| d.length_squared() > 1e-6) {
            let l = &mut v[i].1;
            l.right = face_right(l.right, d);
            l.dir = dir8(d).1;
        }
        v[i].1
    })
}

/// The sheet names for a unit: its own, and the base hero's to fall back on.
fn keys(kind: UnitKind) -> Option<(&'static str, &'static str)> {
    Some(match kind {
        UnitKind::Summoner => ("summoner", "summoner"),
        UnitKind::Hero(k) => match k {
            CardKind::Archer => ("archer", "archer"),
            CardKind::Warrior => ("warrior", "warrior"),
            CardKind::Mage => ("mage", "mage"),
            CardKind::Cleric => ("cleric", "cleric"),
            CardKind::Hunter => ("hunter", "archer"),
            CardKind::Barbarian => ("barbarian", "warrior"),
            CardKind::FireMage => ("fire_mage", "mage"),
            CardKind::Alchemist => ("alchemist", "alchemist"),
            CardKind::Druid => ("druid", "druid"),
            CardKind::Necromancer => ("necromancer", "necromancer"),
            CardKind::Jester => ("jester", "jester"),
            CardKind::Pirate => ("pirate", "jester"),
            CardKind::Outlaw => ("outlaw", "jester"),
            _ => return None,
        },
        UnitKind::Ally(_) => return None,
    })
}

/// Which sheet to draw a unit from, and whether it is its own. An evolved
/// hero without a sheet borrows the base hero's.
fn pick_sheet(names: &[&str], kind: UnitKind) -> Option<(usize, bool)> {
    let (own, base) = keys(kind)?;
    let find = |k: &str| names.iter().position(|n| *n == k);
    find(own).map(|i| (i, true)).or_else(|| find(base).map(|i| (i, false)))
}

fn sheet_index(kind: UnitKind) -> Option<(usize, bool)> {
    let mut names = [""; 16];
    let n = SHEETS.len().min(names.len());
    for (slot, s) in names.iter_mut().zip(SHEETS) {
        *slot = s.hero;
    }
    pick_sheet(&names[..n], kind)
}

/// True when the unit is drawn from a sheet of its own.
pub fn has_own_sheet(kind: UnitKind) -> bool {
    sheet_index(kind).is_some_and(|(_, own)| own)
}

/// Tint and size for a unit. An evolved hero drawn from the base hero's sheet
/// is coloured and a bit bigger; one with its own sheet is drawn as it is.
fn tint(kind: UnitKind) -> (Color, f32) {
    if has_own_sheet(kind) && kind != UnitKind::Summoner {
        return (WHITE, 1.0);
    }
    match kind {
        UnitKind::Summoner => (WHITE, 1.15),
        UnitKind::Hero(CardKind::Hunter) => (Color::new(1.0, 0.72, 0.50, 1.0), 1.12),
        UnitKind::Hero(CardKind::Barbarian) => (Color::new(1.0, 0.55, 0.50, 1.0), 1.18),
        UnitKind::Hero(CardKind::FireMage) => (Color::new(1.0, 0.60, 0.42, 1.0), 1.12),
        _ => (WHITE, 1.0),
    }
}

pub(crate) fn load_png(png: &[u8]) -> Option<Texture2D> {
    let img = Image::from_file_with_format(png, Some(ImageFormat::Png)).ok()?;
    let t = Texture2D::from_image(&img);
    t.set_filter(FilterMode::Linear);
    Some(t)
}

fn with_sheet<R>(kind: UnitKind, f: impl FnOnce(&SheetDef, &Texture2D, &[Option<Texture2D>]) -> R) -> Option<R> {
    let (idx, _) = sheet_index(kind)?;
    TEX.with(|cell| {
        let mut slot = cell.borrow_mut();
        let list = slot.get_or_insert_with(|| {
            SHEETS
                .iter()
                .map(|s| {
                    load_png(s.png).map(|tex| Loaded { tex, fx: s.fx.iter().map(|f| load_png(f.png)).collect() })
                })
                .collect()
        });
        list[idx].as_ref().map(|l| f(&SHEETS[idx], &l.tex, &l.fx))
    })
}

pub(crate) fn frame_rect(clip: &ClipDef, f: f32) -> Rect {
    let n = clip.frames.len().max(1);
    let i = (f.floor().max(0.0) as usize).min(n - 1);
    let [x, y, w, h] = clip.frames[i];
    Rect::new(x as f32, y as f32, w as f32, h as f32)
}

/// Draws one cell with its feet at `feet`. `height` is the drawn cell height.
pub(crate) fn blit(sheet: &SheetDef, tex: &Texture2D, src: Rect, feet: Vec2, height: f32, flip: bool, color: Color) {
    let s = height / sheet.cell[1];
    let ax = if flip { sheet.cell[0] - sheet.anchor[0] } else { sheet.anchor[0] };
    let x = feet.x - ax * s;
    let y = feet.y - sheet.anchor[1] * s;
    draw_texture_ex(
        tex,
        x,
        y,
        color,
        DrawTextureParams {
            dest_size: Some(vec2(sheet.cell[0] * s, sheet.cell[1] * s)),
            source: Some(src),
            flip_x: flip,
            ..Default::default()
        },
    );
}

/// Picks the clip and frame for a pose. Without an idle clip, idle holds the
/// attack clip's first frame and breathes a little.
fn resolve<'a>(sheet: &'a SheetDef, pose: Pose) -> Option<(&'a ClipDef, f32, f32)> {
    match pose {
        Pose::Attack(f) => sheet.attack.as_ref().map(|c| (c, f, 1.0)),
        Pose::Work(f) => sheet.work.as_ref().or(sheet.attack.as_ref()).map(|c| (c, f, 1.0)),
        Pose::Collect(f) => sheet.collect.as_ref().map(|c| (c, f, 1.0)),
        Pose::Idle(t) => match sheet.idle.as_ref() {
            Some(c) => Some((c, t, 1.0)),
            None => sheet.attack.as_ref().or(sheet.work.as_ref()).map(|c| (c, 0.0, 1.0 + (t * 2.4).sin() * 0.015)),
        },
    }
}

/// Draws the effect layer for this frame, sent toward the closest of 8
/// directions. `flip` is the body's mirror, so the pivot follows the hand.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_fx(sheet: &SheetDef, fx: &FxDef, tex: &Texture2D, frames: &[[u16; 4]], f: f32, feet: Vec2, height: f32, body_flip: bool, dir: Vec2, color: Color) {
    let s = height / sheet.cell[1];
    let n = frames.len().max(1);
    let [x, y, w, h] = frames[(f.floor().max(0.0) as usize).min(n - 1)];
    let mirror_x = |px: f32| if body_flip { sheet.cell[0] - px } else { px };
    // Pivot on screen: the fx cell shares the body cell's origin.
    let pivot = feet + vec2((mirror_x(fx.pivot[0]) - mirror_x(sheet.anchor[0])) * s, (fx.pivot[1] - sheet.anchor[1]) * s);
    let centre = vec2(fx.centre[0] - fx.pivot[0], fx.centre[1] - fx.pivot[1]) * s;
    let (flip, rot, shift) = fx_transform(dir, fx.rotates, centre);
    let px = if flip { fx.cell[0] - fx.pivot[0] } else { fx.pivot[0] };
    let origin = pivot + shift - vec2(px * s, fx.pivot[1] * s);
    draw_texture_ex(
        tex,
        origin.x,
        origin.y,
        color,
        DrawTextureParams {
            dest_size: Some(vec2(fx.cell[0] * s, fx.cell[1] * s)),
            source: Some(Rect::new(x as f32, y as f32, w as f32, h as f32)),
            rotation: rot,
            flip_x: flip,
            pivot: Some(pivot + shift),
            ..Default::default()
        },
    );
}

/// Draws a unit on the map from its sheet. Returns false when there is no
/// sheet for it, so the caller draws the shape instead. `target` is where
/// its living target stands, if it has one.
pub fn draw_unit_sprite(u: &Unit, target: Option<Vec2>, drawing: bool, time: f32) -> bool {
    with_sheet(u.kind, |sheet, tex, fx_tex| {
        let pose = pose_for(sheet, u, target.is_some(), drawing, time);
        let Some((clip, f, breathe)) = resolve(sheet, pose) else { return false };
        // The sheets carry their own shadow under the feet.
        let feet = feet_at(u.pos, u.radius());
        let look = look_for(u.id, sheet.faces_right, target.map(|t| t - u.pos));
        // Face the target's side, as in the original: mirror when it is on
        // the side the sheet doesn't face.
        let flip = look.right != sheet.faces_right;
        let (tone, size) = tint(u.kind);
        let color = if u.flash > 0.0 { Color::new(1.0, 0.72 * tone.g, 0.72 * tone.b, 1.0) } else { tone };
        let h = sheet.draw_height * size * breathe;
        // Effects aimed upward go behind the hero, the rest in front.
        let mut layers: Vec<(&FxDef, &Texture2D, &[[u16; 4]], Vec2)> = Vec::new();
        for (fx, ft) in sheet.fx.iter().zip(fx_tex.iter()) {
            let Some(ft) = ft.as_ref() else { continue };
            let frames = match pose {
                Pose::Attack(_) => fx.attack,
                Pose::Work(_) => fx.work.or(fx.attack),
                Pose::Collect(_) | Pose::Idle(_) => None,
            };
            let show = match pose {
                Pose::Attack(_) if fx.until_hit => f < first_hit(clip),
                _ => true,
            };
            if let (Some(frames), true) = (frames, show) {
                // The Cleric's draw effect rises from the well, so it stays put.
                let dir = if matches!(pose, Pose::Work(_)) { vec2(if look.right { 1.0 } else { -1.0 }, 0.0) } else { look.dir };
                layers.push((fx, ft, frames, dir));
            }
        }
        for (fx, ft, frames, dir) in layers.iter().filter(|l| l.3.y < -0.5) {
            draw_fx(sheet, fx, ft, frames, f, feet, h, flip, *dir, WHITE);
        }
        blit(sheet, tex, frame_rect(clip, f), feet, h, flip, color);
        for (fx, ft, frames, dir) in layers.iter().filter(|l| l.3.y >= -0.5) {
            draw_fx(sheet, fx, ft, frames, f, feet, h, flip, *dir, WHITE);
        }
        true
    })
    .unwrap_or(false)
}

/// Where a unit's feet are drawn for a unit standing at `pos`. As in the
/// original, a hero's position is its feet: the preview follows the pointer
/// with its feet on it, and the hero is created at that same point. The
/// placed hero and the preview both use this, so they always match.
pub fn feet_at(pos: Vec2, _radius: f32) -> Vec2 {
    pos
}

/// The placement preview: the hero itself, drawn exactly where it will stand
/// (same feet, size and tint as the placed hero), over a dark shade, tinted
/// blue-grey when the spot is free and black when it isn't, as in the
/// original. Returns false with no sheet.
pub fn draw_ghost(kind: UnitKind, pos: Vec2, radius: f32, ok: bool) -> bool {
    with_sheet(kind, |sheet, tex, _| {
        let Some(clip) = sheet.idle.as_ref().or(sheet.attack.as_ref()).or(sheet.work.as_ref()) else { return false };
        let feet = feet_at(pos, radius);
        let (tone, size) = tint(kind);
        let _ = radius;
        // The original's shade: a soft dark ellipse on the ground, 25 by
        // 18.75 px, centred on the point where the feet will be.
        draw_ellipse(feet.x, feet.y, 25.0, 18.75, 0.0, Color::new(0.08, 0.08, 0.08, 0.3));
        // The original tints a free spot blue-grey and shows a black
        // silhouette where the hero can't stand.
        let c = if ok { Color::new(0.5 * tone.r, 0.5 * tone.g, 0.85 * tone.b, 0.85) } else { Color::new(0.0, 0.0, 0.0, 0.7) };
        blit(sheet, tex, frame_rect(clip, 0.0), feet, sheet.draw_height * size, false, c);
        true
    })
    .unwrap_or(false)
}

/// A still hero for cards and menus, centred on `pos`; the body is about `r * 2.4` tall.
/// Returns false when there is no sheet.
pub fn draw_icon(kind: UnitKind, pos: Vec2, r: f32) -> bool {
    with_sheet(kind, |sheet, tex, _| {
        let Some(clip) = sheet.idle.as_ref().or(sheet.attack.as_ref()).or(sheet.work.as_ref()) else { return false };
        // The body fills about a third of the cell, above the feet.
        let h = r * 7.0;
        let feet = pos + vec2(0.0, r * 1.15);
        blit(sheet, tex, frame_rect(clip, 0.0), feet, h, false, tint(kind).0);
        true
    })
    .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::*;

    // Clip numbers from the Mac session's report, resampled from 60 to 20 fps.
    const FPS: f32 = 20.0;

    fn run_cycle(len: f32, hit: f32, game_hit: f32, delay: f32) -> Vec<(f32, Option<f32>)> {
        // Step a fake unit through two attacks and record the frame shown.
        let dt = 1.0 / 240.0;
        let mut out = Vec::new();
        let mut anim = Some(0.0f32);
        let mut cooldown = 0.0f32;
        let mut attacked = false;
        let mut t = 0.0;
        while t < 2.0 * (ATTACK_END_FRAME / 60.0 + delay) {
            let f = attack_frame(len, hit, FPS, game_hit, delay, anim, cooldown, attacked, true);
            out.push((t, f));
            match anim.as_mut() {
                Some(a) => {
                    *a += dt;
                    if *a * 60.0 >= game_hit {
                        attacked = true;
                    }
                    if *a * 60.0 >= ATTACK_END_FRAME {
                        anim = None;
                        cooldown = delay;
                    }
                }
                None => {
                    cooldown -= dt;
                    if cooldown <= 0.0 {
                        cooldown = 0.0;
                        anim = Some(0.0);
                    }
                }
            }
            t += dt;
        }
        out
    }

    #[test]
    fn hit_frame_lands_with_the_damage() {
        let s = base_hero(CardKind::Warrior);
        for (len, hit, game_hit, delay) in [
            (24.0, 12.33, SUMMONER.hit_frame, SUMMONER.delay),
            (24.0, 12.33, base_hero(CardKind::Archer).hit_frame, base_hero(CardKind::Archer).delay),
            (24.0, 8.33, s.hit_frame, s.delay),
            (24.0, 13.67, base_hero(CardKind::Mage).hit_frame, base_hero(CardKind::Mage).delay),
        ] {
            let at_hit = attack_frame(len, hit, FPS, game_hit, delay, Some(game_hit / 60.0), 0.0, false, true).unwrap();
            assert!((at_hit - hit).abs() < 0.01, "hit frame {at_hit} vs {hit}");
            let before = attack_frame(len, hit, FPS, game_hit, delay, Some(game_hit / 60.0 - 0.01), 0.0, false, true).unwrap();
            assert!(before < hit);
        }
    }

    #[test]
    fn frames_move_forward_and_stay_in_the_clip() {
        for (hit, game_hit, delay) in [(12.33, 26.0, 0.4), (12.33, 19.0, 1.15), (8.33, 23.0, 0.45), (13.67, 25.0, 1.75)] {
            let seq = run_cycle(24.0, hit, game_hit, delay);
            let mut last: Option<f32> = None;
            let mut hits = 0;
            for (_, f) in &seq {
                if let Some(f) = f {
                    assert!(*f >= 0.0 && *f < 24.0);
                    if let Some(l) = last {
                        // Only a new wind-up may jump back.
                        if *f < l {
                            assert!(*f <= hit, "jumped back to {f} from {l}");
                        }
                    }
                    if last.map(|l| l < hit && *f >= hit).unwrap_or(false) {
                        hits += 1;
                    }
                }
                last = *f;
            }
            assert!(hits >= 2, "expected two drawn hits, got {hits}");
        }
    }

    #[test]
    fn fast_warrior_finishes_before_next_swing() {
        // Warrior: 0.45 s delay, the clip would run 0.8 s after the hit at 1x.
        let (len, hit, game_hit, delay) = (24.0, 8.33, 23.0, 0.45);
        let next_hit_in = (ATTACK_END_FRAME - game_hit) / 60.0 + delay + game_hit / 60.0;
        let since_hit = next_hit_in - 0.01;
        // Just before the next hit, the unit is in its next wind-up (anim running).
        let t_into_next = game_hit / 60.0 - 0.01;
        let f = attack_frame(len, hit, FPS, game_hit, delay, Some(t_into_next), 0.0, true, true).unwrap();
        assert!(f < hit && since_hit > 0.0);
        // At the end of the cooldown the follow-through is over.
        let end = attack_frame(len, hit, FPS, game_hit, delay, None, 0.0, true, false);
        assert!(end.is_none());
    }

    #[test]
    fn idle_before_first_attack_and_without_target() {
        assert_eq!(attack_frame(24.0, 12.0, FPS, 26.0, 0.4, None, 0.4, false, true), None);
        assert_eq!(attack_frame(24.0, 12.0, FPS, 19.0, 1.15, None, 0.0, true, false), None);
    }

    #[test]
    fn work_loop_hits_on_each_draw() {
        let (len, hit) = (28.0, 17.67);
        assert!((work_frame(len, hit, FPS, 0.0) - hit).abs() < 1e-4);
        assert!((work_frame(len, hit, FPS, 5.0) - (hit - 100.0).rem_euclid(len)).abs() < 1e-4);
        let f = work_frame(len, hit, FPS, 0.3);
        assert!(f >= 0.0 && f < len);
    }

    fn cleric() -> &'static SheetDef {
        SHEETS.iter().find(|s| s.hero == "cleric").unwrap()
    }

    /// Runs a real battle with a Cleric on a well holding `arcana`, and returns
    /// (Arcana it brought in this tick, its pose) for every tick.
    fn watch_cleric(arcana: i32, ticks: usize) -> Vec<(i32, Pose)> {
        let plan = crate::progression::StagePlan::roll(0, 0, &mut crate::rng::Rng::new(3));
        let mut b = crate::battle::Battle::new(&[Card::new(CardKind::Cleric)], &plan, &crate::progression::Mods::default(), 3);
        b.arcana = 500;
        b.hand.clear();
        b.hand.push(Card::new(CardKind::Cleric));
        let well = b.rings[1].pos;
        b.play_card(0, well).unwrap();
        b.rings[1].arcana = arcana;
        b.start();
        (0..ticks)
            .map(|_| {
                b.enemies.clear();
                let before = b.rings[1].arcana;
                b.update(1.0 / 60.0);
                let u = b.units.iter().find(|u| u.is_worker()).unwrap();
                (before - b.rings[1].arcana, pose_for(cleric(), u, false, b.rings[1].arcana > 0, 0.0))
            })
            .collect()
    }

    #[test]
    fn the_cleric_jumps_once_per_draw_and_peaks_as_the_arcana_comes_in() {
        let hit = first_hit(cleric().collect.as_ref().unwrap());
        // Three draws: two full ones and the last 3 Arcana, then a dry well.
        let seen = watch_cleric(CLERIC_DRAW * 2 + 3, 60 * 27);
        let (mut draws, mut jumps, mut last) = (0, 0, Pose::Idle(0.0));
        for (took, pose) in seen {
            if took > 0 {
                draws += 1;
                let Pose::Collect(f) = pose else { panic!("collected with {pose:?}") };
                assert_eq!(f.floor(), hit, "the peak shows on the very tick the Arcana comes in");
                assert!(matches!(last, Pose::Collect(f) if f < hit), "not before it: {last:?}");
            }
            if matches!(pose, Pose::Collect(_)) && !matches!(last, Pose::Collect(_)) {
                jumps += 1;
            }
            last = pose;
        }
        assert_eq!((draws, jumps), (3, 3));
        assert!(matches!(last, Pose::Idle(_)), "a dry well means no jump: {last:?}");
    }

    #[test]
    fn the_cleric_never_jumps_on_a_dry_well() {
        for (_, pose) in watch_cleric(0, 60 * 12) {
            assert!(matches!(pose, Pose::Idle(_)), "{pose:?}");
        }
    }

    #[test]
    fn the_jump_joins_the_work_loop_smoothly_at_any_pace() {
        let (w, c) = (cleric().work.as_ref().unwrap(), cleric().collect.as_ref().unwrap());
        let (hit, dt) = (first_hit(c), 1.0 / 240.0);
        for period in [5.0f32, 4.6, 2.5, 1.0, 0.7, 0.6, 0.3] {
            let (mut t, mut peak, mut last) = (0.0, 0, Pose::Collect(hit));
            while t < period - dt {
                t += dt;
                let p = collect_pose(w, c, period - t, Some(t), true).unwrap();
                match (last, p) {
                    // Off the ground and back only through the clips' shared first frame.
                    (Pose::Collect(a), Pose::Work(b)) => assert!(a > clip_len(c) - 1.0 && b < 1.0, "{period}: {a} to {b}"),
                    (Pose::Work(a), Pose::Collect(b)) => assert!((a < 1.0 || a > clip_len(w) - 1.0) && b < 1.0, "{period}: {a} to {b}"),
                    (Pose::Collect(a), Pose::Collect(b)) if a < hit && b >= hit => peak += 1,
                    _ => {}
                }
                last = p;
            }
            assert!(matches!(last, Pose::Collect(f) if f < hit && f > hit - 1.0), "{period}: {last:?}");
            assert_eq!(peak, 0, "{period}: no jump away from a draw");
        }
    }

    #[test]
    fn picks_the_closest_of_eight_directions() {
        let names = [(1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (-1.0, 1.0), (-1.0, 0.0), (-1.0, -1.0), (0.0, -1.0), (1.0, -1.0)];
        for (i, (x, y)) in names.iter().enumerate() {
            let (got, v) = dir8(vec2(*x, *y) * 37.0);
            assert_eq!(got, i, "direction {i}");
            assert!((v - vec2(*x, *y).normalize()).length() < 1e-4);
        }
        // Boundaries sit halfway between two directions (22.5 degrees).
        let near = |deg: f32| dir8(vec2(deg.to_radians().cos(), deg.to_radians().sin())).0;
        assert_eq!(near(22.0), 0);
        assert_eq!(near(23.0), 1);
        assert_eq!(near(-22.0), 0);
        assert_eq!(near(-23.0), 7);
        assert_eq!(near(179.0), 4);
        assert_eq!(near(-179.0), 4);
        assert_eq!(near(157.0), 3);
        assert_eq!(near(158.0), 4);
    }

    #[test]
    fn faces_the_targets_side_and_keeps_it_straight_up_or_down() {
        assert!(face_right(false, vec2(30.0, 5.0)));
        assert!(!face_right(true, vec2(-30.0, -5.0)));
        // Straight up or down: keep the last side, never snap to the right.
        assert!(!face_right(false, vec2(0.0, -50.0)));
        assert!(!face_right(false, vec2(3.0, 50.0)));
        assert!(face_right(true, vec2(-3.0, 50.0)));
        // Just past the dead zone the hero turns.
        assert!(face_right(false, vec2(0.25, 0.97)));
        assert!(!face_right(true, vec2(-0.25, 0.97)));
        // No target direction: keep the side.
        assert!(!face_right(false, Vec2::ZERO));
    }

    #[test]
    fn effects_point_at_the_target_and_never_turn_upside_down() {
        let c = vec2(40.0, -10.0);
        // Right: as drawn.
        assert_eq!(fx_transform(vec2(1.0, 0.0), true, c), (false, 0.0, Vec2::ZERO));
        // Left: mirrored, no turn.
        let (f, r, _) = fx_transform(vec2(-1.0, 0.0), true, c);
        assert!(f && r.abs() < 1e-5);
        // Down: turned a quarter clockwise.
        let (f, r, _) = fx_transform(vec2(0.0, 1.0), true, c);
        assert!(!f && (r - std::f32::consts::FRAC_PI_2).abs() < 1e-5);
        // Up-left: mirrored and turned so it points up-left.
        let d = vec2(-1.0, -1.0).normalize();
        let (f, r, _) = fx_transform(d, true, c);
        assert!(f);
        let pointing = vec2(-r.cos(), -r.sin());
        assert!((pointing - d).length() < 1e-4);
        // Upright parts never turn, and their middle moves to that side.
        for i in 0..8 {
            let a = i as f32 * std::f32::consts::FRAC_PI_4;
            let d = vec2(a.cos(), a.sin());
            let (f, r, shift) = fx_transform(d, false, c);
            assert_eq!(r, 0.0);
            let drawn = if f { vec2(-c.x, c.y) } else { c };
            let at = drawn + shift;
            assert!((at - d * c.length()).length() < 1e-3);
        }
    }

    #[test]
    fn the_hunters_second_shot_follows_its_second_arrow() {
        // Clip hits at 9 and 14 of 24 frames, at 20 fps.
        let (a, b) = (9.0, 14.0);
        let quick = SECOND_ARROW * FPS;
        assert_eq!(double_shot_frame(5.0, a, b, FPS), 5.0);
        assert_eq!(double_shot_frame(a, a, b, FPS), a);
        assert!((double_shot_frame(a + quick, a, b, FPS) - b).abs() < 1e-4);
        let short = 24.0 - double_shot_cut(a, b, FPS);
        assert!((double_shot_frame(short, a, b, FPS) - 24.0).abs() < 1e-4);
        // One drawn shot: nothing changes.
        assert_eq!(double_shot_cut(a, a, FPS), 0.0);
        assert_eq!(double_shot_frame(17.0, a, a, FPS), 17.0);
    }

    #[test]
    fn evolved_heroes_use_their_own_sheet_or_borrow_the_base_one() {
        let hunter = UnitKind::Hero(CardKind::Hunter);
        assert_eq!(pick_sheet(&["archer", "hunter"], hunter), Some((1, true)));
        assert_eq!(pick_sheet(&["summoner", "archer"], hunter), Some((1, false)));
        assert_eq!(pick_sheet(&["mage"], UnitKind::Hero(CardKind::FireMage)), Some((0, false)));
        assert_eq!(pick_sheet(&["warrior", "barbarian"], UnitKind::Hero(CardKind::Barbarian)), Some((1, true)));
        assert_eq!(pick_sheet(&["warrior", "barbarian"], UnitKind::Hero(CardKind::Warrior)), Some((0, true)));
        assert_eq!(pick_sheet(&["warrior"], hunter), None);
    }

    #[test]
    fn empty_table_means_shapes() {
        // With no imported sheets every hero falls back to shapes.
        if SHEETS.is_empty() {
            assert!(SHEETS.iter().all(|s| s.hero.is_empty()));
        }
    }
}
