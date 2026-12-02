"""Write tests/data/nim_variants.tsv: staircase nim and Lasker's nim.

Run from the repository root:

    nice -n 10 python3 -I tools/oracle/gen_nim_variants.py --date YYYY-MM-DD

Route O is the rule set. Route X is a brute force over positions (labels P and N, and the
Lasker mex table to 1000). The run stops (exit 1) when route O differs from route X.
"""

import argparse
import functools
import operator
import pathlib
import platform
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
OUT = ROOT / "tests" / "data" / "nim_variants.tsv"
VERSION = "1.0"
U64 = (1 << 64) - 1
STAIR_STEPS, STAIR_COINS = 4, 6
LASKER_HEAPS, LASKER_TOKENS = 3, 12
MEX_LIMIT = 1000
STAIR_FIXED = [
    ("empty", []),
    ("zero", [0, 0, 0]),
    ("single", [5]),
    ("p1", [3, 0, 3]),
    ("p2", [1, 4, 1, 2]),
    ("n1", [2, 0, 1]),
    ("n2", [0, 3, 0]),
    ("n3", [1, 2, 3, 4]),
    ("n4", [0, 6, 5, 1]),
    ("n5", [6, 1, 0, 6]),
    ("big_p", [U64, 0, U64]),
    ("big_n", [U64, 7, 1]),
    ("big_odd", [0, U64, 0]),
    ("big_mix", [U64 - 1, U64, 2**63, 5]),
]
LASKER_FIXED = [
    ("empty", []),
    ("zero", [0, 0]),
    ("p1", [1, 1]),
    ("n4", [4, 3]),
    ("p3", [5, 5]),
    ("n1", [1]),
    ("n2", [3, 4, 5]),
    ("n3", [7, 8, 1]),
    ("big_p", [U64, U64]),
    ("big_n", [U64, 1]),
    ("big_mix", [U64 - 3, U64 - 4, 12]),
]


def fail(message: str) -> None:
    """Stop the run with a message."""
    sys.exit(message)


def nim_sum(values: list[int]) -> int:
    """Return the xor of the values."""
    return functools.reduce(operator.xor, values, 0)


# Route O: the rules.
def stair_move(coins: list[int]) -> tuple[int, int] | None:
    """Return the first (index, coins moved) that makes the even-index nim sum 0."""
    s = nim_sum(coins[::2])
    for i, c in enumerate(coins):
        prev = coins[i - 1] if i % 2 else c
        t = prev ^ s
        if i % 2 == 0 and t < c:
            return (i, c - t)
        if i % 2 == 1 and prev < t <= prev + c:
            return (i, t - prev)
    return None


def lasker_g(n: int) -> int:
    """Return the closed form (period 4) that the mex table confirms."""
    if n % 4 == 3:
        return n + 1
    if n % 4 == 0 and n > 0:
        return n - 1
    return n


def lasker_p(heaps: list[int]) -> bool:
    """Return whether the nim sum of the Grundy values is 0."""
    return nim_sum([lasker_g(h) for h in heaps]) == 0


# Route X: brute force.
def stair_apply(coins: tuple[int, ...], i: int, c: int) -> tuple[int, ...]:
    """Return the position after a move of c coins from index i."""
    new = list(coins)
    new[i] -= c
    if i > 0:
        new[i - 1] += c
    return tuple(new)


@functools.cache
def stair_is_p(coins: tuple[int, ...]) -> bool:
    """Return whether the staircase position is a P-position, by brute force."""
    return not any(
        stair_is_p(stair_apply(coins, i, c))
        for i, have in enumerate(coins)
        for c in range(1, have + 1)
    )


def mex(values: set[int]) -> int:
    """Return the least non-negative integer that is not in the set."""
    m = 0
    while m in values:
        m += 1
    return m


def mex_table(limit: int) -> list[int]:
    """Return the Grundy values of Lasker heaps 0 to limit, by brute force."""
    g = [0]
    for n in range(1, limit + 1):
        reach = {g[a] for a in range(n)}
        reach |= {g[a] ^ g[n - a] for a in range(1, n)}
        g.append(mex(reach))
    return g


@functools.cache
def lasker_is_p(heaps: tuple[int, ...]) -> bool:
    """Return whether the Lasker position is a P-position, by brute force."""
    for i, h in enumerate(heaps):
        rest = heaps[:i] + heaps[i + 1 :]
        options = [tuple(sorted((*rest, a))) for a in range(h)]
        options += [tuple(sorted((*rest, a, h - a))) for a in range(1, h)]
        if any(lasker_is_p(o) for o in options):
            return False
    return True


class Rng:
    """A seeded linear congruential generator (the rows must repeat)."""

    def __init__(self, seed: int) -> None:
        """Start from the seed."""
        self.state = seed

    def below(self, bound: int) -> int:
        """Return a value in 0 to bound inclusive."""
        self.state = (self.state * 6364136223846793005 + 1442695040888963407) % (1 << 64)
        return (self.state >> 11) % (bound + 1)


