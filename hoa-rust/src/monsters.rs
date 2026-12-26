//! Animated monster sprites (looks only).
//!
//! The frames come from tools/import_monsters.py, which copies the sheets
//! into assets/monsters/ and writes src/monster_sheets.rs. A monster with no
//! sheet is still drawn from shapes by draw.rs.
//!
//! A sheet holds, per monster:
//! - walk: a loop (a hop, a waddle or a hover), staying in place;
//! - attack: one blow with its hit frame, also staying in place. The game
//!   moves the body toward the target itself, so the blow goes the right way
//!   in every direction without extra sheets;
//! - idle and skill: optional.
//! Monsters hit on contact and then every 2 s, so there is no wait inside the
//! rules to fit a wind-up in. The wind-up is played early instead: while the
//! last steps are walked, and while the cooldown runs out.

use crate::battle::Enemy;
use crate::data::*;
use crate::map::{persp_dist, PERSPECTIVE};
use crate::monster_sheets::MONSTERS;
use crate::sprites::{blit, clip_len, dir8, draw_fx, face_right, first_hit, frame_rect, load_png, ClipDef, SheetDef};
use macroquad::prelude::*;
use std::cell::RefCell;

pub struct MonsterDef {
    pub kind: EnemyKind,
    /// `work` holds the walk loop. `draw_height` is not used: the size on the
    /// map follows the monster's radius.
    pub sheet: SheetDef,
    /// The resting body, feet to the top of the ball without horns, helmet
    /// spikes, eyestalks or weapons, in cell pixels.
    pub body_height: f32,
    pub skill: Option<ClipDef>,
    /// Where a gaze starts, in cell pixels.
    pub eye: Option<[f32; 2]>,
}

/// Drawn body height as a multiple of the radius the rules use. The shapes
/// were about this tall, so sizes on the map stay as they were.
pub const BODY_PER_RADIUS: f32 = 2.0;
/// The feet, below the monster's position, as a share of its radius.
const FEET: f32 = 0.85;
/// How far it must walk before it may turn round, in pixels.
const TURN_AFTER: f32 = 3.0;
/// Seconds around a blow that no skill may cover.
const SLAM_KEEPS: f32 = 0.3;

// ------------------------------------------------------------ timing (pure)

/// The attack clip's frame, or None to walk or idle. `cooldown` counts down
/// from `delay` after a blow, `next` is the time to the next blow if one is
/// coming. Frames before `hit` are the wind-up, the rest the follow-through.
pub fn blow_frame(len: f32, hit: f32, fps: f32, delay: f32, cooldown: f32, next: Option<f32>) -> Option<f32> {
    if cooldown > 0.0 {
        let since = (delay - cooldown).max(0.0);
        let room = (delay - hit / fps).max(0.05);
        let speed = ((len - hit) / fps / room).max(1.0);
        let f = hit + since * fps * speed;
        if f < len {
            return Some(f);
        }
    }
    let f = hit - next?.max(0.0) * fps;
    (f >= 0.0).then_some(f)
}

