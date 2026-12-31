#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "$(dirname "$0")/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
# check_tools NAME...: print "MISSING TOOL: name" for each program that is not on PATH, then stop
# with exit code 1. It names all missing tools in one run.
check_tools() {
  local t missing=0
  for t in "$@"; do
    if ! command -v "$t" >/dev/null 2>&1; then
      printf 'MISSING TOOL: %s\n' "$t" >&2
      missing=1
    fi
  done
  [ "$missing" -eq 0 ] || exit 1
}
require_tool() {
  check_tools "$1"
}
installed_rust_targets() {
  rustup target list --installed
}
require_target() {
  local installed
  installed=$(installed_rust_targets) || fail "cannot list installed Rust targets"
  case $'\n'"$installed"$'\n' in
    *$'\n'"$1"$'\n'*) ;;
    *) fail "required Rust target $1 is not installed (rustup target add $1)" ;;
  esac
}
# A channel install can omit a target that another install of the same compiler
# already contains. Point later commands at that install. Do not download.
select_toolchain_with_targets() {
  command -v rustc >/dev/null 2>&1 || return 0
  local -a needed
  local missing installed t name hash active_hash targets ok line root
  needed=(thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu)
  installed=$(installed_rust_targets 2>/dev/null) || return 0
  missing=0
  for t in "${needed[@]}"; do
    case $'\n'"$installed"$'\n' in
      *$'\n'"$t"$'\n'*) ;;
      *) missing=1 ;;
    esac
  done
  [ "$missing" -eq 0 ] && return 0
  active_hash=$(rustc --version --verbose 2>/dev/null | sed -n 's/^commit-hash: //p') || true
  [ -n "${active_hash}" ] || return 0
  while IFS= read -r line; do
    name=${line%% *}
    [ -n "$name" ] || continue
    hash=$(RUSTUP_TOOLCHAIN="$name" rustc --version --verbose 2>/dev/null | sed -n 's/^commit-hash: //p') || true
    [ "$hash" = "$active_hash" ] || continue
    targets=$(RUSTUP_TOOLCHAIN="$name" installed_rust_targets 2>/dev/null) || true
    ok=1
    for t in "${needed[@]}"; do
      case $'\n'"$targets"$'\n' in
        *$'\n'"$t"$'\n'*) ;;
        *) ok=0 ;;
      esac
    done
    [ "$ok" -eq 1 ] || continue
    root=${RUSTUP_HOME:-$HOME/.rustup}/toolchains/$name
    [ -x "$root/bin/rustfmt" ] || continue
    [ -x "$root/bin/cargo-clippy" ] || continue
    export RUSTUP_TOOLCHAIN="$name"
    return 0
  done < <(rustup toolchain list 2>/dev/null || true)
}

# The Ada tools can be in a folder that is not on the default PATH.
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then
  PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
  export PATH
fi

check_tools c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint \
  mh_lint mh_metric mh_style mkoctfile nm node octave perl perlcritic perltidy prove \
  python3 R Rscript ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc eslint prettier \
  gfortran fpm cobc javac java javadoc jar dotnet maturin gprbuild gnat gnatformat gnatcheck gnatprove
select_toolchain_with_targets
for target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
  require_target "$target"
done
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
python3 -c 'import pytest' >/dev/null 2>&1 || fail "required Python module pytest is missing"
Rscript -e 'quit(status = !requireNamespace("testthat", quietly = TRUE))' >/dev/null 2>&1 || fail "required R package testthat is missing"
for package in @types/node typescript-eslint; do
  [ -d "$JS_TOOLS/node_modules/$package" ] || fail "required Office.js package $package is missing"
done
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is missing"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is missing"

