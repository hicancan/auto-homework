#!/usr/bin/env bash
# Linux reference build. Requires Rust (wasm32-unknown-unknown), matching
# wasm-bindgen CLI, Node, Python 3. Add --browser for Playwright + Chromium.
set -euo pipefail
cd "$(dirname "$0")/../.."
out=target/interop
cases=tests/interop/lifecycle.json
mkdir -p "$out/ffi"
cargo test --locked -p colligo-framework
cargo run --locked -q -p colligo-framework --example replay < "$cases" > "$out/native.json"
cargo build --locked -p colligo-bindings --release --target wasm32-unknown-unknown
for t in nodejs web; do
 wasm-bindgen --target "$t" --out-dir "$out/$t" target/wasm32-unknown-unknown/release/colligo_bindings.wasm
done
node tests/interop/replay-wasm.mjs "$out/nodejs/colligo_bindings.js" "$cases" > "$out/wasm.json"
cargo build --locked --release -p colligo-bindings --features binding-generator
target/release/colligo-bindgen generate --library target/release/libcolligo_bindings.so --language kotlin --language python --out-dir "$out/ffi"
cp target/release/libcolligo_bindings.so "$out/ffi/"
PYTHONPATH="$out/ffi" python3 tests/interop/replay-ffi.py "$cases" > "$out/ffi.json"
python3 tests/interop/verify.py "$cases" "$out"/{native,wasm,ffi}.json
if [[ "${1:-}" == "--browser" ]]; then
  python3 tests/interop/browser.py
  python3 tests/interop/verify.py "$cases" "$out"/{native,wasm,ffi,page,worker}.json
fi
