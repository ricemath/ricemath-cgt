"""Write tests/data/nim_variants.tsv: staircase nim and Lasker's nim.

Run from the repository root:

    nice -n 10 python3 -I tools/oracle/gen_nim_variants.py --date YYYY-MM-DD

Route O is the rule set. Route X is a brute force over positions (labels P and N, and the
Lasker mex table to 1000). The run stops (exit 1) when route O differs from route X.
"""

import argparse
import pathlib
import platform
import random
import sys
from functools import cache

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
OUT = ROOT / "tests" / "data" / "nim_variants.tsv"
VERSION = "1.0"
U64 = (1 << 64) - 1
STAIR_STEPS, STAIR_COINS = 4, 6
LASKER_HEAPS, LASKER_TOKENS = 3, 12
MEX_LIMIT = 1000


# Route O: the rules.
def stair_move(coins: list[int]) -> tuple[int, int] | None:
    """First (index, coins moved) that leaves the nim sum of even indexes at 0."""
    s = 0
    for c in coins[::2]:
        s ^= c
    if s == 0:
        return None
    for i, c in enumerate(coins):
        if i % 2 == 0:
            t = c ^ s
            if t < c:
                return (i, c - t)
        else:
            prev = coins[i - 1]
            t = prev ^ s
            if prev < t <= prev + c:
                return (i, t - prev)
    return None


def lasker_g(n: int) -> int:
    """Closed form, period 4, confirmed by the mex table."""
    if n % 4 == 3:
        return n + 1
    if n % 4 == 0 and n > 0:
        return n - 1
    return n


def lasker_p(heaps: list[int]) -> bool:
    s = 0
    for h in heaps:
        s ^= lasker_g(h)
    return s == 0


# Route X: brute force.
def stair_apply(coins: tuple[int, ...], i: int, c: int) -> tuple[int, ...]:
    new = list(coins)
    new[i] -= c
    if i > 0:
        new[i - 1] += c
    return tuple(new)


@cache
def stair_is_p(coins: tuple[int, ...]) -> bool:
    for i, have in enumerate(coins):
        for c in range(1, have + 1):
            if stair_is_p(stair_apply(coins, i, c)):
                return False
    return True


def mex(values: set[int]) -> int:
    m = 0
    while m in values:
        m += 1
    return m


def mex_table(limit: int) -> list[int]:
    g = [0]
    for n in range(1, limit + 1):
        reach = {g[a] for a in range(n)}
        reach |= {g[a] ^ g[n - a] for a in range(1, n)}
        g.append(mex(reach))
    return g


@cache
def lasker_is_p(heaps: tuple[int, ...]) -> bool:
    for i, h in enumerate(heaps):
        rest = heaps[:i] + heaps[i + 1 :]
        options = [tuple(sorted((*rest, a))) for a in range(h)]
        options += [tuple(sorted((*rest, a, h - a))) for a in range(1, h)]
        if any(lasker_is_p(o) for o in options):
            return False
    return True


def fmt_list(values: list[int]) -> str:
    return ",".join(map(str, values)) if values else "empty"