require_tool gfortran
require_tool fpm
require_tool cobc
cobc_version=$(cobc --version) || fail "cobc --version failed"
cobc_version=${cobc_version%%$'\n'*}
[[ $cobc_version =~ GnuCOBOL\)\ ([3-9]|[1-9][0-9])\. ]] || fail "cobc must be GnuCOBOL 3 or later"

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "workflow actions are pinned by full commit hash"
for workflow in .github/workflows/*.yml; do
  [ -f "$workflow" ] || continue
  while IFS= read -r line || [ -n "$line" ]; do
    if [[ "$line" =~ ^[[:space:]]*(-[[:space:]]*)?uses: ]]; then
      if [[ ! "$line" =~ ^[[:space:]]*(-[[:space:]]*)?uses:[[:space:]]+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(/[A-Za-z0-9_./-]+)?@[[:xdigit:]]{40}[[:space:]]+#[[:space:]]+[^[:space:]].*$ ]]; then
        fail "workflow action must be pinned by full commit hash"
      fi
    fi
  done < "$workflow"
done

step "wheels workflow: py-v* trigger, publish needs wheels, id-token only on publish, version check, pins"
python3 -I tools/check_wheels_workflow.py
python3 -I tools/check_wheels_workflow.py --self-test

step "action pins: no bad pypa/gh-action-pypi-publish pin, every uses sha is 40 hex"
python3 -I tools/check_action_pins.py
python3 -I tools/check_action_pins.py --self-test

step "npm workflow: publish only on npm-v tags in environment npm, manual run is a dry run, sha pins"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "third-party notices: NOTICE has the licence texts of the compiled crates"
python3 -I tools/third_party_notices.py --check

step "Python version: python/pyproject.toml has the version of the root Cargo.toml"
python3 -I tools/check_python_version.py
python3 -I tools/check_python_version.py --self-test

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PY'
import json
from pathlib import Path
import re
import sys


def require(condition, message):
    if not condition:
        sys.exit(f"gate: ERROR: {message}")


try:
    citation = Path("CITATION.cff").read_text(encoding="utf-8")
    zenodo = json.loads(Path(".zenodo.json").read_text(encoding="utf-8"))
except (OSError, ValueError) as error:
    sys.exit(f"gate: ERROR: release metadata: {error}")

# Read the simple scalar fields used by the repository's CFF form.
def scalar(value):
    value = value.strip()
    if value.startswith('"'):
        return json.loads(value)
    if value.startswith("'") and value.endswith("'"):
        return value[1:-1].replace("''", "'")
    return value


fields = {}
try:
    for line in citation.splitlines():
        match = re.fullmatch(r"([a-z-]+):\s*(.*)", line)
        if match:
            fields[match[1]] = scalar(match[2])
        owner = re.fullmatch(r'\s*(?:-\s+)?(orcid|doi|date-released):\s*(.*)', line)
        if owner:
            require(owner[2].strip() == '""', f"CITATION.cff {owner[1]} must be empty")
except ValueError as error:
    sys.exit(f"gate: ERROR: CITATION.cff scalar: {error}")

require(fields.get("cff-version") == "1.2.0", "CITATION.cff cff-version must be 1.2.0")
require(bool(fields.get("title")), "CITATION.cff title is required")
require(fields.get("license") == "MIT OR Apache-2.0", "CITATION.cff license must be MIT OR Apache-2.0")
require(isinstance(zenodo, dict), ".zenodo.json must be an object")
require(zenodo.get("title") == fields["title"], "release metadata titles must match")
require(zenodo.get("license") == "MIT OR Apache-2.0", ".zenodo.json license must be MIT OR Apache-2.0")
for field in ("doi", "publication_date"):
    require(zenodo.get(field) == "", f".zenodo.json {field} must be empty")
creators = zenodo.get("creators")
require(isinstance(creators, list) and bool(creators), ".zenodo.json creators must be a nonempty list")
for creator in creators:
    require(isinstance(creator, dict) and creator.get("orcid") == "", ".zenodo.json creator orcid must be empty")
PY

step "crates.io package: file list and size"
python3 -I - <<'PY'
import os
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile

FIXED = ("Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
         "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff")
FOLDERS = ("src/", "tests/", "examples/")
# Extra include paths of Cargo.toml that a test reads; a path ending in "/" is a folder.
EXTRA = ()
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5_000_000


def fail(message):
    sys.exit(f"gate: ERROR: crates.io package: {message}")


def allowed(path):
    if path in FIXED or path.startswith(FOLDERS):
        return True
    return any(path == extra or (extra.endswith("/") and path.startswith(extra)) for extra in EXTRA)


try:
    patch = f'patch.crates-io.ricemath-core.path="{Path.cwd() / "vendor" / "generated" / "num-core"}"'
    run = subprocess.run(["cargo", "package", "--list", "--allow-dirty", "--offline",
                          "--config", patch],
                         capture_output=True, text=True, check=False)
except OSError as error:
    fail(f"cargo package --list: {error}")
if run.returncode != 0:
    fail(f"cargo package --list failed with status {run.returncode}: {run.stderr.strip()}")
files = [line.strip() for line in run.stdout.splitlines() if line.strip()]
for path in files:
    if not allowed(path):
        fail(f"path not allowed in the package: {path}")
for path in REQUIRED:
    if path not in files:
        fail(f"required file missing from the package: {path}")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in files:
            if Path(path).is_file():
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.unlink(archive)
if size > LIMIT:
    fail(f"archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(files)} files, archive {size} bytes")
PY

step "crates.io package: unpack it and run its tests with no python3, node or git"
python3 -I - <<'PY'
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile

repo = Path.cwd()
CRATE = "ricemath-cgt"


def fail(message):
    sys.exit(f"gate: ERROR: package test: {message}")


patch = f'patch.crates-io.ricemath-core.path="{repo / "vendor" / "generated" / "num-core"}"'
run = subprocess.run(["cargo", "package", "--no-verify", "--allow-dirty", "--offline",
                      "--config", patch],
                     capture_output=True, text=True, check=False)
if run.returncode != 0:
    fail(f"cargo package failed: {run.stderr.strip()}")
crates = sorted((repo / "target" / "package").glob(f"{CRATE}-*.crate"))
if len(crates) != 1:
    fail(f"expected one .crate file of {CRATE}, found {len(crates)}")
work = Path(tempfile.mkdtemp(prefix="cgt-package-test-"))
try:
    with tarfile.open(crates[0]) as package:
        package.extractall(work / "unpacked", filter="data")
    unpacked = [p for p in (work / "unpacked").iterdir() if p.is_dir()]
    if len(unpacked) != 1:
        fail("the package holds no single folder")
    tools = work / "bin"
    tools.mkdir()
    for name in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
        found = shutil.which(name)
        if found:
            (tools / name).symlink_to(found)
    for name in ("python3", "node", "git"):
        script = tools / name
        script.write_text(f"#!/bin/sh\necho '{name} is not available in the package test' >&2\nexit 127\n")
        script.chmod(0o755)
    env = dict(os.environ, PATH=str(tools), CARGO_TARGET_DIR=str(repo / "target" / "package-test"))
    # The files of a package carry one fixed time, so a build kept from an earlier unpack looks fresh and
    # holds the old folder in CARGO_MANIFEST_DIR. Remove the build of the crate first.
    subprocess.run(["cargo", "clean", "--offline", "-p", CRATE], cwd=unpacked[0], env=env,
                   capture_output=True, text=True, check=False)
    test = subprocess.run(["cargo", "test", "--offline", "--config", patch], cwd=unpacked[0], env=env,
                          capture_output=True, text=True, check=False)
    if test.returncode != 0:
        print(test.stdout)
        print(test.stderr, file=sys.stderr)
        fail(f"cargo test failed in the unpacked package (status {test.returncode})")
    total = sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", test.stdout))
    print(f"package test: {total} tests passed in the unpacked package")
    if total == 0:
        fail("no test ran in the unpacked package")
finally:
    shutil.rmtree(work, ignore_errors=True)
PY

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "bibliography register: tests of the checker, then the check (standard-library)"
python3 -I -m unittest discover -s tests/bibliography
python3 -I tools/bibliography.py --check

step "user text has no task names, plan rows or Row/task before a task name (standard-library check)"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "public function rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "no C files: step not needed"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "no JavaScript files: step not needed"
else
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo check with the minimum Rust version (rust-version in Cargo.toml)"
MSRV="$(sed -n 's/^rust-version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)"
[ -n "$MSRV" ] || fail "Cargo.toml has no rust-version"
if RUSTUP_TOOLCHAIN="$MSRV" cargo --version >/dev/null 2>&1; then
  echo "running: RUSTUP_TOOLCHAIN=$MSRV cargo check --offline --locked --release --workspace --lib"
  RUSTUP_TOOLCHAIN="$MSRV" CARGO_TARGET_DIR=target/msrv cargo check --offline --locked --release --workspace --lib
  echo "minimum Rust version check: ran with Rust $MSRV"
else
  fail "MISSING TOOL: Rust toolchain $MSRV (rust-version in Cargo.toml)"
fi

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report is current"
cargo run --offline --locked $J --example validation_report | diff - docs/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --check

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-cgt-capi
mkdir -p target/capi

step "C library: header names equal the exported symbols"
sed -n 's/^[^#]* \(rm_cgt_[a-z0-9_]*\)(.*/\1/p' capi/include/ricemath_cgt.h | LC_ALL=C sort > target/capi/header-names.txt
nm -D --defined-only target/release/libricemath_cgt_capi.so | awk '$3 ~ /^rm_cgt_/ { print $3 }' | LC_ALL=C sort > target/capi/exported-names.txt
diff -u target/capi/header-names.txt target/capi/exported-names.txt

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_cgt_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke

