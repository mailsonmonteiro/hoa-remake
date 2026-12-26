//! The stages' land (REMAKE CHANGE 24): the map files in assets/stages, read
//! and checked as assets/stages/FORMAT.md says, and which of them a run uses.

use crate::data::EnemyKind;
use crate::json::{self, Json};
use crate::map::*;
use crate::data::boss_of;
use crate::prop_art;
use crate::rng::Rng;
use macroquad::prelude::{Rect, Vec2, vec2};
use std::sync::OnceLock;

/// The look of the land, and the boss it leads to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Theme {
    Slime,
    Skull,
    Beholder,
}

impl Theme {
    pub const ALL: [Theme; 3] = [Theme::Slime, Theme::Skull, Theme::Beholder];

    fn from_name(s: &str) -> Option<Theme> {
        match s {
            "slime" => Some(Theme::Slime),
            "skull" => Some(Theme::Skull),
            "beholder" => Some(Theme::Beholder),
            _ => None,
        }
    }

    /// The land of a stage: that of the next boss you meet.
    pub fn of_stage(stage: usize) -> Theme {
        match (stage..9).find_map(boss_of) {
            Some(EnemyKind::SlimeKing) => Theme::Slime,
            Some(EnemyKind::SkullLord) => Theme::Skull,
            _ => Theme::Beholder,
        }
    }
}

#[derive(Clone, Debug)]
pub struct PropSpot {
    /// Row of prop_art::PROP_ART.
    pub art: usize,
    pub foot: Vec2,
    pub flip: bool,
    pub scale: f32,
}

#[derive(Clone, Debug)]
pub struct StageMap {
    pub id: String,
    pub name: String,
    pub theme: Theme,
    /// Drawn with the painted Fase 1 picture instead of its terrain letters.
    pub painted: bool,
    /// The Summoner starts on the first.
    pub wells: [Vec2; 3],
    pub spawns: Vec<Vec2>,
    /// One terrain letter per cell, row by row.
    pub terrain: Vec<u8>,
    /// Everything that can't be walked or built on. Liquids and rock come as
    /// `River`, woods and props as `Prop`.
    pub obstacles: Vec<Obstacle>,
    pub props: Vec<PropSpot>,
}

const LETTERS: &[u8] = b"gdpfbwoc";
pub const MIN_SPAWNS: usize = 3;
pub const MAX_SPAWNS: usize = 6;
const MIN_WELL_GAP: f32 = 80.0;
/// Free cells needed around the Summoner, inside an ellipse this wide.
const ROOM_CELLS: usize = 60;
const ROOM_RADIUS: f32 = 130.0;

impl StageMap {
    pub fn letter(&self, cx: i32, cy: i32) -> u8 {
        let cx = cx.clamp(0, GW as i32 - 1);
        let cy = cy.clamp(0, GH as i32 - 1);
        self.terrain[Grid::idx(cx, cy)]
    }

    pub fn grid(&self) -> Grid {
        Grid::new(&self.obstacles)
    }

