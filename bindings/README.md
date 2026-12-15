# Host adapters

**Native CLI:** depend on `collect-kit-framework`, implement the five methods of
`Ports`, call `dispatch`, and mount `COMMANDS`. An async host uses
`Session::begin/current/resume` and awaits each effect. Command/help discovery:
[contracts/v1/commands.json](../contracts/v1/commands.json).

**ES modules.** Import `participation`, `deadlineReached`, `acceptsSubmissions`
and `validAnswer` from `collect-kit` for a host with its own verified records.
`participation(roster, receipts)` accepts an ordered list of unique opaque
person IDs or null for an open audience. Each committed receipt contains
`{ id, person, receivedAtMs, late }`. It returns counts and ordered indices
of missing participants. Only the caller knows their names.

For the command lifecycle, import `commands` and `dispatch` from
`collect-kit/commands`. Call `await dispatch(request, ports)` with a function
for each port below. WebAssembly is instantiated on first use. The two
entry points are separate, so a rules-only host never loads the command
interpreter.

With the Rust WASM target, wasm-bindgen CLI matching Cargo.lock, Binaryen 129
and Node 24, run `node bindings/package.mjs`, `node --test tests/interop/web.test.mjs`
then `npm pack ./target/package --pack-destination target`.

**Browser and edge workers:** install the matching wasm-bindgen CLI version
from the workspace Cargo.lock, then:

```sh
rustup target add wasm32-unknown-unknown
cargo build --locked --release -p collect-kit-bindings --target wasm32-unknown-unknown
wasm-bindgen --target web --out-dir target/interop/web target/wasm32-unknown-unknown/release/collect_kit_bindings.wasm
```

```js
import init, * as wasm from "./collect_kit_bindings.js";
import {dispatch} from "./dispatch.mjs";
await init(); // or supply the host's WebAssembly.Module
const result = await dispatch(wasm, request, {identity, records, objects, clock, mail});
// Each port is async (method, args) => value, or throws {code: ...}.
```

**Android / Windows:** the native `collect-kit-bindings` cdylib embeds UniFFI
metadata. Use **that same revision's** library to generate language bindings.
Linux reference commands (generator writes files; do not hand-translate rules):

```sh
cargo build --locked --release -p collect-kit-bindings --features binding-generator
target/release/collect-kit-bindgen generate --library target/release/libcollect_kit_bindings.so --language kotlin --out-dir target/interop/android
# External C# generator for the pinned UniFFI 0.31 series:
cargo install --locked --git https://github.com/NordSecurity/uniffi-bindgen-cs --rev 7b1aaae16388a8d1e739114a632f357e1926296e uniffi-bindgen-cs
uniffi-bindgen-cs --library target/release/libcollect_kit_bindings.so --out-dir target/interop/windows
```

For Android build `collect-kit-bindings` with the Android NDK for each ABI, package
the shared library with the generated Kotlin and its JNA dependency. For
Windows build the cdylib for the application's architecture, package
`collect_kit_bindings.dll` with generated C#; enable unsafe interop in the consuming
.NET project. Do **not** ship the Linux library, the build-time bindgen tool or
host credentials. On all hosts use one Operation per request, read current,
perform the requested port effect, resume with its ID, and release the handle
at completion. See `contracts/v1/README.md` for trust/atomicity requirements.
Generated bindings alone are not an on-device or UI acceptance test.

### Managed-language conformance

The conformance workflow compiles the **generated** Kotlin and C# against
the same fixture as Rust/JS/Python. For a Linux JVM run, build as above and
invoke `tests/interop/kotlin.sh` with `JNA_JAR`, `JSON_JAR`, `KOTLIN_STDLIB`
and (if not in PATH) `KOTLINC`. CI pins Kotlin 2.2.21, JNA 5.17.0 and
org.json 20250107. For local .NET 8:

```sh
# Set CS to the absolute path of the generated collect_kit_bindings.cs.
dotnet build tests/interop/dotnet/Replay.csproj -o target/interop/dotnet -p:GeneratedBinding="$CS"
cp target/release/libcollect_kit_bindings.so target/interop/dotnet/
dotnet target/interop/dotnet/Replay.dll tests/interop/lifecycle.json target/interop/csharp.json
python3 tests/interop/verify.py tests/interop/lifecycle.json target/interop/native.json target/interop/csharp.json
```

A desktop JVM or Linux .NET result tests the real language binding, not an
Android installation or a Windows binary. The Windows CI job instead loads
the Windows DLL. The Android CI job links the arm64 library; it does not
claim to exercise an installed app.