step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-cgt-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_cgt_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_cgt_capi -o target/capi/example-shared
awk '/^<!-- expected output of capi\/examples\/example.c -->$/ { marked = 1; next }
     marked && /^```text$/ { block = 1; next }
     block && /^```$/ { exit }
     block { print }' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.actual
diff -u target/capi/example.expected target/capi/example.actual
LD_LIBRARY_PATH="target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" target/capi/example-shared > target/capi/example-shared.actual
diff -u target/capi/example.expected target/capi/example-shared.actual

step "C library: parts list and pkg-config file"
sbom_dir=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-cgt-capi "$sbom_dir/capi.cdx.json"
test -s "$sbom_dir/capi.cdx.json"
pc_dir=$(mktemp -d)
mkdir -p "$pc_dir/include" "$pc_dir/lib"
cp capi/include/ricemath_cgt.h "$pc_dir/include/"
cp target/release/libricemath_cgt_capi.so "$pc_dir/lib/"
python3 -I tools/c_pkg_config.py "$pc_dir" ricemath_cgt_capi
PKG_CONFIG_PATH="$pc_dir/lib/pkgconfig" pkg-config --cflags --libs ricemath_cgt_capi
pc_flags=$(PKG_CONFIG_PATH="$pc_dir/lib/pkgconfig" pkg-config --cflags --libs ricemath_cgt_capi)
# shellcheck disable=SC2086
cc -std=c99 capi/examples/example.c $pc_flags -o "$pc_dir/example"
LD_LIBRARY_PATH="$pc_dir/lib" "$pc_dir/example" > "$pc_dir/example.actual"
diff -u target/capi/example.expected "$pc_dir/example.actual"

