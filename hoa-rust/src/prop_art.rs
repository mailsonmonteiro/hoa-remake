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
    PropArtDef { name: "arch_broken", png: include_bytes!("../assets/props/arch_broken.png"), foot: [33.9, 120.0], draw_height: 60.0, chimney: None, cells: [3, 1] },
    PropArtDef { name: "arch_pillar", png: include_bytes!("../assets/props/arch_pillar.png"), foot: [24.3, 92.0], draw_height: 46.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "bone_pile", png: include_bytes!("../assets/props/bone_pile.png"), foot: [23.5, 34.0], draw_height: 17.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "boulder_1", png: include_bytes!("../assets/props/boulder_1.png"), foot: [35.8, 54.0], draw_height: 24.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "boulder_large", png: include_bytes!("../assets/props/boulder_large.png"), foot: [36.1, 54.0], draw_height: 30.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "boulder_mossy", png: include_bytes!("../assets/props/boulder_mossy.png"), foot: [42.2, 54.0], draw_height: 26.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "boulder_skull", png: include_bytes!("../assets/props/boulder_skull.png"), foot: [38.0, 64.0], draw_height: 32.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "boulder_slime", png: include_bytes!("../assets/props/boulder_slime.png"), foot: [28.9, 56.0], draw_height: 28.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "boulder_veined", png: include_bytes!("../assets/props/boulder_veined.png"), foot: [41.1, 54.0], draw_height: 27.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "bush", png: include_bytes!("../assets/props/bush.png"), foot: [21.6, 34.0], draw_height: 16.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "bush_berries", png: include_bytes!("../assets/props/bush_berries.png"), foot: [20.7, 34.0], draw_height: 17.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "bush_berry", png: include_bytes!("../assets/props/bush_berry.png"), foot: [25.3, 34.0], draw_height: 16.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "bush_lily_leaves", png: include_bytes!("../assets/props/bush_lily_leaves.png"), foot: [19.9, 34.0], draw_height: 17.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "bush_thorn", png: include_bytes!("../assets/props/bush_thorn.png"), foot: [26.2, 35.0], draw_height: 18.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "bush_wide", png: include_bytes!("../assets/props/bush_wide.png"), foot: [29.6, 34.0], draw_height: 17.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "cabin", png: include_bytes!("../assets/props/cabin.png"), foot: [68.3, 134.0], draw_height: 66.0, chimney: Some([95.5, 4.0]), cells: [5, 2] },
    PropArtDef { name: "coffin_stone", png: include_bytes!("../assets/props/coffin_stone.png"), foot: [19.1, 48.0], draw_height: 24.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "crystals_cyan", png: include_bytes!("../assets/props/crystals_cyan.png"), foot: [27.5, 72.0], draw_height: 36.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "crystals_cyan_small", png: include_bytes!("../assets/props/crystals_cyan_small.png"), foot: [13.4, 34.0], draw_height: 17.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "crystals_violet", png: include_bytes!("../assets/props/crystals_violet.png"), foot: [29.6, 84.0], draw_height: 42.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "fence_iron_broken", png: include_bytes!("../assets/props/fence_iron_broken.png"), foot: [45.8, 54.0], draw_height: 27.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "flower_patch", png: include_bytes!("../assets/props/flower_patch.png"), foot: [10.9, 20.0], draw_height: 11.0, chimney: None, cells: [0, 0] },
    PropArtDef { name: "grass_tuft", png: include_bytes!("../assets/props/grass_tuft.png"), foot: [9.9, 17.0], draw_height: 10.0, chimney: None, cells: [0, 0] },
    PropArtDef { name: "gravestone_cross", png: include_bytes!("../assets/props/gravestone_cross.png"), foot: [19.5, 60.0], draw_height: 30.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "gravestone_round", png: include_bytes!("../assets/props/gravestone_round.png"), foot: [25.8, 48.0], draw_height: 24.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "lamp_green_flame", png: include_bytes!("../assets/props/lamp_green_flame.png"), foot: [10.8, 100.0], draw_height: 50.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "landmark_crypt", png: include_bytes!("../assets/props/landmark_crypt.png"), foot: [51.9, 120.0], draw_height: 60.0, chimney: None, cells: [3, 2] },
    PropArtDef { name: "landmark_eye_orb", png: include_bytes!("../assets/props/landmark_eye_orb.png"), foot: [35.3, 108.0], draw_height: 54.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "landmark_slime_well", png: include_bytes!("../assets/props/landmark_slime_well.png"), foot: [33.5, 88.0], draw_height: 44.0, chimney: None, cells: [2, 2] },
    PropArtDef { name: "log", png: include_bytes!("../assets/props/log.png"), foot: [11.4, 34.0], draw_height: 14.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "log_mossy", png: include_bytes!("../assets/props/log_mossy.png"), foot: [10.6, 36.0], draw_height: 18.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "mushroom_giant", png: include_bytes!("../assets/props/mushroom_giant.png"), foot: [34.2, 72.0], draw_height: 36.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "mushrooms_spotted", png: include_bytes!("../assets/props/mushrooms_spotted.png"), foot: [24.7, 42.0], draw_height: 21.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "obelisk_rune", png: include_bytes!("../assets/props/obelisk_rune.png"), foot: [31.6, 88.0], draw_height: 44.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "plant_eye_buds", png: include_bytes!("../assets/props/plant_eye_buds.png"), foot: [22.2, 52.0], draw_height: 26.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "plant_eye_flower", png: include_bytes!("../assets/props/plant_eye_flower.png"), foot: [27.7, 76.0], draw_height: 38.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "reeds_cattail", png: include_bytes!("../assets/props/reeds_cattail.png"), foot: [20.1, 56.0], draw_height: 28.0, chimney: None, cells: [0, 0] },
    PropArtDef { name: "ribcage", png: include_bytes!("../assets/props/ribcage.png"), foot: [29.4, 43.0], draw_height: 22.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "rock", png: include_bytes!("../assets/props/rock.png"), foot: [23.8, 38.0], draw_height: 16.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "rock_flat", png: include_bytes!("../assets/props/rock_flat.png"), foot: [36.2, 37.0], draw_height: 12.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "rock_floating", png: include_bytes!("../assets/props/rock_floating.png"), foot: [34.4, 67.0], draw_height: 34.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "rock_small", png: include_bytes!("../assets/props/rock_small.png"), foot: [25.2, 38.0], draw_height: 10.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "rubble_heap", png: include_bytes!("../assets/props/rubble_heap.png"), foot: [30.1, 34.0], draw_height: 17.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "rubble_small", png: include_bytes!("../assets/props/rubble_small.png"), foot: [15.2, 18.0], draw_height: 9.0, chimney: None, cells: [0, 0] },
    PropArtDef { name: "sign", png: include_bytes!("../assets/props/sign.png"), foot: [28.8, 62.0], draw_height: 30.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "sign_slime", png: include_bytes!("../assets/props/sign_slime.png"), foot: [28.2, 56.0], draw_height: 28.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "slime_puddle", png: include_bytes!("../assets/props/slime_puddle.png"), foot: [30.8, 24.0], draw_height: 12.0, chimney: None, cells: [0, 0] },
    PropArtDef { name: "stump", png: include_bytes!("../assets/props/stump.png"), foot: [24.3, 34.0], draw_height: 16.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "stump_slime", png: include_bytes!("../assets/props/stump_slime.png"), foot: [24.6, 48.0], draw_height: 24.0, chimney: None, cells: [1, 1] },
    PropArtDef { name: "tree_dead_hollow", png: include_bytes!("../assets/props/tree_dead_hollow.png"), foot: [34.8, 104.0], draw_height: 52.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "tree_dead_moss", png: include_bytes!("../assets/props/tree_dead_moss.png"), foot: [50.4, 112.0], draw_height: 56.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "tree_dead_tall", png: include_bytes!("../assets/props/tree_dead_tall.png"), foot: [52.0, 120.0], draw_height: 60.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "tree_mangrove", png: include_bytes!("../assets/props/tree_mangrove.png"), foot: [47.2, 112.0], draw_height: 56.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "tree_orbs", png: include_bytes!("../assets/props/tree_orbs.png"), foot: [37.7, 116.0], draw_height: 58.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "tree_pink_spiral", png: include_bytes!("../assets/props/tree_pink_spiral.png"), foot: [48.2, 116.0], draw_height: 58.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "tree_round_1", png: include_bytes!("../assets/props/tree_round_1.png"), foot: [51.5, 113.0], draw_height: 58.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "tree_round_2", png: include_bytes!("../assets/props/tree_round_2.png"), foot: [51.8, 114.0], draw_height: 58.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "tree_round_3", png: include_bytes!("../assets/props/tree_round_3.png"), foot: [51.8, 113.0], draw_height: 58.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "tree_slime_drip", png: include_bytes!("../assets/props/tree_slime_drip.png"), foot: [49.2, 116.0], draw_height: 58.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "tree_violet", png: include_bytes!("../assets/props/tree_violet.png"), foot: [49.9, 116.0], draw_height: 58.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "tree_willow", png: include_bytes!("../assets/props/tree_willow.png"), foot: [52.6, 116.0], draw_height: 58.0, chimney: None, cells: [2, 1] },
    PropArtDef { name: "tree_young", png: include_bytes!("../assets/props/tree_young.png"), foot: [47.2, 113.0], draw_height: 46.0, chimney: None, cells: [2, 1] },
];
