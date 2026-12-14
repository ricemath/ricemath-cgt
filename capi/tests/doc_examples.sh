#!/usr/bin/env bash
# Run every function example of docs/c-api.md and compare its output with the text block after it.
# Use: capi/tests/doc_examples.sh <static library> (run from the repository root).
set -euo pipefail
lib=${1:?path of libricemath_cgt_capi.a}
out=target/capi/doc_examples
mkdir -p "$out"
python3 -I -c '
import re, sys
out = sys.argv[1]
text = open("docs/c-api.md", encoding="utf-8").read()
head = text.partition("\n## Technical notes")[0]
fence = "`" * 3
pat = re.compile("^" + fence + "c\n(.*?)\n" + fence + "\n\n" + fence + "text\n(.*?)\n" + fence + "$", re.S | re.M)
pre = "#include <stdio.h>\n#include <stdint.h>\n#include <stddef.h>\n#include \"ricemath_cgt.h\"\nint main(void) {\n"
n = 0
for m in pat.finditer(head):
    n += 1
    body = m.group(1)
    src = body + "\n" if "int main(" in body else pre + body + "\nreturn 0;\n}\n"
    open(f"{out}/ex{n}.c", "w").write(src)
    open(f"{out}/ex{n}.expected", "w").write(m.group(2) + "\n")
assert n >= 25, f"only {n} examples found"
open(f"{out}/count", "w").write(str(n))
' "$out"
n=$(cat "$out/count")
for i in $(seq 1 "$n"); do
  cc -std=c99 -Wall -Wextra -pedantic -I capi/include "$out/ex$i.c" "$lib" -ldl -lpthread -lm -o "$out/ex$i"
  "$out/ex$i" > "$out/ex$i.actual"
  diff -u "$out/ex$i.expected" "$out/ex$i.actual" || { echo "example $i of docs/c-api.md differs"; exit 1; }
done
echo "docs/c-api.md: $n examples match"
