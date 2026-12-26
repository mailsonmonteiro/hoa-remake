//! Written by tools/import_props.py. Do not edit by hand.
//!
//! Cut-out prop pictures for the Fase 1 map. While this table is empty the
//! game paints its own trees, rocks and cabin (src/scenery.rs).

#[allow(dead_code)]
pub struct PropArtDef {
    /// File stem, e.g. "tree_round_1". The part before the first "_" picks
    /// the kind (see scenery::kind_from_name).
    pub name: &'static str,
    pub png: &'static [u8],
    /// The point where the prop touches the ground, in PNG pixels.
    pub foot: [f32; 2],
    /// Height drawn on the map, in game pixels (800 x 640 field).
    pub draw_height: f32,
    /// Top of the chimney in PNG pixels, for the cabin's smoke.
    pub chimney: Option<[f32; 2]>,
}

#[rustfmt::skip]
pub static PROP_ART: &[PropArtDef] = &[
    PropArtDef { name: "apple_tree_1", png: include_bytes!("../assets/props/apple_tree_1.png"), foot: [52.2, 113.0], draw_height: 58.0, chimney: None },
    PropArtDef { name: "apple_tree_2", png: include_bytes!("../assets/props/apple_tree_2.png"), foot: [49.9, 114.0], draw_height: 58.0, chimney: None },
    PropArtDef { name: "boulder_1", png: include_bytes!("../assets/props/boulder_1.png"), foot: [35.8, 54.0], draw_height: 24.0, chimney: None },
    PropArtDef { name: "boulder_large", png: include_bytes!("../assets/props/boulder_large.png"), foot: [36.1, 54.0], draw_height: 30.0, chimney: None },
    PropArtDef { name: "boulder_mossy", png: include_bytes!("../assets/props/boulder_mossy.png"), foot: [42.2, 54.0], draw_height: 26.0, chimney: None },
    PropArtDef { name: "bush", png: include_bytes!("../assets/props/bush.png"), foot: [21.6, 34.0], draw_height: 16.0, chimney: None },
    PropArtDef { name: "bush_berry", png: include_bytes!("../assets/props/bush_berry.png"), foot: [25.3, 34.0], draw_height: 16.0, chimney: None },
    PropArtDef { name: "bush_wide", png: include_bytes!("../assets/props/bush_wide.png"), foot: [29.6, 34.0], draw_height: 17.0, chimney: None },
    PropArtDef { name: "cabin", png: include_bytes!("../assets/props/cabin.png"), foot: [68.3, 134.0], draw_height: 66.0, chimney: Some([95.5, 4.0]) },
    PropArtDef { name: "flower_patch", png: include_bytes!("../assets/props/flower_patch.png"), foot: [10.9, 20.0], draw_height: 11.0, chimney: None },
    PropArtDef { name: "grass_tuft", png: include_bytes!("../assets/props/grass_tuft.png"), foot: [9.9, 17.0], draw_height: 10.0, chimney: None },
    PropArtDef { name: "log", png: include_bytes!("../assets/props/log.png"), foot: [11.4, 34.0], draw_height: 14.0, chimney: None },
    PropArtDef { name: "rock", png: include_bytes!("../assets/props/rock.png"), foot: [23.8, 38.0], draw_height: 16.0, chimney: None },
    PropArtDef { name: "rock_flat", png: include_bytes!("../assets/props/rock_flat.png"), foot: [36.2, 37.0], draw_height: 12.0, chimney: None },
    PropArtDef { name: "rock_small", png: include_bytes!("../assets/props/rock_small.png"), foot: [25.2, 38.0], draw_height: 10.0, chimney: None },
    PropArtDef { name: "sign", png: include_bytes!("../assets/props/sign.png"), foot: [28.8, 62.0], draw_height: 30.0, chimney: None },
    PropArtDef { name: "stump", png: include_bytes!("../assets/props/stump.png"), foot: [24.3, 34.0], draw_height: 16.0, chimney: None },
    PropArtDef { name: "tree_round_1", png: include_bytes!("../assets/props/tree_round_1.png"), foot: [51.5, 113.0], draw_height: 58.0, chimney: None },
    PropArtDef { name: "tree_round_2", png: include_bytes!("../assets/props/tree_round_2.png"), foot: [51.8, 114.0], draw_height: 58.0, chimney: None },
    PropArtDef { name: "tree_round_3", png: include_bytes!("../assets/props/tree_round_3.png"), foot: [51.8, 113.0], draw_height: 58.0, chimney: None },
    PropArtDef { name: "tree_young", png: include_bytes!("../assets/props/tree_young.png"), foot: [47.2, 113.0], draw_height: 46.0, chimney: None },
];
