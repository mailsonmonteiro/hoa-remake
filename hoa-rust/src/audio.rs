//! Sound and music (change 21). Changes no rule or number.
//!
//! The battle and the screens only say what happened: `audio::play(Sfx::X)`.
//! Once a frame, `Player::frame` turns that into sounds, so twenty hits in one
//! frame (or in one frame at 20x speed) are one slightly louder sound and not
//! twenty. The browser side is web/hoa_audio.js. The native build has no
//! sound; HOA_AUDIO_LOG=1 prints what would play.
//!
//! The files are bought and live outside this repo (see build.rs). A sound
//! called `sword_hit` is `sword_hit.mp3`, with takes `sword_hit_2.mp3`,
//! `sword_hit_3.mp3` that are picked in turn at random. Missing files are
//! simply silent.

use crate::data::EnemyKind;
use macroquad::prelude::Vec2;
use std::cell::RefCell;

include!(concat!(env!("OUT_DIR"), "/sounds.rs"));

macro_rules! sounds {
    ($($id:ident $file:literal $vol:literal $rate:literal $vary:literal $gap:literal $voices:literal;)*) => {
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        pub enum Sfx { $($id),* }
        impl Sfx {
            pub const ALL: &'static [Sfx] = &[$(Sfx::$id),*];
            pub fn def(self) -> Def {
                match self { $(Sfx::$id => Def { file: $file, vol: $vol, rate: $rate, vary: $vary, gap: $gap, voices: $voices }),* }
            }
        }
    };
}

/// How one sound plays.
pub struct Def {
    pub file: &'static str,
    /// 0 to 1, on files already levelled by tools/import_sounds.py.
    pub vol: f32,
    /// Speed and pitch, and how far each play may stray from it.
    pub rate: f32,
    pub vary: f32,
    /// Shortest time between two of the same, and how many may overlap.
    pub gap: f64,
    pub voices: u32,
}

sounds! {
    // what          file            vol   rate  vary  gap   voices
    SwordHit         "sword_hit"     0.50  1.00  0.08  0.06  3;
    HeavyHit         "sword_hit"     0.60  0.78  0.06  0.08  2;
    Stomp            "slam"          0.55  1.00  0.05  0.15  2;
    BowShot          "bow_shot"      0.32  1.00  0.08  0.06  3;
    ArrowHit         "arrow_hit"     0.32  1.00  0.10  0.06  3;
    MageCast         "magic_cast"    0.32  1.00  0.08  0.09  3;
    SummonerCast     "magic_cast"    0.30  1.22  0.06  0.12  2;
    FireCast         "fire"          0.34  1.05  0.08  0.09  2;
    FireHit          "fire_hit"      0.46  1.00  0.06  0.09  3;
    Curse            "curse"         0.34  1.00  0.05  0.15  2;
    Thunder          "thunder"       0.70  1.00  0.05  0.05  3;
    SlimeHit         "slime_hit"     0.30  1.00  0.12  0.08  3;
    SlimeDeath       "slime_death"   0.36  1.00  0.12  0.06  4;
    BossAttack       "boss_attack"   0.65  1.00  0.05  0.20  2;
    BossSkill        "boss_attack"   0.50  0.80  0.04  0.30  2;
    BossArrives      "boss_attack"   1.00  0.65  0.00  1.00  1;
    BossDeath        "boss_death"    1.00  1.00  0.00  0.50  1;
    HeroPlaced       "hero_placed"   0.60  0.92  0.05  0.05  3;
    HeroLost         "hero_lost"     0.60  1.00  0.05  0.15  2;
    CardPick         "card_pick"     0.50  1.00  0.05  0.03  3;
    CardDraw         "card_pick"     0.28  1.15  0.05  0.10  2;
    CardDiscard      "card_discard"  0.55  1.00  0.04  0.05  2;
    Spell            "spell"         0.50  1.22  0.05  0.10  2;
    Click            "button"        0.45  1.00  0.03  0.03  3;
    Arcana           "arcana"        0.42  1.00  0.05  0.10  3;
    FlaskThrow       "card_discard"  0.30  1.25  0.08  0.10  2;
    FlaskBreak       "slime_hit"     0.36  1.35  0.10  0.08  3;
    Roots            "slam"          0.24  1.35  0.08  0.12  2;
    TreeGrows        "spell"         0.34  0.75  0.05  0.20  2;
    DeadRise         "curse"         0.30  0.80  0.06  0.15  2;
    CardThrow        "bow_shot"      0.42  1.15  0.05  0.05  2;
    MalletHit        "sword_hit"     0.46  0.88  0.12  0.06  3;
    Blunderbuss      "fire_hit"      0.55  0.72  0.06  0.12  2;
    RifleShot        "fire_hit"      0.26  1.55  0.08  0.06  3;
    Loot             "arcana"        0.40  1.30  0.05  0.08  3;
    LevelUp          "level_up"      0.55  1.00  0.03  0.10  2;
    Evolve           "level_up"      0.70  0.85  0.02  0.10  1;
    WaveStart        "wave_start"    0.60  1.00  0.02  2.00  1;
    StageClear       "stage_clear"   0.85  1.00  0.00  1.00  1;
    Defeat           "defeat"        0.90  1.00  0.00  1.00  1;
    Victory          "victory"       0.90  1.00  0.00  1.00  1;
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Track {
    Menu,
    Battle,
    Boss(EnemyKind),
}

impl Track {
    pub fn file(self) -> &'static str {
        match self {
            Track::Menu => "music_menu",
            Track::Battle => "music_battle",
            Track::Boss(EnemyKind::SkullLord) => "music_skull_lord",
            Track::Boss(EnemyKind::ElderBeholder) => "music_elder_beholder",
            Track::Boss(_) => "music_slime_king",
        }
    }
}