step "C library: every function example of docs/c-api.md runs and prints the text block after it"
bash capi/tests/doc_examples.sh target/release/libricemath_cgt_capi.a

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
export RICEMATH_REPO_TESTS=1

step "Java: release 22, Maven metadata, jar-only replay, private loader cleanup and four threads"
require_tool javac
require_tool java
require_tool javadoc
require_tool jar
ruff check --config tools/lint/ruff-baseline.toml java/*.py
mkdir -p target/java
cargo run --offline --locked $J --quiet -p ricemath-cgt-wasm --example fixture_results > target/java/fixture_results.tsv
bash java/check.sh target/java/fixture_results.tsv

step "C#: build with no package source, format check and replay tests (csharp/)"
require_tool dotnet
mkdir -p target/csharp/empty-source
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
CS_SOURCE="-p:RestoreSources=$PWD/target/csharp/empty-source"
dotnet build csharp/tests/RiceMath.Cgt.Tests.csproj -c Release "$CS_SOURCE" -warnaserror
dotnet format csharp/tests/RiceMath.Cgt.Tests.csproj --verify-no-changes --no-restore
dotnet format csharp/src/RiceMath.Cgt.csproj --verify-no-changes --no-restore
dotnet target/csharp/bin/RiceMath.Cgt.Tests/Release/net10.0/RiceMath.Cgt.Tests.dll \
  "$PWD/target/release/libricemath_cgt_capi.so" target/java/fixture_results.tsv \
  capi/include/ricemath_cgt.h csharp/README.md
test -z "$(git ls-files csharp | grep -E '(^|/)(obj|bin)/')" || fail "build output of csharp/ is tracked"

step "C#: pack the NuGet package for this platform and replay against it from a local folder"
bash csharp/pack.sh

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod || exit 1
(cd go && go build ./... && go vet -tags ricemath_capi ./...)
for copy in go/testdata/fixtures/*; do
  cmp -s "$copy" "tests/fixtures/${copy##*/}" || fail "$copy differs from tests/fixtures/${copy##*/}"
done

step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done

step "Go: staticcheck and golangci-lint"
# A home cache can report as writable and still reject new files. Keep the
# analysis output in a directory this process can create.
STATICCHECK_CACHE=${TMPDIR:-/tmp}/ricemath-staticcheck
GOLANGCI_LINT_CACHE=${TMPDIR:-/tmp}/ricemath-golangci-lint
mkdir -p "$STATICCHECK_CACHE" "$GOLANGCI_LINT_CACHE"
export STATICCHECK_CACHE GOLANGCI_LINT_CACHE
(cd go && staticcheck -tags ricemath_capi ./...)
# Wait for another gate's lint run to release the shared lock.
(cd go && golangci-lint run --build-tags ricemath_capi --allow-serial-runners ./...)

step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)

step "Go: the module alone (a copy of go/ outside the repository)"
if true; then
  tmp=$(mktemp -d)
  git archive --format=tar HEAD go > "$tmp/go.tar"
  tar -xf "$tmp/go.tar" -C "$tmp"
  (
    cd "$tmp/go"
    unset RICEMATH_REPO_TESTS
    export CGO_ENABLED=0
    test "$(go list -m)" = ricemath.com/cgt
    go build ./...
    go vet ./...
    go test -count=1 ./...
    go mod tidy -diff
  )
  rm -rf "$tmp"
fi

ADA_OBJ="$PWD/target/ada/lib"
export RICEMATH_ADA_OBJ="$ADA_OBJ"

step "Ada: build with warnings as errors (ada/)"
if command -v gprbuild >/dev/null 2>&1 && command -v gnat >/dev/null 2>&1; then
  gprbuild -P ada/ricemath_cgt.gpr -p -q -j2
else
  fail "required tool gprbuild is not installed (install the package gprbuild)"
fi

step "Ada: gnatformat --check"
if command -v gnatformat >/dev/null 2>&1; then
  (cd ada && gnatformat --check -P ricemath_cgt.gpr)
else
  fail "MISSING TOOL: gnatformat"
fi

step "Ada: gnatcheck"
if command -v gnatcheck >/dev/null 2>&1; then
  # An unknown rule prints a message and is a failure; findings are in gnatcheck.out.
  gnatcheck_log="$(mktemp)"
  gnatcheck_rc=0
  (cd ada && gnatcheck -P ricemath_cgt.gpr -rules -from=gnatcheck.rules) \
    >"$gnatcheck_log" 2>&1 || gnatcheck_rc=$?
  tr '\r' '\n' <"$gnatcheck_log" | grep -v '^Units remaining' || true
  if grep -q 'unknown rule' "$gnatcheck_log"; then gnatcheck_rc=1; fi
  if [ -f "$ADA_OBJ/gnatcheck.out" ]; then
    if grep -E '^ *(non-exempted violations|compilation errors|internal errors|rule exemption warnings) *: *[1-9]' "$ADA_OBJ/gnatcheck.out" >/dev/null; then
      cat "$ADA_OBJ/gnatcheck.out"
      gnatcheck_rc=1
    fi
  fi
  rm -f "$gnatcheck_log"
  if [ "$gnatcheck_rc" -ne 0 ]; then echo "gnatcheck failed (exit $gnatcheck_rc)"; exit 1; fi
