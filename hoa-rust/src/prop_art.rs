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
];