// ------------------------------------------------------- what happened

const N: usize = Sfx::ALL.len();

thread_local! {
    /// For each sound: how often it was asked for since the last frame, and
    /// the sum of where (x, 0 to 1), to place it left or right.
    static ASKED: RefCell<[(u32, f32); N]> = const { RefCell::new([(0, 0.0); N]) };
}

/// Something happened that has a sound, in the middle.
pub fn play(s: Sfx) {
    ask(s, 0.5);
}

/// The same, at a place on the map.
pub fn play_at(s: Sfx, at: Vec2) {
    ask(s, (at.x / crate::map::FIELD_W).clamp(0.0, 1.0));
}

fn ask(s: Sfx, x: f32) {
    ASKED.with_borrow_mut(|a| {
        a[s as usize].0 += 1;
        a[s as usize].1 += x;
    });
}

fn take() -> [(u32, f32); N] {
    ASKED.with_borrow_mut(|a| std::mem::replace(a, [(0, 0.0); N]))
}

/// What was asked for since the last call, for tests.
#[cfg(test)]
pub fn drain() -> Vec<(Sfx, u32)> {
    let a = take();
    Sfx::ALL.iter().map(|&s| (s, a[s as usize].0)).filter(|(_, n)| *n > 0).collect()
}

// ------------------------------------------------------------- the player

/// One sound to start now.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Shot {
    pub sfx: Sfx,
    pub vol: f32,
    pub rate: f32,
    /// -1 left to 1 right.
    pub pan: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Settings {
    pub music: f32,
    pub effects: f32,
    pub muted: bool,
}

pub struct Player {
    pub settings: Settings,
    last: [f64; N],
    /// The files of each sound, and the one played last.
    takes: Vec<Vec<usize>>,
    last_take: [usize; N],
    rng: crate::rng::Rng,
    track: Option<Track>,
    quiet: bool,
    log: bool,
}

/// `sword_hit` and `sword_hit_2` are takes of the same sound; `sword_hits` isn't.
fn is_take(file: &str, sound: &str) -> bool {
    file.strip_prefix(sound)
        .is_some_and(|r| r.is_empty() || r.strip_prefix('_').is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())))
}