else
  fail "MISSING TOOL: gnatcheck"
fi

step "Ada: gnatprove level 2, silver, on the SPARK units"
if command -v gnatprove >/dev/null 2>&1; then
  (cd ada && gnatprove -P ricemath_cgt.gpr --level=2 --mode=silver -j2 --warnings=error)
else
  fail "MISSING TOOL: gnatprove"
fi

step "Ada: AUnit tests (Float and Long_Float)"
if command -v gprbuild >/dev/null 2>&1; then
  if [ -d /usr/share/gpr ]; then GPR_PROJECT_PATH="/usr/share/gpr${GPR_PROJECT_PATH:+:$GPR_PROJECT_PATH}"; export GPR_PROJECT_PATH; fi
  if ! gprls -P aunit >/dev/null 2>&1; then
    echo "ERROR: AUnit is missing (aunit.gpr not found); install AUnit"
    exit 1
  fi
  gprbuild -P ada/tests/ricemath_cgt_tests.gpr -p -q -j2
  "$ADA_OBJ/tests/run_tests"
else
  fail "required tool gprbuild is not installed (install the package gprbuild)"
fi

step "Perl: perl -c and podchecker (perl/)"
mapfile -d '' perl_files < <(
  shopt -s globstar nullglob
  for file in perl/**/*.pm perl/**/*.t perl/**/*.pl perl/**/Makefile.PL; do
    if [[ -f "$file" && ! -L "$file" ]]; then printf '%s\0' "$file"; fi
  done | sort -z
)
for f in "${perl_files[@]}"; do
  perl -Iperl/lib -c "$f"
  if [[ "$f" == *.pm ]]; then
    # podchecker can return success even when warnings were emitted.
    out=$(podchecker -warnings -warnings "$f" 2>&1)
    printf '%s\n' "$out"
    if [[ "$out" == *'*** WARNING:'* || "$out" == *'*** ERROR:'* ]]; then exit 1; fi
  fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
# Enforce named policies and a reason.
perl -e '
  for my $file (@ARGV) {
    open my $fh, "<", $file or die "$file: $!\n";
    while (<$fh>) {
      if (/##\s*no\s+critic\b/ &&
          !/## no critic \([A-Za-z][A-Za-z0-9_]*(?:::[A-Za-z][A-Za-z0-9_]*)+(?:\s*,\s*[A-Za-z][A-Za-z0-9_]*(?:::[A-Za-z][A-Za-z0-9_]*)+)*\) -- \S.*$/) {
        die "$file:$.: expected named critic policies and a -- reason\n";
      }
    }
    close $fh or die "$file: $!\n";
  }
' "${perl_files[@]}"
perlcritic --profile perl/.perlcriticrc "${perl_files[@]}"

step "Perl: perltidy -st shows no change"
for f in "${perl_files[@]}"; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done

step "Perl: tests under prove"
prove -I perl/lib -r perl/t

step "Perl: standalone CPAN tarball builds and tests outside the repository"
python3 -I - <<'PY_CPAN'
from pathlib import Path
import shutil
import subprocess
import tarfile
import tempfile

# Given a release archive outside the checkout, when built, then its tests pass.
with tempfile.TemporaryDirectory(prefix="ricemath-cpan-build-") as build_dir, \
     tempfile.TemporaryDirectory(prefix="ricemath-cpan-test-") as test_dir:
    dist = Path(build_dir) / "dist"
    shutil.copytree("perl", dist)
    for command in (["perl", "Makefile.PL"], ["make", "-j", "2", "distcheck"],
                    ["make", "-j", "2", "dist"]):
        subprocess.run(command, cwd=dist, check=True, timeout=60)
    archive = dist / "Math-RiceMath-Cgt-v0.1.2.tar.gz"
    with tarfile.open(archive) as package:
        package.extractall(test_dir, filter="data")
    unpacked = Path(test_dir) / "Math-RiceMath-Cgt-v0.1.2"
    for command in (["perl", "Makefile.PL"], ["make", "-j", "2", "test"]):
        subprocess.run(command, cwd=unpacked, check=True, timeout=60)
PY_CPAN

step "R: install the package from r/ against the C library, replay the fixtures with testthat"
mkdir -p target/rlib
R CMD INSTALL --no-docs --library=target/rlib r
R_LIBS="$PWD/target/rlib" Rscript -e 'library(testthat); library(ricemath.cgt); test_dir("r/tests/testthat", reporter = "summary", stop_on_failure = TRUE)'

step "Fortran: build and test fortran/ against the C library, replay the fixtures, run the example"
(
  cd fortran
  export LD_LIBRARY_PATH="$PWD/../target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
  flags="-Wall -Wextra -Werror -Wno-maybe-uninitialized -std=f2018"
  link="-L$PWD/../target/release"
  fpm test --flag "$flags" --link-flag "$link"
  mkdir -p ../target/fortran
  fpm run --example demo --flag "$flags" --link-flag "$link" > ../target/fortran/demo.actual
)
awk '/^<!-- expected output of fortran\/example\/demo.f90 -->$/ { marked = 1; next }
     marked && /^```text$/ { block = 1; next }
     block && /^```$/ { exit }
     block { print }' fortran/README.md > target/fortran/demo.expected
