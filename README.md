# Heroes of Arcana remake

- `hoa-rust/`: the game in Rust (macroquad), built for the browser with `build-web.sh` into `web/`. Changes from the original game are listed in `CHANGES_FROM_ORIGINAL.md`.
- `hoa-art/`: hero art prompts and the one-image-at-a-time generation script. Put your own key in `hoa-art/.env` (never committed).
- `hoa-source/hoa_balance.yaml`: balancing source of truth (remake changes marked `# REMAKE`). `hoa_original_taxonomy.yaml` is the original game's record and stays unchanged.

Balance check: `cd hoa-rust && python3 -I tools/check_balance.py ../hoa-source/hoa_balance.yaml src/data.rs`

Stages: one file each in `hoa-rust/assets/stages/` (see `FORMAT.md` there). `hoa-rust/tools/stage-builder/` is the page for drawing them.
