"""Make php/src/declarations.h from capi/include/ricemath_cgt.h.

Use: python3 -I tools/gen_php.py [--check]. Standard library only.
With --check the tool compares the file and exits 1 when it differs.
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi" / "include" / "ricemath_cgt.h"
OUTPUT = ROOT / "php" / "src" / "declarations.h"
NOTE = "/* Made by tools/gen_php.py from capi/include/ricemath_cgt.h. Do not edit. */\n"


def read_defines(text: str) -> dict[str, str]:
    """Return the integer value of each numeric macro."""
    found = {}
    for name, value in re.findall(r"^#define (\w+) \(\(\w+\)(\d+)\)$", text, re.MULTILINE):
        found[name] = value
    return found


def strip_text(text: str) -> str:
    """Return the text without comments and preprocessor lines."""
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)
    lines = [ln for ln in text.splitlines() if not ln.startswith("#")]
    lines = [ln for ln in lines if not ln.startswith(("extern ", "}"))or ln.startswith("}  ")]
    return "\n".join(lines)


def split_items(text: str) -> list[str]:
    """Split the cleaned text into typedefs and prototypes, each one time."""
    items = []
    for raw in re.findall(r"typedef struct .*?\}\s*\w+;|[^;{}]+\([^;{}]*\);", text, re.DOTALL):
        item = "\n".join(ln.rstrip() for ln in raw.strip().splitlines())
        if item not in items:
            items.append(item)
    return items


def make(header_text: str) -> str:
    """Return the text of declarations.h for the given header text."""
    defines = read_defines(header_text)
    body = "\n".join(split_items(strip_text(header_text))) + "\n"
    for name, value in defines.items():
        body = re.sub(rf"\b{name}\b", value, body)
    return NOTE + body


def main(argv: list[str]) -> int:
    """Write the file, or compare it with --check."""
    wanted = make(HEADER.read_text(encoding="utf-8"))
    if "--check" in argv:
        current = OUTPUT.read_text(encoding="utf-8") if OUTPUT.exists() else ""
        if current != wanted:
            message = "gen_php: php/src/declarations.h is out of date; run tools/gen_php.py"
            print(message)
            return 1
        print("gen_php: ok")
        return 0
    OUTPUT.write_text(wanted, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
