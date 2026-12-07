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

    def choice(self, items):  # noqa: ANN001, ANN201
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
    out += game_rows()
    return out


def lst(values: list) -> str:
    """Format a list of integers."""
    return ",".join(map(str, values))


def err(fn: object, *a: object) -> str:
    """Return error:InvalidInput when the oracle function raises InvalidInputError."""
    try:
        fn(*a)
    except f.InvalidInputError:
        return "error:InvalidInput"
    message = "oracle did not reject the input"
    raise SystemExit(message)


def rand_dyadic(r: Draw) -> f.Fraction:
    """Return a fresh dyadic m / 2^k with k up to 6."""
    k = r.randrange(0, 7)
    return f.Fraction(r.randrange(-3000, 3000), 2**k)


def game_rows() -> list[tuple[str, str, str, str]]:
    """Rows of D2.9 to D2.16, D4.9 and D4.14: misere/Moore, staircase/Lasker, subtraction, octal,
    hex, surreal and Hackenbush. A separate stream keeps the older rows unchanged."""
    r = Draw(20261207)
    nv = importlib.import_module("gen_nim_variants")
    hx = importlib.import_module("gen_hex_games")
    gg = importlib.import_module("gen_green_graph")
    out: list[tuple[str, str, str, str]] = []

    def heaps(maxlen: int, top: int) -> list[int]:
        return [r.randrange(0, top) for _ in range(r.randrange(1, maxlen))]

    for _ in range(12):
        h = heaps(8, r.choice((3, 9, 40, 2**20)))
        add(out, "misere_nim_is_p_position", (lst(h),), str(f.misere_p_o(h)).lower())
        k = r.randrange(1, 5)
        add(out, "moore_nim_is_p_position", (lst(h), k), str(f.moore_p_o(h, k)).lower())
    add(out, "misere_nim_is_p_position", ("1,1,1",), str(f.misere_p_o([1, 1, 1])).lower())
    add(out, "misere_nim_is_p_position", ("1,1",), str(f.misere_p_o([1, 1])).lower())
    add(out, "misere_nim_is_p_position", ("2,3,1",), str(f.misere_p_o([2, 3, 1])).lower())
    add(out, "moore_nim_is_p_position", ("3,5", 0), err(f.moore_p_o, [3, 5], 0))
    for _ in range(12):
        c = heaps(9, r.choice((4, 30, 500)))
        mv = nv.stair_move(c)
        add(out, "staircase_nim_winning_move", (lst(c),), "none" if mv is None else f"{mv[0]};{mv[1]}")
        h = heaps(6, r.choice((8, 1000, 2**40)))
        add(out, "lasker_nim_is_p_position", (lst(h),), str(nv.lasker_p(h)).lower())
        n = r.randrange(0, 2**r.choice((4, 30, 62)))
        add(out, "lasker_nim_grundy", (n,), nv.lasker_g(n))
    for _ in range(10):
        s = sorted({r.randrange(1, r.choice((6, 12, 20))) for _ in range(r.randrange(1, 5))})
        n = r.randrange(20, 90)
        g = f.subtraction_grundy_o(s, n)
        add(out, "subtraction_grundy", (lst(s), n), lst(g))
        seq = f.subtraction_grundy_o(s, 2000)
        pre, per = f.minimal_period(seq, max(s))
        if (pre, per) != f.subtraction_period_s(s):
            message = "subtraction period routes differ"
            raise SystemExit(message)
        add(out, "subtraction_period", (lst(s),), f"{pre};{per}")
    for _ in range(8):
        digits = "".join(str(r.randrange(0, 8)) for _ in range(r.randrange(2, 6)))
        code = "0." + digits.rstrip("0")
        if code == "0.":
            continue
        g = f.octal_grundy_o(code, 60)
        add(out, "octal_grundy", (code, 60), lst(g))
        p = f.octal_period_o(code, f.octal_grundy_o(code, 400))
        add(out, "octal_period", (code, 400), "none" if p is None else f"{p[0]};{p[1]}")
    for code in ("0.77", "0.137", "0.6", "0.35"):
        add(out, "octal_grundy", (code, 90), lst(f.octal_grundy_o(code, 90)))
        p = f.octal_period_o(code, f.octal_grundy_o(code, 500))
        add(out, "octal_period", (code, 500), "none" if p is None else f"{p[0]};{p[1]}")
    for code in ("0.8", "1.7", "0.70", "0.", "0.12345678901234567890123456789012345"):
        add(out, "octal_grundy", (code, 20), err(f.parse_octal, code))
    for a, b in ((20, 14), (7, 33), (12, 12), (25, 31)):
        for code in ("0.77", "0.137"):
            digits = tuple(f.parse_octal(code))
            add(out, "octal_sum_grundy", (code, f"{a},{b}"), f.octal_position_grundy_s(digits, (a, b)))
    for _ in range(6):
        code = r.choice(("0", "4")) + "." + "".join("0123456789abcdef"[r.randrange(0, 16)]
                                                        for _ in range(r.randrange(2, 5)))
        t = hx.table(code, 40)
        add(out, "hex_grundy", (code, 40), "error:InvalidInput" if t is None else lst(t))
    add(out, "hex_grundy", ("5.1", 10), "error:InvalidInput")
    add(out, "hex_grundy", ("4.07", 40), lst(hx.table("4.07", 40)))
    for _ in range(14):
        x = rand_dyadic(r)
        add(out, "birthday", (f.dy(x),), f.birthday_o(x))
        s = f.sign_expansion_o(x)
        if s:
            add(out, "sign_expansion", (f.dy(x), len(s) + 3), f"{len(s)};{s}")
            add(out, "sign_expansion", (f.dy(x), len(s) - 1), "error:InvalidInput")
        add(out, "from_sign_expansion", (s or "empty",), f.dy(f.from_sign_expansion_o(s)))
        lo_o, hi_o = f.canonical_options_o(x)
        add(out, "canonical_options", (f.dy(x),),
            ";".join("none" if v is None else f.dy(v) for v in (lo_o, hi_o)))
        a = rand_dyadic(r)
        b = a + f.Fraction(r.randrange(1, 400), 2**r.randrange(0, 7))
        add(out, "simplest_between", (f.dy(a), f.dy(b)), f.dy(f.simplest_between_o(a, b)))
        add(out, "simplest_between", ("none", f.dy(b)), f.dy(f.simplest_between_o(None, b)))
        add(out, "simplest_between", (f.dy(a), "none"), f.dy(f.simplest_between_o(a, None)))
    for _ in range(14):
        s = "".join(r.choice("BR") for _ in range(r.randrange(1, 14)))
        add(out, "blue_red_string_value", (s,), f.dy(f.blue_red_o(s)))
        if f.blue_red_s(s) != f.blue_red_o(s):
            message = "blue-red routes differ"
            raise SystemExit(message)
    for _ in range(8):
        a = "".join(r.choice("BR") for _ in range(r.randrange(1, 9)))
        b = "".join(r.choice("BR") for _ in range(r.randrange(1, 9)))
        add(out, "blue_red_sum", (f"{a},{b}",), f.dy(f.blue_red_o(a) + f.blue_red_o(b)))
    for _ in range(10):
        m = r.randrange(1, 10)
        par = [r.randrange(0, i) for i in range(1, m + 1)]
        v = f.green_tree_o(par)
        if f.green_tree_s(par) != v:
            message = "green tree routes differ"
            raise SystemExit(message)
        add(out, "green_tree_value", (lst(par),), v)
    for _ in range(10):
        nvx = r.randrange(3, 7)
        edges = tuple((r.randrange(0, nvx), r.randrange(0, nvx)) for _ in range(r.randrange(2, 8)))
        edges = tuple(e for e in edges if e[0] != e[1])
        if not edges:
            continue
        v = gg.fusion(edges)
        if gg.search(edges) != v:
            message = "green graph routes differ"
            raise SystemExit(message)
        add(out, "green_graph_value", (",".join(f"{u}-{w}" for u, w in edges),), v)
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
