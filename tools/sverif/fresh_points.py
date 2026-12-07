"""Fresh oracle points for the SVERIF check (rows not in tests/fixtures/exact.tsv).

Usage: python3 tools/sverif/fresh_points.py [--upstream-src PATH] [--out FILE] [--check]

The crate is exact integer arithmetic, so a point is an integer input and the oracle value is an
exact text (integers print in full, which is more than 17 significant digits). Values come from
tools/oracle/formulas.py (route O). No value is typed here.
"""
import argparse
import importlib
import importlib.util
import pathlib
import sys
from collections.abc import Callable, Sequence
from fractions import Fraction
from types import ModuleType
from typing import TypeVar

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
f = importlib.import_module("formulas")
mp = importlib.import_module("mpmath")

DATE = "2026-12-06"
M64 = 2**64
T = TypeVar("T")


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

    def choice(self, items: Sequence[T]) -> T:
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


<<<<<<< tools/sverif/fresh_points.py
M128 = 2**128


def mul128(a: int, b: int) -> int:
    """Return the route O nim product at width 128."""
    return f.nim_mul_o(a, b, 128)


def pow128(a: int, e: int) -> int:
    """Return a^e with the width 128 route O product."""
    r = 1
    while e:
        if e & 1:
            r = mul128(r, a)
        a = mul128(a, a)
        e >>= 1
    return r


def log_oracle() -> ModuleType:
    """Load the independent logarithm routine of tools/oracle/gen_nim_log.py."""
    return importlib.import_module("gen_nim_log")


def rows128(out: list[tuple[str, str, str, str]]) -> None:
    """Add fresh u128 rows: product, square, power and inverse (zero included)."""
    for _ in range(5):
        a, b = rng.randrange(2**64, M128), rng.randrange(2, M128)
        add(out, "nim_product_128", (a, b), mul128(a, b))
        add(out, "nim_square_128", (a,), mul128(a, a))
        e = rng.randrange(2, 2**20)
        add(out, "nim_power_128", (a, e), pow128(a, e))
        add(out, "nim_inverse_128", (a,), pow128(a, M128 - 2))
    add(out, "nim_inverse_128", (0,), "error")


def rows_log(out: list[tuple[str, str, str, str]]) -> None:
    """Add fresh logarithm and primitive rows with zero and subgroup failures."""
    g = log_oracle()
    for _ in range(6):
        base, e = rng.randrange(2, M64), rng.randrange(1, M64)
        t = f.nim_pow_o(base, e)
        add(out, "nim_discrete_log", (base, t), g.logarithm(base, t))
        add(out, "nim_is_primitive", (base,), str(f.nim_order_o(base) == M64 - 1).lower())
    add(out, "nim_discrete_log", (0, 5), "error")
    add(out, "nim_discrete_log", (5, 0), "error")
    for base in (rng.randrange(2, 2**16), rng.randrange(2, M64)):
        t = rng.randrange(2, M64)
        try:
            v = str(g.logarithm(base, t))
        except g.F.NoValueError:
            v = "error"
        add(out, "nim_discrete_log", (base, t), v)
    add(out, "nim_is_primitive", (0,), "false")


def frac_text(x: Fraction) -> str:
    """Return a fraction as exact text: p, or p/q in lowest terms."""
    return str(x.numerator) if x.denominator == 1 else f"{x.numerator}/{x.denominator}"


def game_text(g: object) -> str:
    """Return a game tree as the text '{a,b|c,d}' that parse_game reads."""
    if isinstance(g, Fraction):
        return frac_text(g)
    return "{" + ",".join(map(game_text, g[0])) + "|" + ",".join(map(game_text, g[1])) + "}"


def walls_text(th: tuple) -> str:
    """Return mast, temperature and both walls of a thermograph as exact text."""
    def wall(points: list) -> str:
        return " ".join(f"{frac_text(t)},{frac_text(v)}" for t, v in points)

    return f"{frac_text(th[0])};{frac_text(th[1])};{wall(th[2])};{wall(th[3])}"