test -s target/fortran/demo.expected
diff -u target/fortran/demo.expected target/fortran/demo.actual

step "COBOL: build and test cobol/ against the C library, replay the fixtures, run the example"
mkdir -p target/cobol
awk -F'\t' 'BEGIN { n = split("nim_square nim_inverse nim_sqrt nim_trace nim_order nim_product nim_power wythoff_pair is_wythoff_p_position wythoff_winning_move birthday nim_winning_move misere_nim_is_p_position moore_nim_is_p_position subtraction_grundy subtraction_period octal_grundy", names, " "); for (i = 1; i <= n; i++) wanted[names[i]] = 1 }
     !/^#/ && ($1 in wanted) { print $1 "\t" $2 "\t" $3 "\t" $4 "\t" $5 }' tests/fixtures/exact.tsv > target/cobol/cases.tsv
test -s target/cobol/cases.tsv
cobc_link="target/release/libricemath_cgt_capi.a -ldl -lpthread -lm"
cobc -x -j -free -I cobol/copy -o target/cobol/replay cobol/test/replay.cob $cobc_link
cobc -x -free -I cobol/copy -o target/cobol/demo cobol/example/demo.cob $cobc_link
target/cobol/demo > target/cobol/demo.actual
awk '/^<!-- expected output of cobol\/example\/demo.cob -->$/ { marked = 1; next }
     marked && /^```text$/ { block = 1; next }
     block && /^```$/ { exit }
     block { print }' cobol/README.md > target/cobol/demo.expected
test -s target/cobol/demo.expected
diff -u target/cobol/demo.expected target/cobol/demo.actual

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-cgt-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_cgt_wasm.wasm target/wasm/
node wasm/tests/check-types.mjs
cargo run --offline --locked $J --quiet -p ricemath-cgt-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/fixture_results.tsv
node --test wasm/tests/readme.mjs

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/ricemath_cgt_wasm.wasm > target/wasm/example.actual
awk '/^<!-- expected output of wasm\/js\/example.mjs -->$/ { marked = 1; next }
     marked && /^```text$/ { block = 1; next }
     block && /^```$/ { exit }
     block { print }' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.actual

step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then
  fail "old Python name prefix: rename to pyrmath"
fi

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml python
ruff format --config tools/lint/ruff.toml --check python

step "Python: pyo3 package build and lint (python/pyo3)"
# Its own workspace (excluded from the root one) and its own Cargo.lock; the build goes to target/pyo3.
(
  cd python/pyo3
  cargo fmt --check
  CARGO_TARGET_DIR="$OLDPWD/target/pyo3" cargo clippy --offline --locked $J --all-targets -- -D warnings
  CARGO_TARGET_DIR="$OLDPWD/target/pyo3" cargo build --offline --locked $J --release
)
test -s target/pyo3/release/lib_native_pyo3.so
cargo metadata --offline --no-deps --format-version 1 | python3 -I -c '
import json, sys
names = [p["manifest_path"] for p in json.load(sys.stdin)["packages"]]
sys.exit("python/pyo3 is a root workspace member" if any("/python/pyo3/" in n for n in names) else 0)'

step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-cgt-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_CGT_PYO3="$PWD/target/pyo3/release/lib_native_pyo3.so" RICEMATH_CGT_LIB="$PWD/target/release/libricemath_cgt_capi.so" RICEMATH_CGT_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests

