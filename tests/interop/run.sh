#!/usr/bin/env bash
# Linux reference build. Requires Rust (wasm32-unknown-unknown), matching
# wasm-bindgen CLI, Node, Python 3. Add --browser for Playwright + Chromium.
set -euo pipefail
cd "$(dirname "$0")/../.."
out=target/interop
cases=tests/interop/lifecycle.json
mkdir -p "$out/ffi"
cargo test --locked -p collect-kit-framework
cargo run --locked -q -p collect-kit-framework --example replay < "$cases" > "$out/native.json"
cargo build --locked -p collect-kit-bindings --release --target wasm32-unknown-unknown
for t in nodejs web; do
 wasm-bindgen --target "$t" --out-dir "$out/$t" target/wasm32-unknown-unknown/release/collect_kit_bindings.wasm
done
node tests/interop/replay-wasm.mjs "$out/nodejs/collect_kit_bindings.js" "$cases" > "$out/wasm.json"
cargo build --locked --release -p collect-kit-bindings --features binding-generator
target/release/collect-kit-bindgen generate --library target/release/libcollect_kit_bindings.so --language kotlin --language python --out-dir "$out/ffi"
cp target/release/libcollect_kit_bindings.so "$out/ffi/"
PYTHONPATH="$out/ffi" python3 tests/interop/replay-ffi.py "$cases" > "$out/ffi.json"
python3 tests/interop/verify.py "$cases" "$out"/{native,wasm,ffi}.json
if [[ "${1:-}" == "--browser" ]]; then
  python3 tests/interop/browser.py
  python3 tests/interop/verify.py "$cases" "$out"/{native,wasm,ffi,page,worker}.json
fi