def rand_number() -> Fraction:
    """Draw a dyadic number with a small numerator."""
    return Fraction(rng.randrange(-30, 31), rng.choice((1, 2, 4, 8)))


def rand_option() -> object:
    """Draw a number, or a one-option game {a|b} that is nested one level."""
    if rng.randrange(3) == 0:
        return rand_number()
    return ([rand_number() + rng.randrange(0, 12)], [rand_number() - rng.randrange(0, 12)])


def staircase(n: int) -> object:
    """Return a game whose left wall has two kinks for each of n hot left options."""
    left = [
        ([Fraction(12 + 2 * i) - Fraction(i, 4)], [Fraction(10) - Fraction(i, 4)])
        for i in range(n)
    ]
    return (left, [Fraction(-100)])


def thermo_rows(out: list[tuple[str, str, str, str]]) -> None:
    """Add route O walls, pointwise values, hidden-number forms and the wall-size witness."""
    games: list[object] = []
    while len(games) < 8:
        k = rng.randrange(1, 4)
        g = ([rand_option() for _ in range(k)], [rand_option() for _ in range(k)])
        try:
            f.thermo_game_o(g)
            f.Pointwise(g).solve()
        except f.NoValueError:
            continue
        games.append(g)
    games += [
        ([Fraction(3)], [Fraction(-1)]),
        ([[[Fraction(2)], [Fraction(0)]]], [Fraction(-3, 2)]),
    ]
    for g in games:
        th = f.thermo_game_o(g)
        pw = f.Pointwise(g)
        add(out, "thermograph", (game_text(g),), walls_text(th))
        times = sorted({t for t, _ in th[2] + th[3]} | {th[1] + 1})
        cells = []
        for t in times:
            lw, rw = pw.walls(t)
            if (lw, rw) != (f.wall_at(th[2], t), f.wall_at(th[3], t)):
                message = f"pointwise walls differ from route O for {game_text(g)} at {t}"
                raise SystemExit(message)
            cells.append(f"{frac_text(t)}:{frac_text(lw)}:{frac_text(rw)}")
        add(out, "thermograph_pointwise", (game_text(g),), " ".join(cells))
    hidden = (
        ([Fraction(1)], [Fraction(5)]),
        ([Fraction(-5)], [Fraction(5)]),
        ([Fraction(-3, 2)], [Fraction(1, 4)]),
    )
    for g in hidden:
        try:
            f.thermograph_o([f.thermo_game_o(x) for x in g[0]], [f.thermo_game_o(x) for x in g[1]])
            f.Pointwise(g).solve()
        except f.NoValueError:
            add(out, "thermograph", (game_text(g),), "error:NoValue")
        else:
            message = f"{game_text(g)} was expected to hide a number"
            raise SystemExit(message)


def size_rows(out: list[tuple[str, str, str, str]]) -> None:
    """Add the wall-size witness rows."""
    old = f.MAX_POINTS
    f.MAX_POINTS = 10**6
    try:
        counts = {n: f.thermo_game_o(staircase(n)) for n in (15, 16)}
    finally:
        f.MAX_POINTS = old
    for n, th in counts.items():
        size = max(len(th[2]), len(th[3]))
        add(out, "thermograph_points", (game_text(staircase(n)),), str(size))
        if size > old:
            add(out, "thermograph", (game_text(staircase(n)),), "error:NoValue")
        else:
            add(out, "thermograph", (game_text(staircase(n)),), walls_text(th))
>>>>>>> target/m/theirs.py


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
<<<<<<< tools/sverif/fresh_points.py
    rows128(out)
    rows_log(out)
=======
    thermo_rows(out)
    size_rows(out)
>>>>>>> target/m/theirs.py
    out += game_rows()
    return out


def lst(values: list) -> str:
    """Format a list of integers."""
    return ",".join(map(str, values))