step "Python: wheel build with maturin, install and replay through pyo3"
# maturin is checked at the start of the gate by check_tools.
{
  wheel_start=$SECONDS
  cp LICENSE-MIT LICENSE-APACHE NOTICE python/
  rm -rf target/wheels target/wheel-venv target/wheel-run python/pyrmathcgt/_lib
  # The ctypes layer needs the C library of capi/ (built by an earlier step) inside the wheel.
  test -s target/release/libricemath_cgt_capi.so
  mkdir -p python/pyrmathcgt/_lib
  cp target/release/libricemath_cgt_capi.so python/pyrmathcgt/_lib/
  (
    cd python
    CARGO_TARGET_DIR="$OLDPWD/target/pyo3" CARGO_BUILD_JOBS=2 PYTHONDONTWRITEBYTECODE=1 \
      maturin build --quiet --release --locked --offline --out "$OLDPWD/target/wheels"
  )
  rm -rf python/pyrmathcgt/_lib
  wheels=(target/wheels/*.whl)
  [ "${#wheels[@]}" -eq 1 ] || fail "expected exactly one wheel, found: ${wheels[*]}"
  wheel_file="${wheels[0]}"
  # The wheel carries the same LICENSE-MIT, LICENSE-APACHE and NOTICE as the root.
  python3 -I - "$wheel_file" <<'PY' || fail "wheel licence files differ from the root files"
import sys
import zipfile
from pathlib import Path

root = Path(".")
with zipfile.ZipFile(sys.argv[1]) as wheel:
    for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
        inside = [n for n in wheel.namelist() if n.endswith(".dist-info/licenses/" + name)]
        if len(inside) != 1 or wheel.read(inside[0]) != (root / name).read_bytes():
            sys.exit(f"wheel file {name} missing or different")
PY
  case "$(basename "$wheel_file")" in
    *-any.whl) fail "wheel is pure (-any): $wheel_file" ;;
    pyrmathcgt-0.1.2-cp311-abi3-*.whl) echo "wheel: $(basename "$wheel_file")" ;;
    *) fail "unexpected wheel name: $wheel_file" ;;
  esac
  python3 -m venv --system-site-packages target/wheel-venv
  target/wheel-venv/bin/python -m pip install --quiet --no-deps --no-index "$wheel_file"
  mkdir -p target/wheel-run
  (
    cd target/wheel-run
    unset RICEMATH_CGT_LIB RICEMATH_CGT_PYO3 PYTHONPATH
    venv_python="$OLDPWD/target/wheel-venv/bin/python"
    # The wheel tests check the file list, the installed pyo3 module and the replay through it.
    PYTHONDONTWRITEBYTECODE=1 RICEMATH_CGT_WHEEL="$OLDPWD/$wheel_file" RICEMATH_CGT_RESULTS="$OLDPWD/target/python/fixture_results.tsv" \
      "$venv_python" -m pytest -q -p no:cacheprovider "$OLDPWD/python/tests/test_pyo3_wheel.py" "$OLDPWD/python/tests/test_replay.py"
  )
  echo "wheel seconds: $((SECONDS - wheel_start))"
}

step "Python: keep.rs lists every exported C function"
python3 -I tools/gen_keep.py --check

step "Python: free-threaded feature checks with the normal Python"
(
  cd python/pyo3
  CARGO_TARGET_DIR="$OLDPWD/target/pyo3" cargo check --offline --locked $J --no-default-features --features free-threaded
)

step "Python: source package holds the Rust sources and no built library; install without a C library"
{
  sdist_start=$SECONDS
  rm -rf target/sdist python/pyrmathcgt/_lib
  CARGO_TARGET_DIR="$PWD/target/pyo3" bash tools/python/build_sdist.sh target/sdist
  python3 -I - target/sdist <<'PY'
import sys
import tarfile
from pathlib import Path

archives = list(Path(sys.argv[1]).glob("*.tar.gz"))
if len(archives) != 1:
    sys.exit(f"expected one source package, found {archives}")
with tarfile.open(archives[0]) as tar:
    members = tar.getnames()
    names = [n.split("/", 1)[1] for n in members if "/" in n]
need = ("Cargo.toml", "Cargo.lock", "src/lib.rs", "capi/Cargo.toml", "capi/src/lib.rs",
        "python/pyo3/Cargo.toml", "python/pyo3/Cargo.lock", "python/pyo3/src/lib.rs",
        "python/pyo3/src/keep.rs", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE")
missing = [n for n in need if n not in names]
if missing:
    sys.exit(f"source package misses {missing}")
for licence in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    entries = [name for name in members if name.rsplit("/", 1)[-1] == licence]
    if len(entries) != 1 or len(entries[0].split("/")) != 2:
        sys.exit(f"source package must contain one root {licence}, found {entries}")
built = [n for n in names if n.endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd"))]
if built:
    sys.exit(f"source package holds built files: {built}")
print(f"source package: {archives[0].name}, {len(names)} files")
PY
  for licence in LICENSE-MIT LICENSE-APACHE NOTICE; do
    cmp "$licence" "python/$licence" || fail "source package build did not restore python/$licence"
  done
  bash tools/python/sdist_install_check.sh target/sdist target/python/fixture_results.tsv
  echo "source package seconds: $((SECONDS - sdist_start))"
}

step "MATLAB: generated files match the C header"
matlab_start=$SECONDS
python3 -I tools/matlab/gen_mex.py --check
echo "MATLAB generation seconds: $((SECONDS - matlab_start))"
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
matlab_start=$SECONDS
python3 -I - <<'PYTHON'
from pathlib import Path
import re
for path in Path("matlab").rglob("*.m"):
    for line in path.read_text().splitlines():
        if "mh:ignore_style" in line and not re.search(r"mh:ignore_style -- \S", line):
            raise SystemExit(f"{path}: missing style justification")
        if "pragma Justify" in line and not re.search(r'Justify\([^,]+, "[^"]+", "\S[^"]*"\);', line):
            raise SystemExit(f"{path}: missing metric justification")
PYTHON
mh_style --single matlab
mh_lint --single matlab
mh_metric --single --ci matlab
echo "MATLAB miss_hit seconds: $((SECONDS - matlab_start))"
step "MATLAB: MEX gateway C lint"
matlab_start=$SECONDS
M_INC=(-Icapi/include -Imatlab/src -Imatlab/generated -isystem "$(mkoctfile -p OCTINCLUDEDIR)")
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer "${M_INC[@]}" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet --header-filter='matlab/' matlab/src/mex_core.c -- -std=c99 "${M_INC[@]}"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --language=c -U__cplusplus --suppress=toomanyconfigs --quiet --suppress="*:$(mkoctfile -p OCTINCLUDEDIR)/*" "${M_INC[@]}" matlab/src/mex_core.c
echo "MATLAB C lint seconds: $((SECONDS - matlab_start))"
step "MATLAB: mkoctfile --mex build and Octave tests"
matlab_start=$SECONDS
cargo build --offline --locked $J --release -p ricemath-cgt-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_cgt_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_cgt_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-cgt-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_CGT_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
echo "MATLAB build/tests seconds: $((SECONDS - matlab_start))"

step "Excel: functions.json matches the JSDoc"
excel_start=$SECONDS
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else echo "excel/tools/addin.mjs is not present: step not needed"; fi
echo "Excel functions.json seconds: $((SECONDS - excel_start))"
step "Excel: tsc --strict --noEmit"
excel_start=$SECONDS
tsc -p excel/tsconfig.json --noEmit
tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
echo "Excel tsc seconds: $((SECONDS - excel_start))"
step "Excel: eslint (typescript-eslint strict) and prettier --check"
excel_start=$SECONDS
find excel -type f \( -name '*.ts' -o -name '*.mjs' \) -exec perl -ne '
  if (/eslint-disable/ && !m{^\s*// eslint-disable-next-line [\@a-zA-Z0-9_/-]+(?:,\s*[\@a-zA-Z0-9_/-]+)* -- \S.*$}) {
    die "$ARGV:$.: expected named eslint rule and a -- reason\n";
  }
  close ARGV if eof;
