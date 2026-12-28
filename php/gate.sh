#!/usr/bin/env bash
# Gate of the PHP package: build the C library, make the replay data, run the tests.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || { echo "PHP: PHP 8.2 or later is needed, found $(php -r 'echo PHP_VERSION;')" >&2; exit 1; }
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || { echo "PHP: the extension ffi is not loaded" >&2; exit 1; }

python3 -I tools/gen_php.py --check

nice -n 10 cargo build --release --offline --locked -j 2 -p ricemath-cgt-capi
LIB="$PWD/target/release/libricemath_cgt_capi.so"
test -f "$LIB" || { echo "PHP: the C library was not built: $LIB" >&2; exit 1; }

mkdir -p target/php
# The same command as the Java step of tools/gate.sh, with its output in target/php/.
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-cgt-wasm --example fixture_results > target/php/fixture_results.tsv

for f in php/src/*.php php/tests/*.php; do php -l "$f" >/dev/null; done

export RICEMATH_CGT_LIB="$LIB"
run() { php -d ffi.enable=1 -d error_reporting=32767 -d display_errors=1 "$@"; }
run php/tests/coverage.php
run php/tests/errors.php
run php/tests/loader.php
run php/tests/replay.php target/php/fixture_results.tsv
run php/tests/page.php
echo "PHP: all tests passed"
