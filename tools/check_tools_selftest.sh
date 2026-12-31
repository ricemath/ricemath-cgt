#!/bin/bash
# Test of check_tools in tools/gate.sh: with a PATH that lacks tools, it fails and names each of them.
set -u
here=$(cd "$(dirname "$0")/.." && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fail() { echo "check_tools self-test: $1" >&2; exit 1; }
for t in bash sh; do ln -s "$(command -v "$t")" "$tmp/$t"; done
printf '#!/bin/sh\nexit 0\n' >"$tmp/present"
chmod +x "$tmp/present"
fn=$(sed -n '/^check_tools() {/,/^}/p' "$here/tools/gate.sh")
[ -n "$fn" ] || fail "check_tools is not in tools/gate.sh"
rc=0
out=$(PATH=$tmp /bin/bash -c "$fn"$'\n''check_tools present absent-one absent-two' 2>&1) || rc=$?
[ "$rc" -eq 1 ] || fail "exit code $rc, want 1"
case $out in *"MISSING TOOL: absent-one"*"MISSING TOOL: absent-two"*) ;; *) fail "missing tools not named: $out" ;; esac
case $out in *"MISSING TOOL: present"*) fail "present tool named as missing" ;; esac
PATH=$tmp /bin/bash -c "$fn"$'\n''check_tools present' || fail "failed with all tools present"
echo "check_tools self-test: ok"
