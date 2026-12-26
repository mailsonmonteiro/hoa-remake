# Stage builder

A page for drawing stages with the mouse. It reads and writes the game's own
stage files (`assets/stages/FORMAT.md`), paints the ground with the game's own
code, and plays a stage in the built game.

- `index.html`, `style.css`, `app.js`: the page and its tools.
- `rules.js`: grid, blocked cells, routes, checks, reading and writing files.
- `draw.js`, `ground.js`, `ground-worker.js`, `painter.js`: the map on screen.
- `painter/`: `src/ground.rs` built as a small wasm file for the page.
- `store.js`: saved stages and the open one.

Build it into a folder, from the top of the repo:

```sh
(cd hoa-rust/tools/stage-builder/painter && RUSTFLAGS="-C target-feature=+simd128" cargo build --release --target wasm32-unknown-unknown)
hoa-rust/build-web.sh
python3 -I hoa-rust/tools/stage-builder/build.py OUT \
  --painter hoa-rust/tools/stage-builder/painter/target/wasm32-unknown-unknown/release/hoa_painter.wasm \
  --game hoa-rust/web
```

Serve `OUT` with any web server. Build again after new props, stages or a
change to how the ground is painted.

Test: `node hoa-rust/tools/stage-builder/test.mjs <hoa_painter.wasm>`. It
checks every stage file and makes sure the builder and the game agree on 600
spoiled stages.

A finished stage goes into the game as `assets/stages/<id>.json`, with its id
added to `stage_files!` in `src/stages.rs`.