def err(fn: Callable[..., object], *a: object) -> str:
    """Return error:InvalidInput when the oracle function raises InvalidInputError."""
    try:
        fn(*a)
    except f.InvalidInputError:
        return "error:InvalidInput"
    message = "oracle did not reject the input"
    raise SystemExit(message)


def rand_dyadic(r: Draw) -> Fraction:
    """Return a fresh dyadic m / 2^k with k up to 6."""
    k = r.randrange(0, 7)
    return Fraction(r.randrange(-3000, 3000), 2**k)


Rows = list[tuple[str, str, str, str]]


def heaps(r: Draw, maxlen: int, top: int) -> list[int]:
    """Draw a short list of heap sizes below top."""
    return [r.randrange(0, top) for _ in range(r.randrange(1, maxlen))]



def nim_variant_rows(r: Draw, out: Rows) -> None:
    """Rows for misere, Moore, staircase and Lasker Nim."""
    nv = importlib.import_module("gen_nim_variants")
    for _ in range(12):
        h = heaps(r, 8, r.choice((3, 9, 40, 2**20)))
        add(out, "misere_nim_is_p_position", (lst(h),), str(f.misere_p_o(h)).lower())
        k = r.randrange(1, 5)
        add(out, "moore_nim_is_p_position", (lst(h), k), str(f.moore_p_o(h, k)).lower())
    for fixed in ([1, 1, 1], [1, 1], [2, 3, 1]):
        add(out, "misere_nim_is_p_position", (lst(fixed),), str(f.misere_p_o(fixed)).lower())
    add(out, "moore_nim_is_p_position", ("3,5", 0), err(f.moore_p_o, [3, 5], 0))
    for _ in range(12):
        c = heaps(r, 9, r.choice((4, 30, 500)))
        mv = nv.stair_move(c)
        res = "none" if mv is None else f"{mv[0]};{mv[1]}"
        add(out, "staircase_nim_winning_move", (lst(c),), res)
        h = heaps(r, 6, r.choice((8, 1000, 2**40)))
        add(out, "lasker_nim_is_p_position", (lst(h),), str(nv.lasker_p(h)).lower())
        n = r.randrange(0, 2**r.choice((4, 30, 62)))
        add(out, "lasker_nim_grundy", (n,), nv.lasker_g(n))


def subtraction_rows(r: Draw, out: Rows) -> None:
    """Rows for subtraction games."""
    for _ in range(10):
        s = sorted({r.randrange(1, r.choice((6, 12, 20))) for _ in range(r.randrange(1, 5))})
        n = r.randrange(20, 90)
        add(out, "subtraction_grundy", (lst(s), n), lst(f.subtraction_grundy_o(s, n)))
        pre, per = f.minimal_period(f.subtraction_grundy_o(s, 2000), max(s))
        if (pre, per) != f.subtraction_period_s(s):
            message = "subtraction period routes differ"
            raise SystemExit(message)
        add(out, "subtraction_period", (lst(s),), f"{pre};{per}")


def octal_pair(out: Rows, code: str, n: int, m: int) -> None:
    """Add the octal Grundy and period rows of one code."""
    add(out, "octal_grundy", (code, n), lst(f.octal_grundy_o(code, n)))
    p = f.octal_period_o(code, f.octal_grundy_o(code, m))
    add(out, "octal_period", (code, m), "none" if p is None else f"{p[0]};{p[1]}")


def octal_rows(r: Draw, out: Rows) -> None:
    """Rows for octal games, error cases and sums."""
    for _ in range(8):
        digits = "".join(str(r.randrange(0, 8)) for _ in range(r.randrange(2, 6)))
        code = "0." + digits.rstrip("0")
        if code != "0.":
            octal_pair(out, code, 60, 400)
    for code in ("0.77", "0.137", "0.6", "0.35"):
        octal_pair(out, code, 90, 500)
    for code in ("0.8", "1.7", "0.70", "0.", "0.12345678901234567890123456789012345"):
        add(out, "octal_grundy", (code, 20), err(f.parse_octal, code))
    for a, b in ((20, 14), (7, 33), (12, 12), (25, 31)):
        for code in ("0.77", "0.137"):
            digits = tuple(f.parse_octal(code))
            g = f.octal_position_grundy_s(digits, (a, b))
            add(out, "octal_sum_grundy", (code, f"{a},{b}"), g)


