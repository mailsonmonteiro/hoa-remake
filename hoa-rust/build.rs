//! Puts the sounds into the game when they are there (change 21).
//!
//! The sounds come from bought packs, so they never go in this repo. This
//! looks for a folder of .mp3 files, in this order:
//!   1. $HOA_AUDIO_DIR (set it to "none" for a silent build)
//!   2. hoa-audio/ beside hoa-rust/
//!   3. /mnt/project-files/hoa-audio
//! With no folder the game builds as usual and stays silent. File names are
//! listed in src/audio.rs.

use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-env-changed=HOA_AUDIO_DIR");
    println!("cargo:rerun-if-changed=build.rs");
    let places: Vec<PathBuf> = match env::var("HOA_AUDIO_DIR") {
        Ok(d) => vec![d.into()],
        Err(_) => vec![
            PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("../hoa-audio"),
            "/mnt/project-files/hoa-audio".into(),
        ],
    };
    let mut files: Vec<(String, PathBuf)> = Vec::new();
    for dir in places {
        // Also when it's missing, so the sounds come in once it appears.
        println!("cargo:rerun-if-changed={}", dir.display());
        let Ok(list) = fs::read_dir(&dir) else { continue };
        for path in list.flatten().map(|e| e.path()) {
            if path.extension().is_some_and(|x| x == "mp3") {
                println!("cargo:rerun-if-changed={}", path.display());
                let name = path.file_stem().unwrap().to_string_lossy().into_owned();
                files.push((name, fs::canonicalize(&path).unwrap()));
            }
        }
        if !files.is_empty() {
            break;
        }
    }
    files.sort();
    let mut out = String::from("pub static FILES: &[(&str, &[u8])] = &[\n");
    for (name, path) in &files {
        out += &format!("    ({name:?}, include_bytes!({:?})),\n", path.display().to_string());
    }
    out += "];\n";
    fs::write(PathBuf::from(env::var("OUT_DIR").unwrap()).join("sounds.rs"), out).unwrap();
    if files.is_empty() {
        println!("cargo:warning=no sounds found, this build is silent (see build.rs)");
    }
}
