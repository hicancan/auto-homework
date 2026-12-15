#!/usr/bin/env bash
# Linux JVM bridge (not an Android emulator). Start after run.sh generated
# Kotlin source and the reference native transcript; compiler and jars may be
# supplied in PATH / KOTLIN_STDLIB / JNA_JAR / JSON_JAR.
set -euo pipefail
cd "$(dirname "$0")/../.."
out=target/interop
: "${JNA_JAR:?JNA 5.17 jar required}" "${JSON_JAR:?org.json 20250107 jar required}" "${KOTLIN_STDLIB:?Kotlin standard library jar required}"
"${KOTLINC:-kotlinc}" -cp "$JNA_JAR:$JSON_JAR" "$out/ffi/uniffi/collect_kit_bindings/collect_kit_bindings.kt" tests/interop/jvm/Replay.kt -d "$out/replay.jar"
java -Djna.library.path="$PWD/target/release" -cp "$out/replay.jar:$KOTLIN_STDLIB:$JNA_JAR:$JSON_JAR" ReplayKt tests/interop/lifecycle.json "$out/kotlin.json"
python3 tests/interop/verify.py tests/interop/lifecycle.json "$out/native.json" "$out/kotlin.json"
