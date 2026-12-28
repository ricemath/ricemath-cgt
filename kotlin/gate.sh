#!/usr/bin/env bash
# Kotlin package: compile, replay, errors, coverage, page and the example of the page.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
for tool in javac java; do
    command -v "$tool" >/dev/null 2>&1 || { echo "Kotlin: required tool $tool is not installed" >&2; exit 1; }
done
kotlinc_dir=$(dirname "$(readlink -f "$(command -v kotlinc)")")
stdlib="$kotlinc_dir/../lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || { echo "Kotlin: kotlin-stdlib.jar is not in $kotlinc_dir/../lib" >&2; exit 1; }

cargo build --release --offline --locked -p ricemath-cgt-capi
lib="$PWD/target/release/libricemath_cgt_capi.so"
out=target/kotlin
mkdir -p "$out/java" "$out/main" "$out/test" "$out/example"
data="$out/fixture_results.tsv"
cargo run --offline --locked -j 2 --quiet -p ricemath-cgt-wasm --example fixture_results > "$data"

javac --release 22 -Xlint:all -Werror -d "$out/java" java/src/main/java/com/ricemath/cgt/*.java
kotlinc -Werror -jvm-target 22 -cp "$out/java" -d "$out/main" kotlin/src/main/kotlin/com/ricemath/cgt/kotlin/*.kt
kotlinc -Werror -jvm-target 22 -cp "$out/java:$out/main" -d "$out/test" kotlin/src/test/kotlin/*.kt

cp_path="$out/java:$out/main:$out/test:$stdlib"
run() { java --enable-native-access=ALL-UNNAMED -Dricemath.cgt.lib="$lib" -cp "$cp_path" "$@"; }
header=capi/include/ricemath_cgt.h
run TestMainKt coverage "$header" kotlin/src/main/kotlin/com/ricemath/cgt/kotlin kotlin/not-in-this-package.tsv
run TestMainKt replay "$data"
run TestMainKt errors
run TestMainKt page kotlin/README.md "$header" kotlin/not-in-this-package.tsv

# The complete example of the page and its output.
awk '/^```kotlin$/ { block=1; next } block && /^```$/ { exit } block { print }' kotlin/README.md > "$out/example/Example.kt"
awk '/^```text$/ { block=1; next } block && /^```$/ { exit } block { print }' kotlin/README.md > "$out/example/expected.txt"
kotlinc -Werror -jvm-target 22 -cp "$out/java:$out/main" -d "$out/example/classes" "$out/example/Example.kt"
run_example() { java --enable-native-access=ALL-UNNAMED -Dricemath.cgt.lib="$lib" -cp "$out/java:$out/main:$out/example/classes:$stdlib" ExampleKt; }
run_example > "$out/example/actual.txt"
diff -u "$out/example/expected.txt" "$out/example/actual.txt"
echo "Kotlin README example: PASS"
