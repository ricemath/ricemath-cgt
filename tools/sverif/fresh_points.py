"""Fresh oracle points for the SVERIF check (rows not in tests/fixtures/exact.tsv).

Usage: python3 tools/sverif/fresh_points.py [--upstream-src PATH] [--out FILE]

The crate is exact integer arithmetic, so a point is an integer input and the oracle value is an
exact text (integers print in full, which is more than 17 significant digits). Values come from
tools/oracle/formulas.py (route O). No value is typed here.
"""
import argparse
import importlib
import pathlib
import random
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
f = importlib.import_module("formulas")
mp = importlib.import_module("mpmath")

DATE = "2026-12-06"
M64 = 2**64
rng = random.Random(20261206)


def fixture_args():
    seen = set()
    text = (ROOT / "tests" / "fixtures" / "exact.tsv").read_text()
    for line in text.splitlines():
        if line.startswith(("#", "function\t")):
            continue
        c = line.split("\t")
        if len(c) > 3:
            seen.add((c[0], c[2]))
    return seen


def u64_inputs():
    """Inside the main range, near the range ends and on each side of a field regime (2^16, 2^32)."""
    pts = [rng.randrange(2, 2**16), rng.randrange(2**16 + 1, 2**32 - 1)]
    pts += [2**16 + 1, 2**32 - 2, 2**32 + 1, rng.randrange(2**32 + 2, M64 - 2), M64 - 2]
    return pts


def wy_ks():
    start = int(M64 / 2.618033988749895)
    kmax = max(k for k in range(start - 4000, start + 4000) if f.wythoff_pair_or_none(k) is not None)
    return [rng.randrange(2, 10**4), rng.randrange(10**6 + 1, 10**12), kmax, kmax - 1, kmax + 1]


def pair_text(k):
    p = f.wythoff_pair_or_none(k)
    return "error:NoValue" if p is None else "{};{}".format(*p)


def rows():
    out = []

    def add(fn, args, o):
        out.append((fn, ";".join(str(a) for a in args), str(o), "-"))

    for a in u64_inputs():
        b = rng.randrange(2, M64)
        add("nim_product", (a, b), f.nim_mul_o(a, b))
        add("nim_square", (a,), f.nim_mul_o(a, a))
        add("nim_power", (a, b), f.nim_pow_o(a, b))
        add("nim_inverse", (a,), f.nim_inv_o(a))
        add("nim_sqrt", (a,), f.nim_sqrt_o(a))
        add("nim_trace", (a,), f.nim_trace_o(a))
        add("nim_order", (a,), f.nim_order_o(a))
    for k in wy_ks():
        add("wythoff_pair", (k,), pair_text(k))
    for _ in range(5):
        a, b = rng.randrange(1, 10**6), rng.randrange(1, 10**6)
        add("is_wythoff_p_position", (a, b), str(f.is_wythoff_p_o(a, b)).lower())
        w = f.wythoff_winning_move_o(a, b)
        add("wythoff_winning_move", (a, b), "none" if w is None else "{};{}".format(*w))
    a, b = f.wythoff_pair_o(rng.randrange(3, 10**5))
    add("is_wythoff_p_position", (a, b), "true")
    add("is_wythoff_p_position", (a, b + 1), str(f.is_wythoff_p_o(a, b + 1)).lower())
    for _ in range(5):
        h = [rng.randrange(0, 2 ** rng.choice((4, 20, 63))) for _ in range(rng.randrange(3, 9))]
        w = f.nim_winning_move_o(tuple(h))
        add("nim_winning_move", (",".join(map(str, h)),), "none" if w is None else "{};{}".format(*w))
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src")
    ap.add_argument("--out", default=str(ROOT / "tests/sverif/generated/fresh_points.tsv"))
    ns = ap.parse_args()
    upstream = "none"
    if ns.upstream_src:
        upstream = pathlib.Path(ns.upstream_src).name  # route X: the code is named, no call is made
    seen = fixture_args()
    kept = [r for r in rows() if (r[0], r[1]) not in seen]
    lines = [
        f"# generator: tools/sverif/fresh_points.py {DATE} mpmath {mp.__version__} upstream {upstream}",
        "# columns: function, args (; between, list with ,), oracle (exact text), upstream or -",
        "# oracle: tools/oracle/formulas.py route O; error:NoValue where the pair leaves u64",
    ]
    lines += ["\t".join(r) for r in sorted(set(kept))]
    pathlib.Path(ns.out).write_text("\n".join(lines) + "\n")
    print(len(kept), "rows")


if __name__ == "__main__":
    main()