def fmt_list(values: list[int]) -> str:
    """Return the args field of a list."""
    return ",".join(map(str, values)) if values else "empty"


def stair_row(case: str, coins: list[int]) -> tuple[list[str], int]:
    """Return a staircase row and its number of route X checks."""
    move = stair_move(coins)
    x = "-"
    checks = 0
    if len(coins) <= STAIR_STEPS and max(coins, default=0) <= STAIR_COINS:
        x = "P" if stair_is_p(tuple(coins)) else "N"
        if (move is None) != (x == "P"):
            fail(f"staircase P/N differs for {coins}")
        checks += 1
        if move is not None:
            if not stair_is_p(stair_apply(tuple(coins), *move)):
                fail(f"staircase move does not reach P for {coins}")
            checks += 1
    o = "none" if move is None else f"{move[0]};{move[1]}"
    return ["staircase_nim_winning_move", case, fmt_list(coins), "-", o, x], checks


def lasker_row(case: str, heaps: list[int], table: list[int]) -> tuple[list[str], int]:
    """Return a Lasker P-position row and its number of route X checks."""
    p = lasker_p(heaps)
    x = "-"
    checks = 0
    if len(heaps) <= LASKER_HEAPS and max(heaps, default=0) <= LASKER_TOKENS:
        x = "P" if lasker_is_p(tuple(sorted(heaps))) else "N"
        if (x == "P") != p:
            fail(f"Lasker P/N differs for {heaps}")
        checks += 1
    if max(heaps, default=0) <= MEX_LIMIT:
        if (nim_sum([table[h] for h in heaps]) == 0) != p:
            fail(f"Lasker P differs from the mex table for {heaps}")
        checks += 1
    return ["lasker_nim_is_p_position", case, fmt_list(heaps), "-", str(p).lower(), x], checks


def grundy_row(n: int, table: list[int]) -> list[str]:
    """Return a Lasker Grundy row."""
    x = str(table[n]) if n <= MEX_LIMIT else "-"
    if x not in ("-", str(lasker_g(n))):
        fail(f"Lasker Grundy differs at {n}")
    return ["lasker_nim_grundy", f"n{n}", str(n), "-", str(lasker_g(n)), x]


def random_lists(rng: Rng, count: int, longest: int, top: int) -> list[list[int]]:
    """Return seeded random lists of 1 to longest values in 0 to top."""
    return [[rng.below(top) for _ in range(1 + rng.below(longest - 1))] for _ in range(count)]


def build(date: str) -> list[str]:
    """Return the lines of the file; stop when route O and route X differ."""
    rng = Rng(20261201)
    table = mex_table(MEX_LIMIT)
    for n, g in enumerate(table):
        if lasker_g(n) != g:
            fail(f"Lasker closed form differs from the mex table at {n}")
    stairs = list(STAIR_FIXED)
    stairs += [(f"small{k}", v) for k, v in enumerate(random_lists(rng, 8, STAIR_STEPS, 6))]
    stairs += [(f"rand{k}", v) for k, v in enumerate(random_lists(rng, 5, 6, U64))]
    laskers = list(LASKER_FIXED)
    laskers += [(f"small{k}", v) for k, v in enumerate(random_lists(rng, 6, 3, 12))]
    laskers += [(f"rand{k}", v) for k, v in enumerate(random_lists(rng, 4, 5, U64))]
    made = [stair_row(c, v) for c, v in stairs] + [lasker_row(c, v, table) for c, v in laskers]
    rows = [r for r, _ in made]
    rows += [grundy_row(n, table) for n in [*range(41), 999, 1000, *range(U64 - 4, U64)]]
    checks = sum(c for _, c in made) + sum(1 for r in rows if r[0] == "lasker_nim_grundy")
    header = [
        (
            f"# generator: tools/oracle/gen_nim_variants.py {VERSION}; "
            f"python {platform.python_version()}; date {date}"
        ),
        f"# file: staircase nim and Lasker's nim; {len(rows)} rows",
        "# args: the arguments ('empty': no value; lists with ','); same fields as exact.tsv",
        (
            "# error: '-' (a value); o: the route O output ('none' for no move; a staircase "
            "move is index;coins moved; booleans true or false)"
        ),
        (
            "# route O check: o equals the route X result in every row where x is not '-' "
            f"({checks} checks; x is P or N for positions, the mex value for Grundy rows)"
        ),
        "function\tcase\targs\terror\to\tx",
    ]
    return [*header, *("\t".join(r) for r in rows)]


def main() -> None:
    """Write the file."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join(build(args.date)) + "\n")


if __name__ == "__main__":
    main()