impl Player {
    pub fn new(seed: u64) -> Self {
        for (i, (_, bytes)) in FILES.iter().enumerate() {
            host::add(i, bytes);
        }
        let p = Player {
            settings: host::load_settings(),
            last: [-100.0; N],
            takes: Sfx::ALL
                .iter()
                .map(|s| (0..FILES.len()).filter(|&i| is_take(FILES[i].0, s.def().file)).collect())
                .collect(),
            last_take: [usize::MAX; N],
            rng: crate::rng::Rng::new(seed),
            track: None,
            quiet: false,
            log: cfg!(not(target_arch = "wasm32")) && std::env::var("HOA_AUDIO_LOG").is_ok(),
        };
        host::set_settings(p.settings);
        p
    }

    pub fn has_sound() -> bool {
        !FILES.is_empty()
    }

    pub fn set(&mut self, s: Settings) {
        if s != self.settings {
            self.settings = s;
            host::set_settings(s);
        }
    }

    /// Once a frame. `now`: seconds, real time. `track`: the music that fits,
    /// None for silence. `quiet`: the game is paused.
    pub fn frame(&mut self, now: f64, track: Option<Track>, quiet: bool, fast: bool) {
        for s in self.pick(now, take(), fast) {
            let i = s.sfx as usize;
            let takes = &self.takes[i];
            let file = match takes.len() {
                0 => None,
                1 => Some(takes[0]),
                n => {
                    // Never the same take twice running.
                    let mut k = self.rng.below(n);
                    if takes[k] == self.last_take[i] {
                        k = (k + 1) % n;
                    }
                    Some(takes[k])
                }
            };
            if self.log {
                println!("{now:8.2}  {:?}  {}  vol {:.2} pitch {:.2} pan {:+.2}", s.sfx, file.map_or("(no file)", |f| FILES[f].0), s.vol, s.rate, s.pan);
            }
            if let Some(f) = file {
                self.last_take[i] = f;
                host::sfx(f, s, s.sfx.def().voices);
            }
        }
        if track != self.track {
            self.track = track;
            // A boss without its own track keeps the battle's.
            let find = |t: Track| FILES.iter().position(|(n, _)| n.split('-').next() == Some(t.file()));
            let file = track.and_then(|t| find(t).or_else(|| if t == Track::Menu { None } else { find(Track::Battle) }));
            if self.log {
                println!("{now:8.2}  music {track:?}  {}", file.map_or("(no file)", |f| FILES[f].0));
            }
            host::music(file, file.and_then(|f| FILES[f].0.rsplit_once('-')?.1.parse().ok()).unwrap_or(0.0) / 1000.0);
        }
        if quiet != self.quiet {
            self.quiet = quiet;
            if self.log {
                println!("{now:8.2}  {}", if quiet { "quiet" } else { "sound back" });
            }
            host::quiet(quiet);
        }
    }

    /// Which of the asked sounds start now, how loud, how high and where.
    fn pick(&mut self, now: f64, asked: [(u32, f32); N], fast: bool) -> Vec<Shot> {
        let mut out = Vec::new();
        for &sfx in Sfx::ALL {
            let (n, x) = asked[sfx as usize];
            let d = sfx.def();
            if n == 0 || now - self.last[sfx as usize] < d.gap {
                continue;
            }
            self.last[sfx as usize] = now;
            // Many at once: a little louder, never more than 1.4 times.
            let crowd = (1.0 + 0.12 * (n - 1) as f32).min(1.4);
            // At 20x the fight is a blur, so its sounds step back.
            let blur = if fast && d.gap < 0.5 { 0.6 } else { 1.0 };
            out.push(Shot {
                sfx,
                vol: (d.vol * crowd * blur).min(1.0),
                rate: d.rate * (1.0 + d.vary * self.rng.range(-1.0, 1.0)),
                pan: ((x / n as f32) * 2.0 - 1.0) * 0.45,
            });
        }
        out
    }
}

// ------------------------------------------------------------- the browser

#[cfg(target_arch = "wasm32")]
mod host {
    use super::{Settings, Shot};

