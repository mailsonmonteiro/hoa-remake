//! Written by tools/import_npcs.py. Do not edit by hand.
//!
//! While this table is empty the characters are drawn from shapes
//! (src/npc_art.rs).

use crate::npc_pics::NpcPic;
use crate::progression::Npc;

#[rustfmt::skip]
pub static NPC_PICS: &[NpcPic] = &[
    NpcPic { npc: Npc::Centaur, large: include_bytes!("../assets/npcs/chiron.png"), small: include_bytes!("../assets/npcs/chiron_small.png"), width: 0.890, foot: [0.475, 0.990], body: 0.405 },
    NpcPic { npc: Npc::Witch, large: include_bytes!("../assets/npcs/witch.png"), small: include_bytes!("../assets/npcs/witch_small.png"), width: 0.941, foot: [0.510, 0.985], body: 0.315 },
    NpcPic { npc: Npc::OldLady, large: include_bytes!("../assets/npcs/old_lady.png"), small: include_bytes!("../assets/npcs/old_lady_small.png"), width: 0.880, foot: [0.438, 0.990], body: 0.410 },
    NpcPic { npc: Npc::Maiden, large: include_bytes!("../assets/npcs/maiden.png"), small: include_bytes!("../assets/npcs/maiden_small.png"), width: 0.966, foot: [0.570, 0.960], body: 0.385 },
];
