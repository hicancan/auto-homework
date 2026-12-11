# Host adapters

**Native CLI:** depend on `colligo-framework`, implement the five methods of
`Ports`, call `dispatch`, and mount `COMMANDS`. An async host uses
`Session::begin/current/resume` and awaits each effect. Command/help discovery:
`contracts/v1/commands.json`. No StuDev code is changed here.

**Browser and edge workers:** install the matching wasm-bindgen CLI version
from the workspace Cargo.lock, then:

```sh
rustup target add wasm32-unknown-unknown
cargo build --locked --release -p colligo-bindings --target wasm32-unknown-unknown
wasm-bindgen --target web --out-dir target/interop/web target/wasm32-unknown-unknown/release/colligo_bindings.wasm
```

```js
import init, * as wasm from "./colligo_bindings.js";
import {dispatch} from "./dispatch.mjs";
await init(); // or supply the host's WebAssembly.Module
const result = await dispatch(wasm, request, {identity, records, objects, clock, mail});
// Each port is async (method, args) => value, or throws {code: ...}.
```

**Android / Windows:** the native `colligo-bindings` cdylib embeds UniFFI
metadata. Use **that same revision's** library to generate language bindings.
Linux reference commands (generator writes files; do not hand-translate rules):

```sh
cargo build --locked --release -p colligo-bindings --features binding-generator
target/release/colligo-bindgen generate --library target/release/libcolligo_bindings.so --language kotlin --out-dir target/interop/android
# External C# generator for the pinned UniFFI 0.31 series:
cargo install --locked --git https://github.com/NordSecurity/uniffi-bindgen-cs --rev 7b1aaae16388a8d1e739114a632f357e1926296e uniffi-bindgen-cs
uniffi-bindgen-cs --library target/release/libcolligo_bindings.so --out-dir target/interop/windows
```

For Android build `colligo-bindings` with the Android NDK for each ABI, package
the shared library with the generated Kotlin and its JNA dependency. For
Windows build the cdylib for the application's architecture, package
`colligo_bindings.dll` with generated C#; enable unsafe interop in the consuming
.NET project. Do **not** ship the Linux library, the build-time bindgen tool or
host credentials. On all hosts use one Operation per request, read current,
perform the requested port effect, resume with its ID, and release the handle
at completion. See `contracts/v1/README.md` for trust/atomicity requirements.
Generated bindings alone are not an on-device or UI acceptance test.
