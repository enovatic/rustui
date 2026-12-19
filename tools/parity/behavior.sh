#!/usr/bin/env bash
# Compile les exemples React et Leptos pour le navigateur, puis compare leur comportement.
set -euo pipefail
cd "$(dirname "$0")/../.."
node=.tools/node/node.exe
(cd tools/parity && ../../$node oracle.mjs --browser)
RUSTFLAGS="--cfg erase_components" cargo build -q -p rustui-examples --bin bench --features csr --target wasm32-unknown-unknown
.tools/cargo/bin/wasm-bindgen.exe --target web --no-typescript --out-dir target/parity/wasm target/wasm32-unknown-unknown/debug/bench.wasm
(cd tools/parity && ../../$node behavior.mjs "$@")
