#!/usr/bin/env bash
# Swift package: build, replay, errors, coverage, page and the example of the page.
set -euo pipefail
here="${BASH_SOURCE[0]%/*}"; [ "$here" = "${BASH_SOURCE[0]}" ] && here=.
cd "$here/.."
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }

cargo build --release --offline --locked -p ricemath-cgt-capi
lib_dir="$PWD/target/release"
[ -f "$lib_dir/libricemath_cgt_capi.so" ] || { echo "Swift: the C library was not built" >&2; exit 1; }
out="$PWD/target/swift"
mkdir -p "$out"
data="$out/fixture_results.tsv"
cargo run --offline --locked -j 2 --quiet -p ricemath-cgt-wasm --example fixture_results > "$data"

export RICEMATH_CGT_HEADER="$PWD/capi/include/ricemath_cgt.h"
export RICEMATH_CGT_SOURCES="$PWD/swift/Sources/RiceMathCgt"
export RICEMATH_CGT_EXCLUDED="$PWD/swift/not-in-this-package.tsv"
export RICEMATH_CGT_README="$PWD/swift/README.md"
export RICEMATH_CGT_REPLAY="$data"

flags=(--package-path swift --scratch-path "$out" -Xswiftc -warnings-as-errors
    -Xlinker -L -Xlinker "$lib_dir" -Xlinker -rpath -Xlinker "$lib_dir")
log="$out/test.log"
swift test "${flags[@]}" 2>&1 | tee "$log"
count=$(grep -E 'Executed [0-9]+ tests?' "$log" | tail -n 1 | sed -E 's/.*Executed ([0-9]+) tests?.*/\1/')
[ -n "$count" ] && [ "$count" -gt 0 ] || { echo "Swift: no test was executed" >&2; exit 1; }
if grep -E 'Executed [0-9]+ tests?.*skipped' "$log" >/dev/null; then
    echo "Swift: a test was skipped" >&2; exit 1
fi
echo "Swift: $count tests executed"

# The complete example of the page and its output.
example="$out/example"
mkdir -p "$example"
awk '/^```swift$/ { block=1; next } block && /^```$/ { exit } block { print }' swift/README.md > "$example/main.swift"
awk '/^```text$/ { block=1; next } block && /^```$/ { exit } block { print }' swift/README.md > "$example/expected.txt"
[ -s "$example/main.swift" ] && [ -s "$example/expected.txt" ] || { echo "Swift: the page has no example" >&2; exit 1; }
diff -u "$example/main.swift" swift/Sources/RiceMathCgtExample/main.swift
swift build "${flags[@]}" --product RiceMathCgtExample
bin=$(swift build "${flags[@]}" --show-bin-path)
"$bin/RiceMathCgtExample" > "$example/actual.txt"
diff -u "$example/expected.txt" "$example/actual.txt"
echo "Swift README example: PASS"