def hex_rows(r: Draw, out: Rows) -> None:
    """Rows for hexadecimal games."""
    hx = importlib.import_module("gen_hex_games")
    for _ in range(6):
        tail = "".join("0123456789abcdef"[r.randrange(0, 16)] for _ in range(r.randrange(2, 5)))
        code = r.choice(("0", "4")) + "." + tail
        t = hx.table(code, 40)
        add(out, "hex_grundy", (code, 40), "error:InvalidInput" if t is None else lst(t))
    add(out, "hex_grundy", ("5.1", 10), "error:InvalidInput")
    add(out, "hex_grundy", ("4.07", 40), lst(hx.table("4.07", 40)))


def dyadic_rows(r: Draw, out: Rows) -> None:
    """Rows for surreal number functions."""
    for _ in range(14):
        x = rand_dyadic(r)
        add(out, "birthday", (f.dy(x),), f.birthday_o(x))
        s = f.sign_expansion_o(x)
        if s:
            add(out, "sign_expansion", (f.dy(x), len(s) + 3), f"{len(s)};{s}")
            add(out, "sign_expansion", (f.dy(x), len(s) - 1), "error:InvalidInput")
        add(out, "from_sign_expansion", (s or "empty",), f.dy(f.from_sign_expansion_o(s)))
        opts = f.canonical_options_o(x)
        add(out, "canonical_options", (f.dy(x),),
            ";".join("none" if v is None else f.dy(v) for v in opts))
        a = rand_dyadic(r)
        b = a + Fraction(r.randrange(1, 400), 2**r.randrange(0, 7))
        add(out, "simplest_between", (f.dy(a), f.dy(b)), f.dy(f.simplest_between_o(a, b)))
        add(out, "simplest_between", ("none", f.dy(b)), f.dy(f.simplest_between_o(None, b)))
        add(out, "simplest_between", (f.dy(a), "none"), f.dy(f.simplest_between_o(a, None)))


def blue_red_rows(r: Draw, out: Rows) -> None:
    """Rows for Blue-Red Hackenbush strings."""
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


def green_rows(r: Draw, out: Rows) -> None:
    """Rows for Green Hackenbush trees and graphs."""
    gg = importlib.import_module("gen_green_graph")
    for _ in range(10):
        par = [r.randrange(0, i) for i in range(1, r.randrange(1, 10) + 1)]
        v = f.green_tree_o(par)
        if f.green_tree_s(par) != v:
            message = "green tree routes differ"
            raise SystemExit(message)
        add(out, "green_tree_value", (lst(par),), v)
    for _ in range(10):
        nvx = r.randrange(3, 7)
        raw = tuple((r.randrange(0, nvx), r.randrange(0, nvx)) for _ in range(r.randrange(2, 8)))
        edges = tuple(e for e in raw if e[0] != e[1])
        if not edges:
            continue
        v = gg.fusion(edges)
        if gg.search(edges) != v:
            message = "green graph routes differ"
            raise SystemExit(message)
        add(out, "green_graph_value", (",".join(f"{u}-{w}" for u, w in edges),), v)


def game_rows() -> Rows:
    """Rows of D2.9 to D2.16, D4.9 and D4.14. A separate stream keeps the older rows unchanged."""
    r = Draw(20261207)
    out: Rows = []
    for part in (nim_variant_rows, subtraction_rows, octal_rows, hex_rows,
                 dyadic_rows, blue_red_rows, green_rows):
        part(r, out)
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
