#!/usr/bin/env bash
set -euo pipefail

cd -- "$(dirname -- "$0")/.."
cargo build --locked --release --target wasm32-unknown-unknown
target_dir=$(cargo metadata --no-deps --format-version 1 | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')
mkdir -p dist/web
wasm-bindgen --target web --no-typescript --remove-name-section --out-name garden --out-dir dist/web \
    "$target_dir/wasm32-unknown-unknown/release/bleat-and-tidy.wasm"
cp web/index.html dist/web/index.html
cp -R assets/. dist/web/assets/
