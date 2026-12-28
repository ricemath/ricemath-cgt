#!/usr/bin/env bash
# Visual Basic: build the example and the tests over the C# assembly, replay, errors, page and example.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }

export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
cargo build --release --offline --locked -p ricemath-cgt-capi
lib="$PWD/target/release/libricemath_cgt_capi.so"
out=target/vb
mkdir -p "$out/nosrc"
data="$out/fixture_results.tsv"
cargo run --offline --locked -j 2 --quiet -p ricemath-cgt-wasm --example fixture_results > "$data"

src="-p:RestoreSources=$PWD/$out/nosrc"
dotnet build vb/tests/RiceMath.Cgt.Vb.Tests.vbproj -c Release "$src" -warnaserror
dotnet build vb/example/Example.vbproj -c Release "$src" -warnaserror
RICEMATH_CGT_LIB="$lib" dotnet "$out/bin/RiceMath.Cgt.Vb.Tests/Release/net10.0/RiceMath.Cgt.Vb.Tests.dll" "$lib" "$data" vb/README.md

# The complete example of the page and its output.
mkdir -p "$out/example"
awk '/^```vb$/ { block=1; next } block && /^```$/ { exit } block { print }' vb/README.md > "$out/example/page.vb"
awk '/^```text$/ { block=1; next } block && /^```$/ { exit } block { print }' vb/README.md > "$out/example/expected.txt"
diff -u "$out/example/page.vb" vb/example/Program.vb
RICEMATH_CGT_LIB="$lib" dotnet "$out/bin/Example/Release/net10.0/Example.dll" > "$out/example/actual.txt"
diff -u "$out/example/expected.txt" "$out/example/actual.txt"
echo "Visual Basic README example: PASS"
