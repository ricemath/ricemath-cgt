"""Generate exact hexadecimal game rows using independent DP and position search."""

import argparse
import functools
import itertools
import pathlib
import platform
import sys

CODES = ["0.77", "0.07", "4.0", "0.f", "0.8", "0.b", "4.77", "8.0", "c.1",
         "c.0", "0.a", "0.c", "0.d", "0.e", "0." + "1" * 32]
BAD = ["077", "0.g", "1.1", "0.10", "0." + "1" * 33, "0.", "0.0", "4.00"]
OUT = pathlib.Path(__file__).resolve().parents[2] / "tests/data/hex_games.tsv"


def table(code: str, length: int) -> list[int] | None:
    """Route O: validate the code and compute the single-heap mex DP."""
    initial, point, text = code.partition(".")
    if (not point or initial not in {"0", "4", "8", "c"} or not 1 <= len(text) <= 32
            or any(d not in "0123456789abcdef" for d in text)
            or (text.endswith("0") and not (text == "0" and initial != "0"))):
        return None
    digits = [int(initial, 16), *(int(d, 16) for d in text)]
    values = []
    for n in range(length):
        reach = set()
        for j, digit in enumerate(digits[:n + 1]):
            remaining = n - j
            if digit & 1 and remaining == 0:
                reach.add(0)
            if digit & 2 and remaining:
                reach.add(values[remaining])
            if digit & 4:
                reach.update(values[a] ^ values[remaining - a]
                             for a in range(1, remaining // 2 + 1))
            if digit & 8:
                reach.update(values[a] ^ values[b] ^ values[remaining - a - b]
                             for a in range(1, remaining // 3 + 1)
                             for b in range(a, (remaining - a) // 2 + 1))
        value = 0
        while value in reach:
            value += 1
        values.append(value)
    return values


def search(code: str) -> list[int]:
    """Route X: recurse on sorted heap tuples, with no single-heap xor rule."""
    rules = tuple(int(d, 16) for d in code.replace(".", ""))

    @functools.cache
    def grundy(heaps: tuple[int, ...]) -> int:
        reachable = set()
        for i, heap in enumerate(heaps):
            rest = heaps[:i] + heaps[i + 1:]
            for taken in range(min(heap + 1, len(rules))):
                remaining = heap - taken
                for count in range(4):
                    if not rules[taken] & (1 << count):
                        continue
                    if count == 0:
                        if remaining == 0:
                            reachable.add(grundy(rest))
                        continue
                    for cuts in itertools.combinations(range(1, remaining), count - 1):
                        bounds = (0, *cuts, remaining)
                        parts = tuple(b - a for a, b in itertools.pairwise(bounds))
                        if min(parts) > 0:
                            reachable.add(grundy(tuple(sorted(rest + parts))))
        answer = 0
        while answer in reachable:
            answer += 1
        return answer

    return [grundy(()) if n == 0 else grundy((n,)) for n in range(15)]


def fmt(values: list[int]) -> str:
    """Format a list using the exact.tsv convention."""
    return ",".join(map(str, values)) if values else "empty"


def main() -> None:
    """Check both routes and write deterministic rows with provenance headers."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    rows = []
    for i, code in enumerate(CODES):
        independent = search(code)
        if table(code, 15) != independent:
            sys.exit(f"route O/X mismatch: {code}")
        for length in [0, 15, 120]:
            values = table(code, length)
            if values is None:
                sys.exit(f"unexpected invalid code: {code}")
            x = fmt(independent[:length]) if length <= 15 else "-"
            rows.append(["hex_grundy", f"c{i}n{length}", f"{code};{length}", "-", fmt(values), x])
    for i, code in enumerate(BAD):
        if table(code, 5) is not None:
            sys.exit(f"unexpected valid code: {code}")
        rows.append(["hex_grundy", f"bad{i}", f"{code};5", "InvalidInput:code", "-", "-"])
    header = [
        f"# generator: tools/oracle/gen_hex_games.py 1.0; python {platform.python_version()}; "
        f"date {args.date}; mpmath not used",
        f"# file: hexadecimal games; {len(rows)} rows; exact integer fields",
        "# args: code;out length; lists comma-separated ('empty' for no values)",
        "# error: '-' or InvalidInput:code; o: route O DP; x: independent position search",
        "# route X checks every code for n = 0..14; '-' means no full-length X column",
        "function\tcase\targs\terror\to\tx",
    ]
    OUT.write_text("\n".join([*header, *("\t".join(row) for row in rows)]) + "\n")


if __name__ == "__main__":
    main()
