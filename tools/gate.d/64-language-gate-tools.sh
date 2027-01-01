# Check: the Kotlin, PHP, Swift and Visual Basic gate scripts stop with status 1 and name their tool
# when the tool is missing, and no gate script prints a skipped check.
bin="target/language-gate-tools/bin"
mkdir -p "$bin"
for prog in bash dirname readlink; do
    ln -sf "$(command -v "$prog")" "$bin/$prog"
done
root="$PWD"
only_tools="$root/$bin"
fail=0
for pair in kotlin:kotlinc php:php swift:swift vb:dotnet; do
    dir=${pair%%:*}
    tool=${pair#*:}
    status=0
    out=$(PATH="$only_tools" bash "$root/$dir/gate.sh" 2>&1) || status=$?
    if [ "$status" -ne 1 ]; then
        echo "language gate tools: $dir/gate.sh ends with status $status when $tool is missing, not 1" >&2
        fail=1
        continue
    fi
    if ! printf '%s\n' "$out" | grep -qxF "MISSING TOOL: $tool"; then
        echo "language gate tools: $dir/gate.sh does not print MISSING TOOL: $tool" >&2
        fail=1
    fi
done
for file in kotlin/gate.sh php/gate.sh swift/gate.sh vb/gate.sh; do
    if grep -q 'S[K]IPPED' "$root/$file"; then
        echo "language gate tools: $file has a skipped-check line again" >&2
        fail=1
    fi
done
if [ "$fail" -ne 0 ]; then
    exit 1
fi
echo "language gate tools: four gate scripts stop with MISSING TOOL and print no skipped check"