' {} +
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel
echo "Excel lint seconds: $((SECONDS - excel_start))"
step "Excel: manifest check"
excel_start=$SECONDS
if [ -f excel/manifest.xml ]; then
  node excel/tools/addin.mjs check-manifest
else echo "excel/manifest.xml is not present: step not needed"; fi
echo "Excel manifest seconds: $((SECONDS - excel_start))"
step "Excel: custom functions under Node over the wasm module"
excel_start=$SECONDS
RICEMATH_CGT_WASM="$PWD/target/wasm/ricemath_cgt_wasm.wasm" RICEMATH_CGT_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
echo "Excel Node tests seconds: $((SECONDS - excel_start))"
step "Excel: add-in build"
excel_start=$SECONDS
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs build target/excel/dist
else echo "excel/tools/addin.mjs is not present: step not needed"; fi
echo "Excel build seconds: $((SECONDS - excel_start))"

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
# Keep the GCC runtime in both artifacts so loading needs only Windows DLLs.
XLL_FLAGS="-std=c11 -O2 -static-libgcc -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
xll_start=$SECONDS
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-cgt-capi
echo "XLL static seconds: $((SECONDS - xll_start))"
step "XLL: cross build with -Werror"
xll_start=$SECONDS
mkdir -p target/xll
native_report=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-cgt-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1)
NATIVE=$(sed -n 's/.*native-static-libs: //p' <<< "$native_report" | tail -1)
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_LIB="target/$XLL_TARGET/release/libricemath_cgt_capi.a"
"$XLL_CC" $XLL_FLAGS -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_cgt.xll
"$XLL_CC" $XLL_FLAGS -Wl,--export-all-symbols excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
echo "XLL cross build seconds: $((SECONDS - xll_start))"
step "XLL: clang-tidy and cppcheck"
xll_start=$SECONDS
XLL_SYSTEM=$("$XLL_CC" -print-sysroot)
if [ -z "$XLL_SYSTEM" ]; then XLL_SYSTEM="/usr/x86_64-w64-mingw32"; fi
XLL_SYSTEM="$XLL_SYSTEM/include"
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -isystem "$XLL_SYSTEM" -Icapi/include -Iexcel-xll/src
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
echo "XLL lint seconds: $((SECONDS - xll_start))"
step "XLL: UDF harness under wine"
xll_start=$SECONDS
cargo run --offline --locked $J --quiet -p ricemath-cgt-wasm --example fixture_results > target/xll/fixture_results.tsv
# wineserver creates its socket directory under XDG_RUNTIME_DIR. /run/user can
# reject that mkdir, so keep the directory inside the build tree.
XLL_RUNTIME="$PWD/target/xll/runtime"
(umask 077 && mkdir -p "$XLL_RUNTIME")
# LoadLibraryW takes a Windows path; resolve it explicitly through Wine's Z: drive.
XLL_DLL="Z:${PWD//\//\\}\\target\\xll\\ricemath_cgt.xll"
WINEPREFIX="$PWD/target/xll/wine" XDG_RUNTIME_DIR="$XLL_RUNTIME" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe "$XLL_DLL" target/xll/fixture_results.tsv tests/fixtures
echo "XLL harness seconds: $((SECONDS - xll_start))"

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi

step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi

step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi

step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done

step "User pages: plain words, footer and banned text"
python3 tools/check_pages.py --self-test
python3 tools/check_pages.py

step "Repository basics: files, versions, workflows, links, words, package"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

printf '\nGATE GREEN\n'
