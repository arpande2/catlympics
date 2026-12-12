#!/usr/bin/env sh
# Builds the browser version into ./dist
set -eu
cd "$(dirname "$0")"
cargo build --release --target wasm32-unknown-unknown
rm -rf dist
mkdir dist
cp web/index.html web/gl.js dist/
cp target/wasm32-unknown-unknown/release/catlympics.wasm dist/
echo "Built. Serve it with: python3 -m http.server -d dist 8000"
