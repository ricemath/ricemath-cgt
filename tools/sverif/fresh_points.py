"""Fresh oracle points for the SVERIF check (rows not in tests/fixtures/exact.tsv).

Usage: python3 tools/sverif/fresh_points.py [--upstream-src PATH] [--out FILE] [--check]

The crate is exact integer arithmetic, so a point is an integer input and the oracle value is an
exact text (integers print in full, which is more than 17 significant digits). Values come from
tools/oracle/formulas.py (route O). No value is typed here.
"""
import argparse
import importlib
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
f = importlib.import_module("formulas")
mp = importlib.import_module("mpmath")

DATE = "2026-12-06"
M64 = 2**64


class Draw:
    """A small seeded splitmix64 stream, so the draw is the same on every run."""

    def __init__(self, seed: int) -> None:
        """Start the stream at seed."""
        self.s = seed % M64

    def next64(self) -> int:
        """Return the next 64 bit word."""
        self.s = (self.s + 0x9E3779B97F4A7C15) % M64
        z = self.s
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) % M64
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) % M64
        return z ^ (z >> 31)

    def randrange(self, lo: int, hi: int | None = None) -> int:
        """Return an integer in [lo, hi), or in [0, lo) when hi is None."""
        if hi is None:
            lo, hi = 0, lo
        n = hi - lo
        wide = (self.next64() << 64) | self.next64()
        return lo + wide % n

    def choice(self, items: tuple) -> int:
        """Return one of the items."""
        return items[self.randrange(len(items))]


rng = Draw(20261206)


def fixture_args() -> set[tuple[str, str]]:
    """Return the (function, args) pairs that tests/fixtures/exact.tsv already holds."""
    seen = set()
    text = (ROOT / "tests" / "fixtures" / "exact.tsv").read_text()
    for line in text.splitlines():
        if line.startswith(("#", "function\t")):
            continue
        c = line.split("\t")
        if len(c) > 3:
            seen.add((c[0], c[2]))
    return seen


def u64_inputs() -> list[int]:
    """Draw inputs in the main range, near the range ends and on each side of a regime."""
    pts = [rng.randrange(2, 2**16), rng.randrange(2**16 + 1, 2**32 - 1)]
    pts += [2**16 + 1, 2**32 - 2, 2**32 + 1, rng.randrange(2**32 + 2, M64 - 2), M64 - 2]
    return pts


def wy_ks() -> list[int]:
    """Draw Wythoff indices in the main range and around the last pair that fits in u64."""
    start = int(M64 / 2.618033988749895)
    window = range(start - 4000, start + 4000)
    kmax = max(k for k in window if f.wythoff_pair_or_none(k) is not None)
    return [rng.randrange(2, 10**4), rng.randrange(10**6 + 1, 10**12), kmax, kmax - 1, kmax + 1]


def pair_text(k: int) -> str:
    """Return the oracle text of the Wythoff pair of index k."""
    p = f.wythoff_pair_or_none(k)
    return "error:NoValue" if p is None else "{};{}".format(*p)


def add(out: list[tuple[str, str, str, str]], fn: str, args: tuple, o: object) -> None:
    """Append one row (function, args, oracle value, no upstream value)."""
    out.append((fn, ";".join(str(a) for a in args), str(o), "-"))


def rows() -> list[tuple[str, str, str, str]]:
    """Build every candidate row."""
    out: list[tuple[str, str, str, str]] = []
    for a in u64_inputs():
        b = rng.randrange(2, M64)
        add(out, "nim_product", (a, b), f.nim_mul_o(a, b))
        add(out, "nim_square", (a,), f.nim_mul_o(a, a))
        add(out, "nim_power", (a, b), f.nim_pow_o(a, b))
        add(out, "nim_inverse", (a,), f.nim_inv_o(a))
        add(out, "nim_sqrt", (a,), f.nim_sqrt_o(a))
        add(out, "nim_trace", (a,), f.nim_trace_o(a))
        add(out, "nim_order", (a,), f.nim_order_o(a))
    for k in wy_ks():
        add(out, "wythoff_pair", (k,), pair_text(k))
    for _ in range(5):
        a, b = rng.randrange(1, 10**6), rng.randrange(1, 10**6)
        add(out, "is_wythoff_p_position", (a, b), str(f.is_wythoff_p_o(a, b)).lower())
        w = f.wythoff_winning_move_o(a, b)
        add(out, "wythoff_winning_move", (a, b), "none" if w is None else "{};{}".format(*w))
    a, b = f.wythoff_pair_o(rng.randrange(3, 10**5))
    add(out, "is_wythoff_p_position", (a, b), "true")
    add(out, "is_wythoff_p_position", (a, b + 1), str(f.is_wythoff_p_o(a, b + 1)).lower())
    for _ in range(5):
        h = [rng.randrange(0, 2 ** rng.choice((4, 20, 63))) for _ in range(rng.randrange(3, 9))]
        w = f.nim_winning_move_o(tuple(h))
        text = "none" if w is None else "{};{}".format(*w)
        add(out, "nim_winning_move", (",".join(map(str, h)),), text)
    return out


def main() -> None:
    """Write or verify the tsv file."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src")
    ap.add_argument("--out", default=str(ROOT / "tests/sverif/generated/fresh_points.tsv"))
    ap.add_argument("--check", action="store_true")
    ns = ap.parse_args()
    upstream = "none"
    if ns.upstream_src:
        upstream = pathlib.Path(ns.upstream_src).name  # route X: the code is named, no call is made
    seen = fixture_args()
    kept = [r for r in rows() if (r[0], r[1]) not in seen]
    if ns.check:
        saved = [tuple(line.split("\t")) for line in pathlib.Path(ns.out).read_text().splitlines()
                 if not line.startswith("#")]
        if saved != sorted(set(kept)):
            message = "fresh oracle rows differ"
            raise SystemExit(message)
        count = 0
        with mp.workdps(60):
            for fn, args, oracle, _ in kept:
                if fn != "wythoff_pair":
                    continue
                k = int(args)
                a = int(mp.floor(k * (1 + mp.sqrt(5)) / 2))
                b = a + k
                expected = "error:NoValue" if b >= M64 else f"{a};{b}"
                if expected != oracle:
                    message = "mpmath Wythoff comparison differs"
                    raise SystemExit(message)
                count += 1
        print(f"{len(kept)} fresh rows match; {count} mpmath checks at 60 digits")
        return
    head = f"# generator: tools/sverif/fresh_points.py {DATE} mpmath {mp.__version__}"
    lines = [
        f"{head} upstream {upstream}",
        "# columns: function, args (; between, list with ,), oracle (exact text), upstream or -",
        "# oracle: tools/oracle/formulas.py route O; error:NoValue where the pair leaves u64",
    ]
    lines += ["\t".join(r) for r in sorted(set(kept))]
    pathlib.Path(ns.out).parent.mkdir(parents=True, exist_ok=True)
    pathlib.Path(ns.out).write_text("\n".join(lines) + "\n")
    print(len(kept), "rows")


if __name__ == "__main__":
    main()