    // web/hoa_audio.js. If the page has no such script, the loader puts
    // empty functions here and the game is silent.
    #[link(wasm_import_module = "env")]
    unsafe extern "C" {
        fn hoa_audio_add(id: u32, ptr: *const u8, len: u32);
        fn hoa_audio_sfx(id: u32, vol: f32, rate: f32, pan: f32, voices: u32);
        /// `every`: seconds from the start of one round to the next.
        fn hoa_audio_music(id: i32, every: f32);
        fn hoa_audio_quiet(on: u32);
        fn hoa_audio_set(music: f32, effects: f32, muted: u32);
        /// 0 music, 1 effects, 2 muted; below 0 when nothing is remembered.
        fn hoa_audio_get(which: u32) -> f32;
    }
    /// Matches `version` in hoa_audio.js; the page's loader compares them.
    #[unsafe(no_mangle)]
    pub extern "C" fn hoa_audio_crate_version() -> u32 {
        1
    }
    pub fn add(id: usize, b: &'static [u8]) {
        unsafe { hoa_audio_add(id as u32, b.as_ptr(), b.len() as u32) }
    }
    pub fn sfx(id: usize, s: Shot, voices: u32) {
        unsafe { hoa_audio_sfx(id as u32, s.vol, s.rate, s.pan, voices) }
    }
    pub fn music(id: Option<usize>, every: f32) {
        unsafe { hoa_audio_music(id.map_or(-1, |i| i as i32), every) }
    }
    pub fn quiet(on: bool) {
        unsafe { hoa_audio_quiet(on as u32) }
    }
    pub fn set_settings(s: Settings) {
        unsafe { hoa_audio_set(s.music, s.effects, s.muted as u32) }
    }
    pub fn load_settings() -> Settings {
        let get = |i, or: f32| {
            let v = unsafe { hoa_audio_get(i) };
            if (0.0..=1.0).contains(&v) { v } else { or }
        };
        Settings { music: get(0, super::MUSIC_START), effects: get(1, super::EFFECTS_START), muted: get(2, 0.0) > 0.5 }
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod host {
    use super::{Settings, Shot};
    pub fn add(_: usize, _: &'static [u8]) {}
    pub fn sfx(_: usize, _: Shot, _: u32) {}
    pub fn music(_: Option<usize>, _: f32) {}
    pub fn quiet(_: bool) {}
    pub fn set_settings(_: Settings) {}
    pub fn load_settings() -> Settings {
        Settings { music: super::MUSIC_START, effects: super::EFFECTS_START, muted: false }
    }
}

/// Where both sliders stand on the first visit.
const MUSIC_START: f32 = 0.5;
const EFFECTS_START: f32 = 0.8;

#[cfg(test)]
mod tests {
    use super::*;
    use macroquad::prelude::vec2;

    #[test]
    fn many_at_once_are_one_sound() {
        let mut p = Player::new(1);
        drain();
        for _ in 0..40 {
            play_at(Sfx::SwordHit, vec2(800.0, 100.0));
        }
        let shots = p.pick(1.0, take(), false);
        assert_eq!(shots.len(), 1);
        assert!(shots[0].vol <= Sfx::SwordHit.def().vol * 1.41, "{shots:?}");
        assert!(shots[0].pan > 0.4, "a hit on the right comes from the right");
        // The next one waits for the gap.
        play(Sfx::SwordHit);
        assert!(p.pick(1.02, take(), false).is_empty());
        play(Sfx::SwordHit);
        assert_eq!(p.pick(1.10, take(), false).len(), 1);
    }

    #[test]
    fn pitch_varies_a_little() {
        let mut p = Player::new(2);
        let mut seen = Vec::new();
        for i in 0..50 {
            drain();
            play(Sfx::SwordHit);
            let r = p.pick(i as f64, take(), false)[0].rate;
            assert!((0.91..=1.09).contains(&r), "{r}");
            seen.push(r);
        }
        assert!(seen.iter().any(|r| *r < 0.96) && seen.iter().any(|r| *r > 1.04));
    }

    #[test]
    fn takes_go_by_number() {
        assert!(is_take("sword_hit", "sword_hit") && is_take("sword_hit_2", "sword_hit"));
        assert!(!is_take("sword_hit_big", "sword_hit") && !is_take("sword_hits", "sword_hit") && !is_take("sword_hit_", "sword_hit"));
    }
}