    /// Reads a stage file. The error says what to fix, in plain words.
    pub fn parse(text: &str) -> Result<StageMap, String> {
        let j = json::parse(text)?;
        let word = |k: &str| j.get(k).and_then(Json::str).ok_or(format!("The stage has no \"{k}\""));
        let points = |k: &str| -> Result<Vec<Vec2>, String> {
            j.get(k)
                .and_then(Json::arr)
                .and_then(|v| v.iter().map(|p| p.nums::<2>().map(|[x, y]| vec2(x, y))).collect())
                .ok_or(format!("\"{k}\" must be a list of [x, y]"))
        };
        if j.get("format").and_then(Json::num) != Some(1.0) {
            return Err("\"format\" must be 1".into());
        }
        let theme = Theme::from_name(word("theme")?).ok_or("\"theme\" must be slime, skull or beholder")?;
        let wells: [Vec2; 3] = points("wells")?.try_into().map_err(|_| "A stage needs exactly 3 wells")?;
        let spawns = points("spawns")?;

        let rows = j.get("terrain").and_then(Json::arr).ok_or("The stage has no \"terrain\"")?;
        let mut terrain = Vec::with_capacity(GW * GH);
        for (y, r) in rows.iter().enumerate() {
            let r = r.str().unwrap_or("").as_bytes();
            if r.len() != GW || r.iter().any(|c| !LETTERS.contains(c)) {
                return Err(format!("Terrain row {} must be {GW} of the letters {}", y + 1, String::from_utf8_lossy(LETTERS)));
            }
            terrain.extend_from_slice(r);
        }
        if rows.len() != GH {
            return Err(format!("\"terrain\" must have {GH} rows, not {}", rows.len()));
        }

        let cells = |x: i32, y: i32, w: i32, h: i32| Rect::new(x as f32 * CELL, y as f32 * CELL, w as f32 * CELL, h as f32 * CELL);
        let mut obstacles = Vec::new();
        for cy in 0..GH {
            // Runs of blocked letters, so there are fewer rectangles to test.
            let mut cx = 0;
            while cx < GW {
                let from = cx;
                while cx < GW && matches!(terrain[cy * GW + cx], b'w' | b'o' | b'c') {
                    cx += 1;
                }
                if cx > from {
                    let rect = cells(from as i32, cy as i32, (cx - from) as i32, 1);
                    obstacles.push(Obstacle { kind: ObstacleKind::River, rect });
                }
                cx += 1;
            }
        }
        for b in j.get("blocked").and_then(Json::arr).unwrap_or(&[]) {
            let [x, y, w, h] = b.nums::<4>().ok_or("\"blocked\" must be a list of [column, row, width, height]")?;
            obstacles.push(Obstacle { kind: ObstacleKind::Prop, rect: cells(x as i32, y as i32, w as i32, h as i32) });
        }
        let mut props = Vec::new();
        for p in j.get("props").and_then(Json::arr).unwrap_or(&[]) {
            let num = |k: &str| p.get(k).and_then(Json::num);
            let (Some(kind), Some(x), Some(y)) = (p.get("kind").and_then(Json::str), num("x"), num("y")) else {
                return Err("Every prop needs a kind, x and y".into());
            };
            let Some(art) = prop_art::PROP_ART.iter().position(|d| d.name == kind) else { continue };
            let is = |k: &str| p.get(k).map(Json::is_true).unwrap_or(false);
            let [w, h] = prop_art::PROP_ART[art].cells;
            if is("blocks") && w > 0 {
                let (w, h) = (w as i32, h as i32);
                let cx = (x / CELL - w as f32 / 2.0).round() as i32;
                let cy = ((y - 1.0) / CELL).floor() as i32;
                obstacles.push(Obstacle { kind: ObstacleKind::Prop, rect: cells(cx, cy + 1 - h, w, h) });
            }
            props.push(PropSpot { art, foot: vec2(x, y), flip: is("flip"), scale: num("scale").unwrap_or(1.0).clamp(0.3, 3.0) });
        }
        props.sort_by(|a, b| a.foot.y.total_cmp(&b.foot.y));

        let map = StageMap {
            id: word("id")?.to_string(),
            name: word("name")?.chars().take(24).collect(),
            theme,
            painted: j.get("ground").and_then(Json::str) == Some("fase1"),
            wells,
            spawns,
            terrain,
            obstacles,
            props,
        };
        map.check()?;
        Ok(map)
    }

