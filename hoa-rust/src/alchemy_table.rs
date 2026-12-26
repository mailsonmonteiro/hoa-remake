//! Written by tools/import_alchemy_art.py. Don't edit by hand.

use crate::alchemy_art::Strip;

pub static SPLASH: Strip = Strip {
    png: include_bytes!("../assets/alchemy/splash.png"),
    frames: 13,
    cell: [119.0, 116.0],
    foot: [74.9, 82.3],
};
pub static BRANCHES: Strip = Strip {
    png: include_bytes!("../assets/alchemy/branches.png"),
    frames: 12,
    cell: [148.0, 102.0],
    foot: [76.9, 80.3],
};
pub static GHOSTS: Strip = Strip {
    png: include_bytes!("../assets/alchemy/ghosts.png"),
    frames: 11,
    cell: [116.0, 146.0],
    foot: [58.3, 132.6],
};
pub static FLASK: Strip = Strip {
    png: include_bytes!("../assets/alchemy/flask.png"),
    frames: 1,
    cell: [64.0, 64.0],
    foot: [32.0, 32.0],
};