def build(date: str) -> list[str]:
    rng = random.Random(20261201)
    table = mex_table(MEX_LIMIT)
    for n, g in enumerate(table):
        if lasker_g(n) != g:
            sys.exit(f"Lasker closed form differs from the mex table at {n}")
    rows: list[list[str]] = []
    checks = 0

    def stair(case: str, coins: list[int]) -> None:
        nonlocal checks
        move = stair_move(coins)
        x = "-"
        if len(coins) <= STAIR_STEPS and all(c <= STAIR_COINS for c in coins):
            x = "P" if stair_is_p(tuple(coins)) else "N"
            if (move is None) != (x == "P"):
                sys.exit(f"staircase P/N differs for {coins}")
            checks += 1
        if move is not None:
            i, c = move
            if len(coins) <= STAIR_STEPS and all(v <= STAIR_COINS for v in coins):
                if not stair_is_p(stair_apply(tuple(coins), i, c)):
                    sys.exit(f"staircase move does not reach P for {coins}")
                checks += 1
        o = "none" if move is None else f"{move[0]};{move[1]}"
        rows.append(["staircase_nim_winning_move", case, fmt_list(coins), "-", o, x])

    def lasker_pos(case: str, heaps: list[int]) -> None:
        nonlocal checks
        p = lasker_p(heaps)
        x = "-"
        if len(heaps) <= LASKER_HEAPS and all(h <= LASKER_TOKENS for h in heaps):
            x = "P" if lasker_is_p(tuple(sorted(heaps))) else "N"
            if (x == "P") != p:
                sys.exit(f"Lasker P/N differs for {heaps}")
            checks += 1
        if all(h <= MEX_LIMIT for h in heaps):
            s = 0
            for h in heaps:
                s ^= table[h]
            if (s == 0) != p:
                sys.exit(f"Lasker P differs from the mex table for {heaps}")
            checks += 1
        rows.append(["lasker_nim_is_p_position", case, fmt_list(heaps), "-", str(p).lower(), x])

    stair("empty", [])
    stair("zero", [0, 0, 0])
    stair("single", [5])
    stair("p1", [3, 0, 3])
    stair("p2", [1, 4, 1, 2])
    stair("n1", [2, 0, 1])
    stair("n2", [0, 3, 0])
    stair("n3", [1, 2, 3, 4])
    stair("n4", [0, 6, 5, 1])
    stair("n5", [6, 1, 0, 6])
    stair("big_p", [U64, 0, U64])
    stair("big_n", [U64, 7, 1])
    stair("big_odd", [0, U64, 0])
    stair("big_mix", [U64 - 1, U64, 2**63, 5])
    for k in range(8):
        stair(f"small{k}", [rng.randint(0, STAIR_COINS) for _ in range(rng.randint(1, STAIR_STEPS))])
    for k in range(5):
        stair(f"rand{k}", [rng.randint(0, U64) for _ in range(rng.randint(1, 6))])

    lasker_pos("empty", [])
    lasker_pos("zero", [0, 0])
    lasker_pos("p1", [1, 1])
    lasker_pos("p2", [4, 3])
    lasker_pos("p3", [1, 2, 3][:0] + [5, 5])
    lasker_pos("n1", [1])
    lasker_pos("n2", [3, 4, 5])
    lasker_pos("n3", [7, 8, 1])
    lasker_pos("big_p", [U64, U64])
    lasker_pos("big_n", [U64, 1])
    lasker_pos("big_mix", [U64 - 3, U64 - 4, 12])
    for k in range(6):
        lasker_pos(f"small{k}", [rng.randint(0, LASKER_TOKENS) for _ in range(rng.randint(1, 3))])
    for k in range(4):
        lasker_pos(f"rand{k}", [rng.randint(0, U64) for _ in range(rng.randint(1, 5))])

    for n in [*range(41), 999, 1000, U64 - 4, U64 - 3, U64 - 2, U64 - 1]:
        rows.append(["lasker_nim_grundy", f"n{n}", str(n), "-", str(lasker_g(n)), str(table[n]) if n <= MEX_LIMIT else "-"])
    for r in rows:
        if r[0] == "lasker_nim_grundy" and r[5] not in ("-", r[4]):
            sys.exit(f"Lasker Grundy differs for {r[2]}")
        checks += r[0] == "lasker_nim_grundy" and r[5] != "-"

    header = [
        f"# generator: tools/oracle/gen_nim_variants.py {VERSION}; python {platform.python_version()}; date {date}",
        f"# file: staircase nim and Lasker's nim; {len(rows)} rows",
        "# args: the arguments ('empty': no value; lists with ','); same fields as exact.tsv",
        "# error: '-' (a value); o: the route O output ('none' for no move; staircase move is index;coins moved; booleans true or false)",
        f"# route O check: o equals the route X result in every row where x is not '-' ({checks} checks; x is P or N for positions, the mex value for Grundy rows)",
        "\t".join(["function", "case", "args", "error", "o", "x"]),
    ]
    return [*header, *("\t".join(r) for r in rows)]


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join(build(args.date)) + "\n")


if __name__ == "__main__":
    main()
