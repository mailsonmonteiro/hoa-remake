#!/bin/sh
# Builds the browser version into web/. The shared folder can't run build
# scripts, so cargo's target dir lives in /tmp.
set -e
cd "$(dirname "$0")"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-/tmp/hoa-target}"
cargo build --release --target wasm32-unknown-unknown
cp "$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/heroes_of_arcana.wasm" web/
cp "$(ls ~/.cargo/registry/src/*/macroquad-0.4.16/js/mq_js_bundle.js | head -1)" web/
ls -la web/
