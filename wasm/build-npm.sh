#!/usr/bin/env bash
# Builds the WebAssembly module and puts it, with the licence files, into wasm/js/ for `npm pack`.
# The copied files are git-ignored; a built .wasm file is never committed.
set -euo pipefail
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$root"
cargo build --locked --release --target wasm32-unknown-unknown --manifest-path wasm/Cargo.toml
target_dir=${CARGO_TARGET_DIR:-target}
cp "$target_dir/wasm32-unknown-unknown/release/ricemath_cgt_wasm.wasm" wasm/js/cgt.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
echo "build-npm: wasm/js/cgt.wasm $(wc -c < wasm/js/cgt.wasm) bytes"
