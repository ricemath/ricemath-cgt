#!/bin/sh
# Test of tools/lint.sh in a temporary git repository with two language folders (go, wasm) and a small PATH of false linters.
set -eu
here=$(cd "$(dirname "$0")/.." && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fail() { echo "lint self-test: $1" >&2; exit 1; }

bin=$tmp/bin
mkdir "$bin"
for t in sh git sort cut grep mktemp rm dirname printf cat tee touch mkdir; do
    p=$(command -v "$t") || fail "base tool $t is missing"
    ln -s "$p" "$bin/$t"
done
# The linters are false: they exit 0, except the one named in FAKE_FAIL.
for t in gofmt node tsc; do printf '#!/bin/sh\nexit 0\n' >"$bin/$t"; chmod +x "$bin/$t"; done
for t in go golangci-lint; do
    printf '#!/bin/sh\n[ "${FAKE_FAIL-}" = go ] && { echo "finding"; exit 1; }\nexit 0\n' >"$bin/$t"
    chmod +x "$bin/$t"
done

repo=$tmp/repo
mkdir -p "$repo/tools" "$repo/go" "$repo/wasm"
cp "$here/tools/lint.sh" "$repo/tools/lint.sh"
echo 'package x' >"$repo/go/a.go"
echo 'x' >"$repo/wasm/a.js"
(
    cd "$repo"
    git init -q .
    git add -A
    git -c user.name=t -c user.email=t@example.invalid commit -q -m base
    git update-ref refs/remotes/origin/main HEAD
)

run() { (cd "$repo" && env HOME="$tmp/home" PATH="$bin" "$@" sh tools/lint.sh) 2>&1; }

out=$(run FAKE_FAIL=) || fail "a clean branch must exit 0"
case $out in *"is done"*) fail "a clean branch must name no language: $out" ;; esac

echo 'y' >"$repo/wasm/new.js"
out=$(run FAKE_FAIL=) || fail "wasm change must exit 0"
case $out in *"lint: wasm is done"*) ;; *) fail "wasm must be linted: $out" ;; esac
case $out in *"lint: go "*) fail "go must not be linted: $out" ;; esac
rm "$repo/wasm/new.js"

echo 'z' >"$repo/go/new.go"
rc=0
out=$(run FAKE_FAIL=go) || rc=$?
[ "$rc" -eq 1 ] || fail "a finding must exit 1, got $rc"
case $out in *"lint: go has findings"*) ;; *) fail "the finding must name go: $out" ;; esac

# A tool that is not installed is an error.
rm "$bin/golangci-lint"
rc=0
out=$(run FAKE_FAIL=) || rc=$?
[ "$rc" -eq 1 ] || fail "a missing tool must exit 1, got $rc"
case $out in *"lint: go has findings"*) ;; *) fail "the missing tool must name go: $out" ;; esac
echo "lint self-test: ok"