/// How far into its jump at the target the body is (0 to 1), for a frame of
/// the attack clip: fast in, slower out, all the way there on the hit.
pub fn lunge(f: f32, hit: f32, fps: f32) -> f32 {
    let t = (f - hit) / fps;
    let k = if t < 0.0 { 1.0 + t / 0.12 } else { 1.0 - t / 0.25 };
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// Seconds until a walking monster can hit its target, in a straight line.
/// Measures reach the way battle.rs does: an ellipse for bosses, and the
/// looser up-and-down distance for the rest.
fn contact_in(kind: EnemyKind, pos: Vec2, target: Vec2, speed_mult: f32) -> f32 {
    let to = target - pos;
    let measured = if kind.is_boss() { vec2(to.x, to.y / PERSPECTIVE).length() } else { persp_dist(pos, target) };
    let left = (1.0 - kind.reach() / measured.max(0.001)).max(0.0);
    to.length() * left / (kind.stats().speed * speed_mult).max(1.0)
}

// ------------------------------------------------------------- drawing

struct Loaded {
    tex: Texture2D,
    fx: Vec<Option<Texture2D>>,
}

/// What a monster was doing on the last frame drawn. Looks only.
#[derive(Clone, Copy)]
struct Memory {
    id: u32,
    right: bool,
    /// Where it stood when its side was last checked.
    from: Vec2,
    quarters: u8,
    /// The monster's own clock when its skill last went off.
    skill_at: f32,
}

thread_local! {
    static TEX: RefCell<Option<Vec<Option<Loaded>>>> = const { RefCell::new(None) };
    static MEMORY: RefCell<Vec<Memory>> = const { RefCell::new(Vec::new()) };
}

fn with_monster<R>(kind: EnemyKind, f: impl FnOnce(&MonsterDef, &Loaded) -> R) -> Option<R> {
    let i = MONSTERS.iter().position(|m| m.kind == kind)?;
    TEX.with(|cell| {
        let mut slot = cell.borrow_mut();
        let list = slot.get_or_insert_with(|| {
            MONSTERS
                .iter()
                .map(|m| {
                    load_png(m.sheet.png)
                        .map(|tex| Loaded { tex, fx: m.sheet.fx.iter().map(|x| load_png(x.png)).collect() })
                })
                .collect()
        });
        list[i].as_ref().map(|l| f(&MONSTERS[i], l))
    })
}

/// The monster's own clock in seconds: stops while it is stunned or paused.
fn clock(e: &Enemy) -> f32 {
    e.phase / 6.0
}

fn remember(e: &Enemy, target: Option<Vec2>) -> Memory {
    MEMORY.with(|cell| {
        let mut v = cell.borrow_mut();
        let i = v.iter().position(|m| m.id == e.id).unwrap_or_else(|| {
            if v.len() > 512 {
                v.remove(0);
            }
            // Walking in from the left means looking right.
            let right = e.pos.x < 400.0;
            v.push(Memory { id: e.id, right, from: e.pos, quarters: 0, skill_at: f32::MIN });
            v.len() - 1
        });
        let m = &mut v[i];
        if e.quarters_lost() < m.quarters {
            // Another stage reusing the id.
            *m = Memory { quarters: 0, skill_at: f32::MIN, from: e.pos, ..*m };
        }
        if e.quarters_lost() > m.quarters {
            m.quarters = e.quarters_lost();
            m.skill_at = clock(e);
        }
        if e.attacking {
            if let Some(t) = target {
                m.right = face_right(m.right, t - e.pos);
            }
            m.from = e.pos;
        } else if e.pos.distance(m.from) >= TURN_AFTER {
            m.right = face_right(m.right, e.pos - m.from);
            m.from = e.pos;
        }
        *m
    })
}

fn scale_for(m: &MonsterDef, r: f32) -> f32 {
    m.sheet.cell[1] * r * BODY_PER_RADIUS / m.body_height
}

/// Draws a monster on the map from its sheet. Returns false when it has none.
pub fn draw_enemy_sprite(e: &Enemy, target: Option<Vec2>, speed_mult: f32) -> bool {
    with_monster(e.kind, |m, tex| {
        let r = e.radius();
        let look = remember(e, target);
        let now = clock(e);
        let flip = look.right != m.sheet.faces_right;
        let height = scale_for(m, r);
        let mut feet = e.pos + vec2(0.0, r * FEET);
        let color = if e.flash > 0.0 { Color::new(1.0, 0.72, 0.72, 1.0) } else { WHITE };

        // Stunned: it holds still.
        let blow = m.sheet.attack.as_ref().filter(|_| e.stun <= 0.0).and_then(|a| {
            let next = if e.attacking { Some(e.cooldown) } else { target.map(|t| contact_in(e.kind, e.pos, t, speed_mult).max(e.cooldown)) };
            blow_frame(clip_len(a), first_hit(a), a.fps, ENEMY_ATTACK_DELAY, e.cooldown, next).map(|f| (a, f))
        });
        // The King's Babies pop out right then, so his spit beats a wind-up,
        // though not a slam that is landing.
        let landing = blow.is_some_and(|(a, f)| (f - first_hit(a)).abs() < a.fps * SLAM_KEEPS);
        let free = blow.is_none() || (e.kind == EnemyKind::SlimeKing && !landing);
        let skill = m.skill.as_ref().filter(|_| e.stun <= 0.0 && free).and_then(|s| {
            let f = match e.kind {
                // Its heal comes round on a timer, so the wind-up can lead it.
                EnemyKind::SkullLord => {
                    blow_frame(clip_len(s), first_hit(s), s.fps, SKULL_HEAL.2, e.skill_timer(), Some(e.skill_timer()))?
                }
                _ => first_hit(s) + (now - look.skill_at) * s.fps,
            };
            (f >= 0.0 && f < clip_len(s)).then_some((s, f))
        });
        let blow = blow.filter(|_| skill.is_none());
        let (clip, f) = if let Some(b) = blow {
            b
        } else if let Some(s) = skill {
            s
        } else {
            let still = e.attacking || e.stun > 0.0;
            let Some(c) = m.sheet.idle.as_ref().filter(|_| still).or(m.sheet.work.as_ref()) else { return false };
            (c, (now * c.fps).rem_euclid(clip_len(c)))
        };

        let aim = target.map(|t| t - e.pos).unwrap_or(vec2(if look.right { 1.0 } else { -1.0 }, 0.0));
        if let (Some((a, f)), true) = (blow, e.kind != EnemyKind::ElderBeholder) {
            let far = r * if e.kind.is_boss() { 0.35 } else { 0.7 };
            feet += aim.normalize_or_zero() * far * lunge(f, first_hit(a), a.fps);
        }
        // Effect layers (a sword's trail) go to the closest of 8 directions.
        let dir = dir8(aim).1;
        let fx = |front: bool| {
            if blow.is_none() || (dir.y >= -0.5) != front {
                return;
            }
            for (x, t) in m.sheet.fx.iter().zip(tex.fx.iter()) {
                if let (Some(t), Some(frames)) = (t.as_ref(), x.attack) {
                    draw_fx(&m.sheet, x, t, frames, f, feet, height, flip, dir, WHITE);
                }
            }
        };
        fx(false);
        blit(&m.sheet, &tex.tex, frame_rect(clip, f), feet, height, flip, color);
        fx(true);
        true
    })
    .unwrap_or(false)
}

/// Where the Elder Beholder's gaze leaves from: its eye when it has a sheet.
pub fn gaze_from(pos: Vec2, to: Vec2) -> Vec2 {
    let kind = EnemyKind::ElderBeholder;
    with_monster(kind, |m, _| {
        let eye = m.eye?;
        let r = kind.stats().radius;
        let s = scale_for(m, r) / m.sheet.cell[1];
        let side = if (to.x >= pos.x) == m.sheet.faces_right { 1.0 } else { -1.0 };
        Some(pos + vec2(0.0, r * FEET) + vec2((eye[0] - m.sheet.anchor[0]) * side, eye[1] - m.sheet.anchor[1]) * s)
    })
    .flatten()
    .unwrap_or(pos + vec2(0.0, -4.0))
}

/// A still monster for menus and the next stage's list, centred on `pos`.
pub fn draw_icon(kind: EnemyKind, pos: Vec2, r: f32) -> bool {
    with_monster(kind, |m, tex| {
        let Some(c) = m.sheet.idle.as_ref().or(m.sheet.work.as_ref()) else { return false };
        blit(&m.sheet, &tex.tex, frame_rect(c, 0.0), pos + vec2(0.0, r), scale_for(m, r), false, WHITE);
        true
    })
    .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEN: f32 = 24.0;
    const HIT: f32 = 10.0;
    const FPS: f32 = 20.0;

    #[test]
    fn the_drawn_blow_lands_with_the_damage() {
        let d = ENEMY_ATTACK_DELAY;
        // The moment damage is dealt the cooldown restarts.
        assert_eq!(blow_frame(LEN, HIT, FPS, d, d, Some(d)), Some(HIT));
        // Just before the next one the wind-up has almost reached the hit.
        let f = blow_frame(LEN, HIT, FPS, d, 0.05, Some(0.05)).unwrap();
        assert!((f - (HIT - 1.0)).abs() < 0.01);
    }

    #[test]
    fn it_rests_between_blows_and_never_jumps_ahead() {
        let d = ENEMY_ATTACK_DELAY;
        let mut last = HIT;
        let mut rested = false;
        for i in 1..=200 {
            let cd = d - d * i as f32 / 200.0;
            match blow_frame(LEN, HIT, FPS, d, cd, Some(cd)) {
                Some(f) => {
                    assert!((f - last).abs() < 1.0 || rested, "jump from {last} to {f}");
                    last = f;
                }
                None => {
                    rested = true;
                    last = 0.0;
                }
            }
        }
        assert!(rested);
        assert!((last - HIT).abs() < 0.3);
    }

    #[test]
    fn a_long_clip_is_sped_up_to_fit() {
        // 5 s of follow-through has to fit in the 2 s between blows.
        let d = ENEMY_ATTACK_DELAY;
        let end = blow_frame(110.0, HIT, FPS, d, HIT / FPS + 0.01, Some(HIT / FPS + 0.01)).unwrap();
        assert!(end > 108.0, "{end}");
    }

    #[test]
    fn it_winds_up_on_the_last_steps_only() {
        let d = ENEMY_ATTACK_DELAY;
        assert_eq!(blow_frame(LEN, HIT, FPS, d, 0.0, Some(3.0)), None);
        assert_eq!(blow_frame(LEN, HIT, FPS, d, 0.0, None), None);
        assert!(blow_frame(LEN, HIT, FPS, d, 0.0, Some(0.2)).is_some());
    }

    #[test]
    fn arrival_is_when_the_battle_says_it_can_hit() {
        use crate::map::in_range;
        let at = vec2(300.0, 200.0);
        for kind in [EnemyKind::Baby, EnemyKind::SlimeKing, EnemyKind::SkullLord, EnemyKind::ElderBeholder] {
            for i in 0..16 {
                let dir = Vec2::from_angle(i as f32 * std::f32::consts::TAU / 16.0);
                let pos = at + dir * 160.0;
                let t = contact_in(kind, pos, at, 1.0);
                let hits = |secs: f32| {
                    let p = pos - dir * kind.stats().speed * secs;
                    if kind.is_boss() { in_range(p, at, kind.reach()) } else { persp_dist(p, at) <= kind.reach() }
                };
                assert!(!hits(t - 0.05) && hits(t + 0.05), "{kind:?} direction {i}");
            }
        }
    }

    #[test]
    fn the_jump_peaks_on_the_hit() {
        assert_eq!(lunge(HIT, HIT, FPS), 1.0);
        assert_eq!(lunge(0.0, HIT, FPS), 0.0);
        assert_eq!(lunge(LEN, HIT, FPS), 0.0);
    }
}
