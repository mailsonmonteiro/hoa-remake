//! Written by tools/import_props.py. Do not edit by hand.
//!
//! The pictures that can stand on a stage's map (assets/stages/kinds.json is
//! the same list for the stage builder).

#[allow(dead_code)]
pub struct PropArtDef {
    /// File stem, e.g. "tree_round_1": the "kind" of a stage file.
    pub name: &'static str,
    pub png: &'static [u8],
    /// The point where the prop touches the ground, in PNG pixels.
    pub foot: [f32; 2],
    /// Height drawn on the map, in game pixels (800 x 640 field).
    pub draw_height: f32,
    /// Top of the chimney in PNG pixels, for the cabin's smoke.
    pub chimney: Option<[f32; 2]>,
    /// Width and height in cells of what it blocks, when it blocks.
    pub cells: [u8; 2],
}

#[rustfmt::skip]
pub static PROP_ART: &[PropArtDef] = &[
    PropArtDef { name: "apple_tree_1", png: include_bytes!("../assets/props/apple_tree_1.png"), foot: [52.2, 113.0], draw_height: 58.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "apple_tree_2", png: include_bytes!("../assets/props/apple_tree_2.png"), foot: [49.9, 114.0], draw_height: 58.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "bare_tree_1", png: include_bytes!("../assets/props/bare_tree_1.png"), foot: [45.1, 116.0], draw_height: 58.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "bare_tree_2", png: include_bytes!("../assets/props/bare_tree_2.png"), foot: [40.8, 108.0], draw_height: 54.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "bones", png: include_bytes!("../assets/props/bones.png"), foot: [21.8, 23.0], draw_height: 12.0, chimney: None, cells: [0, 0] },
    PropArtDef { name: "boulder_1", png: include_bytes!("../assets/props/boulder_1.png"), foot: [35.8, 54.0], draw_height: 24.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "boulder_large", png: include_bytes!("../assets/props/boulder_large.png"), foot: [36.1, 54.0], draw_height: 30.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "boulder_mossy", png: include_bytes!("../assets/props/boulder_mossy.png"), foot: [42.2, 54.0], draw_height: 26.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "bush", png: include_bytes!("../assets/props/bush.png"), foot: [21.6, 34.0], draw_height: 16.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "bush_berry", png: include_bytes!("../assets/props/bush_berry.png"), foot: [25.3, 34.0], draw_height: 16.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "bush_wide", png: include_bytes!("../assets/props/bush_wide.png"), foot: [29.6, 34.0], draw_height: 17.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "cabin", png: include_bytes!("../assets/props/cabin.png"), foot: [68.3, 134.0], draw_height: 66.0, chimney: Some([95.5, 4.0]), cells: [5, 2] },
    PropArtDef { name: "crystal_blue", png: include_bytes!("../assets/props/crystal_blue.png"), foot: [39.5, 85.0], draw_height: 44.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "crystal_pink", png: include_bytes!("../assets/props/crystal_pink.png"), foot: [37.5, 81.0], draw_height: 42.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "crystal_small", png: include_bytes!("../assets/props/crystal_small.png"), foot: [21.4, 36.0], draw_height: 18.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "eye_plant_1", png: include_bytes!("../assets/props/eye_plant_1.png"), foot: [31.4, 76.0], draw_height: 38.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "eye_plant_2", png: include_bytes!("../assets/props/eye_plant_2.png"), foot: [34.3, 64.0], draw_height: 32.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "floating_rock", png: include_bytes!("../assets/props/floating_rock.png"), foot: [35.9, 62.0], draw_height: 40.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "flower_patch", png: include_bytes!("../assets/props/flower_patch.png"), foot: [10.9, 20.0], draw_height: 11.0, chimney: None, cells: [0, 0] },
    PropArtDef { name: "grass_tuft", png: include_bytes!("../assets/props/grass_tuft.png"), foot: [9.9, 17.0], draw_height: 10.0, chimney: None, cells: [0, 0] },
    PropArtDef { name: "grave_broken", png: include_bytes!("../assets/props/grave_broken.png"), foot: [20.3, 45.0], draw_height: 23.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "grave_cross", png: include_bytes!("../assets/props/grave_cross.png"), foot: [22.2, 53.0], draw_height: 27.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "grave_stone", png: include_bytes!("../assets/props/grave_stone.png"), foot: [20.5, 49.0], draw_height: 25.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "lamp", png: include_bytes!("../assets/props/lamp.png"), foot: [21.0, 98.0], draw_height: 50.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "log", png: include_bytes!("../assets/props/log.png"), foot: [11.4, 34.0], draw_height: 14.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "mushroom_red", png: include_bytes!("../assets/props/mushroom_red.png"), foot: [29.8, 50.0], draw_height: 26.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "mushroom_slime", png: include_bytes!("../assets/props/mushroom_slime.png"), foot: [25.4, 42.0], draw_height: 22.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "obelisk", png: include_bytes!("../assets/props/obelisk.png"), foot: [31.5, 118.0], draw_height: 62.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "reeds", png: include_bytes!("../assets/props/reeds.png"), foot: [22.0, 55.0], draw_height: 28.0, chimney: None, cells: [0, 0] },
    PropArtDef { name: "rock", png: include_bytes!("../assets/props/rock.png"), foot: [23.8, 38.0], draw_height: 16.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "rock_flat", png: include_bytes!("../assets/props/rock_flat.png"), foot: [36.2, 37.0], draw_height: 12.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "rock_small", png: include_bytes!("../assets/props/rock_small.png"), foot: [25.2, 38.0], draw_height: 10.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "rune_stone", png: include_bytes!("../assets/props/rune_stone.png"), foot: [26.6, 87.0], draw_height: 44.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "sign", png: include_bytes!("../assets/props/sign.png"), foot: [28.8, 62.0], draw_height: 30.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "skull_pile", png: include_bytes!("../assets/props/skull_pile.png"), foot: [28.5, 42.0], draw_height: 22.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "slime_mound", png: include_bytes!("../assets/props/slime_mound.png"), foot: [29.0, 35.0], draw_height: 18.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "stump", png: include_bytes!("../assets/props/stump.png"), foot: [24.3, 34.0], draw_height: 16.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "tomb", png: include_bytes!("../assets/props/tomb.png"), foot: [56.0, 74.0], draw_height: 40.0, chimney: None, cells: [3, 2] },
    PropArtDef { name: "tree_arcane_1", png: include_bytes!("../assets/props/tree_arcane_1.png"), foot: [51.5, 113.0], draw_height: 58.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "tree_arcane_2", png: include_bytes!("../assets/props/tree_arcane_2.png"), foot: [51.8, 114.0], draw_height: 58.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "tree_arcane_3", png: include_bytes!("../assets/props/tree_arcane_3.png"), foot: [51.8, 113.0], draw_height: 56.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "tree_round_1", png: include_bytes!("../assets/props/tree_round_1.png"), foot: [51.5, 113.0], draw_height: 58.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "tree_round_2", png: include_bytes!("../assets/props/tree_round_2.png"), foot: [51.8, 114.0], draw_height: 58.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "tree_round_3", png: include_bytes!("../assets/props/tree_round_3.png"), foot: [51.8, 113.0], draw_height: 58.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "tree_slime", png: include_bytes!("../assets/props/tree_slime.png"), foot: [51.5, 113.0], draw_height: 58.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "tree_young", png: include_bytes!("../assets/props/tree_young.png"), foot: [47.2, 113.0], draw_height: 46.0, chimney: None, cells: [2, 1] },
];
