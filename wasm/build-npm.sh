#!/usr/bin/env bash
# Builds the wasm file and puts it, with the licence files, in wasm/js, ready for npm pack.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked --release --target wasm32-unknown-unknown -p ricemath-rounding-wasm
cp target/wasm32-unknown-unknown/release/ricemath_rounding_wasm.wasm wasm/js/ricemath_rounding.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