    /// The checks of FORMAT.md, in its order.
    fn check(&self) -> Result<(), String> {
        if !(MIN_SPAWNS..=MAX_SPAWNS).contains(&self.spawns.len()) {
            return Err(format!("A stage needs {MIN_SPAWNS} to {MAX_SPAWNS} entrances, not {}", self.spawns.len()));
        }
        for (i, w) in self.wells.iter().enumerate() {
            if !(30.0..=770.0).contains(&w.x) || !(30.0..=495.0).contains(&w.y) {
                return Err(format!("Well {} is too close to the edge", i + 1));
            }
        }
        for (i, p) in self.spawns.iter().enumerate() {
            if !(0.0..800.0).contains(&p.x) || !(0.0..532.0).contains(&p.y) {
                return Err(format!("Entrance {} is off the field", i + 1));
            }
        }
        let grid = self.grid();
        let free = |p: Vec2| !grid.blocked_at(p);
        if let Some(i) = self.wells.iter().position(|w| !free(*w)) {
            return Err(format!("Well {} stands on a blocked spot", i + 1));
        }
        if let Some(i) = self.spawns.iter().position(|p| !free(*p)) {
            return Err(format!("Entrance {} stands on a blocked spot", i + 1));
        }
        for (i, w) in self.wells.iter().enumerate() {
            let field = grid.flow_field(*w);
            for (k, p) in self.spawns.iter().enumerate() {
                let (cx, cy) = Grid::cell_of(*p);
                if field[Grid::idx(cx, cy)] == INF {
                    return Err(format!("There is no way from entrance {} to well {}", k + 1, i + 1));
                }
            }
            if self.wells[i + 1..].iter().any(|o| o.distance(*w) < MIN_WELL_GAP) {
                return Err(format!("Well {} is too close to another well", i + 1));
            }
        }
        let room = self.room();
        if room < ROOM_CELLS {
            return Err(format!("Too little room around the Summoner: {room} free cells, {ROOM_CELLS} needed"));
        }
        Ok(())
    }

    /// Free cells around the Summoner.
    pub fn room(&self) -> usize {
        let grid = self.grid();
        (0..GH as i32)
            .flat_map(|cy| (0..GW as i32).map(move |cx| (cx, cy)))
            .filter(|&(cx, cy)| {
                let c = Grid::center(cx, cy);
                !grid.is_blocked(cx, cy) && c.y < FIELD_H && in_range(self.wells[0], c, ROOM_RADIUS)
            })
            .count()
    }
}

macro_rules! stage_files {
    ($($id:literal),* $(,)?) => {
        /// The stage files built into the game (a test checks that none in the
        /// folder is left out).
        const FILES: &[(&str, &str)] = &[$(($id, include_str!(concat!("../assets/stages/", $id, ".json")))),*];
    };
}

stage_files![
    "meadow_ford",
    "orchard_roads",
    "lake_meadow",
    "slime_delta",
    "sinking_bog",
    "graveyard_gate",
    "old_bridge",
    "crypt_rows",
    "tar_fields",
    "bone_cross",
    "crystal_canyon",
    "void_isles",
    "the_spiral",
    "twin_rivers",
    "the_gaze",
];

/// Every stage built into the game. The original map comes first.
pub fn all() -> &'static [StageMap] {
    static ALL: OnceLock<Vec<StageMap>> = OnceLock::new();
    ALL.get_or_init(|| {
        FILES
            .iter()
            .filter_map(|(id, text)| match StageMap::parse(text) {
                Ok(m) => Some(m),
                Err(e) => {
                    eprintln!("Stage {id}: {e}");
                    None
                }
            })
            .collect()
    })
}

/// The original map (Fase 1).
pub fn first() -> &'static StageMap {
    &all()[0]
}

/// The land of each stage of a run: for each boss, stages picked at random
/// from that boss's own, none twice.
pub fn pick_for_run(seed: u64, stages: usize) -> Vec<&'static StageMap> {
    let mut rng = Rng::new(seed ^ 0x57A6E);
    let mut bags = Theme::ALL.map(|t| all().iter().filter(|m| m.theme == t).collect::<Vec<_>>());
    bags.iter_mut().for_each(|b| rng.shuffle(b));
    (0..stages)
        .map(|s| {
            let bag = &mut bags[Theme::of_stage(s) as usize];
            bag.pop().unwrap_or(first())
        })
        .collect()
}
