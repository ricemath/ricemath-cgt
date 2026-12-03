"""Write the fixtures of ricemath-cgt and their MANIFEST.

Run from the repository root with a Python that has mpmath:

    nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Writes tests/fixtures/exact.tsv (every result is exact: integers, booleans, dyadic rationals,
thermograph points) and tests/fixtures/MANIFEST. Stops (exit 1) when route S or route X
differs from route O in a row.
"""

import argparse
import hashlib
import importlib.util
import itertools
import pathlib
import platform
import random
import sys
import types
from fractions import Fraction

import mpmath as mp

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
FIX = ROOT / "tests" / "fixtures"
VERSION = "1.0"
SOURCES = ["tools/oracle/formulas.py", "tools/oracle/gen_fixtures.py"]
COLUMNS = ["function", "case", "args", "error", "o", "x"]
U64 = (1 << 64) - 1


def _load(name: str) -> types.ModuleType:
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    if spec is None or spec.loader is None:
        msg = f"cannot load {name}.py"
        raise SystemExit(msg)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


F = _load("formulas")
RNG = random.Random(20261201)  # noqa: S311  (a fixed seed for reproducible fixtures, not security)
ROWS: list = []
CHECKS = {"S": 0, "X": 0}


def fail(msg: str) -> None:
    """Stop the generator."""
    print(f"gen_fixtures: {msg}", file=sys.stderr)
    raise SystemExit(1)


def lst(values: list) -> str:
    """Format a list field: values with ',' between them, 'empty' for none."""
    return ",".join(str(v) for v in values) if values else "empty"


def opt(x: Fraction | None) -> str:
    """Format a dyadic field or 'none'."""
    return "none" if x is None else F.dy(x)


def boolean(b: bool) -> str:  # noqa: FBT001  (a formatter used by position at every call site)
    """Format a boolean field as 'true' or 'false'."""
    return "true" if b else "false"


def row(  # noqa: PLR0913, PLR0917  (six fields of a row; call sites pass the checks by position)
    function: str,
    case: str,
    args: list,
    compute: object,
    s_check: object = None,
    x_value: object = None,
) -> None:
    """Add one row.

    compute() gives the route O output fields or raises NoValueError / InvalidInputError;
    s_check(o) is route S (True or a failure text); x_value() gives the route X output fields.
    """
    a = ";".join(args) if args else "-"
    try:
        o = compute()
        err = "-"
    except F.NoValueError:
        o, err = None, "NoValue"
    except F.InvalidInputError as e:
        o, err = None, f"InvalidInput:{e.args[0]}"
    if o is not None:
        o = [str(v) for v in o]
        if any(";" in v or "\t" in v or v == "" for v in o):
            fail(f"{function} {case}: bad field {o}")
    if s_check is not None:
        got = s_check(o)
        if got is not True:
            fail(f"{function} {case} {a}: route S differs: {got} (route O {o}, error {err})")
        CHECKS["S"] += 1
    x = "-"
    if x_value is not None and o is not None:
        xv = [str(v) for v in x_value()]
        if xv != o:
            fail(f"{function} {case}: route X {xv} differs from route O {o}")
        x = ";".join(xv)
        CHECKS["X"] += 1
    ROWS.append([function, case, a, err, "-" if o is None else ";".join(o), x])


def same(want: object) -> object:
    """Build a route S check: the output fields equal `want` (a list), or the row is an error."""
    def check(o: list | None) -> object:
        if o is None:
            return True if want is None else f"error, route S gives {want}"
        w = [str(v) for v in want]
        return True if o == w else f"route S gives {w}"
    return check


# ---------------------------------------------------------------- nimbers


def nim_rows() -> None:
    """nim_product, nim_square, nim_power, nim_inverse (seed module nim)."""
    table = F.mex_table(32)
    edge = [0, 1, 2, 3, 15, 16, 255, 256, 2**31, 2**32, 2**63, U64, U64 - 1, 0xFFFF_FFFF]
    pairs = [(a, b) for a in edge for b in edge if a <= b]
    pairs += [(a, b) for a in range(0, 32, 3) for b in range(0, 32, 5)]
    pairs += [(1 << (1 << k), 1 << (1 << k)) for k in range(6)]  # Fermat 2-powers squared
    pairs += [(RNG.getrandbits(64), RNG.getrandbits(64)) for _ in range(40)]
    pairs += [(RNG.getrandbits(16), RNG.getrandbits(16)) for _ in range(10)]
    pairs += [(RNG.getrandbits(32), RNG.getrandbits(32)) for _ in range(10)]
    for i, (a, b) in enumerate(pairs):
        want = table[a][b] if a < 32 and b < 32 else F.nim_mul_s(a, b)
        row("nim_product", f"p{i}", [str(a), str(b)], lambda a=a, b=b: [F.nim_mul_o(a, b)],
            same([want]))
    singles = [*edge, *(RNG.getrandbits(64) for _ in range(30)),
               *(RNG.getrandbits(8) for _ in range(5))]
    for i, a in enumerate(singles):
        row("nim_square", f"s{i}", [str(a)], lambda a=a: [F.nim_mul_o(a, a)],
            same([F.nim_mul_s(a, a)]))
        def inv(a: int = a) -> list:
            return [F.nim_inv_o(a)]
        def inv_s(o: list | None, a: int = a) -> object:
            if a == 0:
                return True if o is None else "0 has no inverse"
            return True if F.nim_mul_s(a, int(o[0])) == 1 else "a (x) inverse != 1"
        row("nim_inverse", f"i{i}", [str(a)], inv, inv_s)
    exps = [0, 1, 2, 3, 255, 65535, 2**32 - 1, U64, U64 - 1, 2**63]
    powers = [(a, e) for a in [0, 1, 2, 3, 2**63, U64] for e in exps]
    powers += [(RNG.getrandbits(64), RNG.choice([*exps, RNG.getrandbits(64)])) for _ in range(30)]
    for i, (a, e) in enumerate(powers):
        row("nim_power", f"w{i}", [str(a), str(e)], lambda a=a, e=e: [F.nim_pow_o(a, e)],
            same([F.nim_pow_s(a, e)]))


def nimfield_rows() -> None:
    """nim_sqrt, nim_trace, nim_order."""
    vals = [0, 1, 2, 3, 4, 8, 15, 16, 255, 256, 65535, 65536, 2**32, 2**63, U64]
    vals += [RNG.getrandbits(64) for _ in range(30)] + [RNG.getrandbits(8) for _ in range(8)]
    vals += [F.nim_pow_o(F.nim_pow_o(2**40 + 7, 3), 5)]  # an element of smaller order
    for i, a in enumerate(vals):
        def sq_s(o: list, a: int = a) -> object:
            return True if F.nim_mul_s(int(o[0]), int(o[0])) == a else "s (x) s != a"
        row("nim_sqrt", f"q{i}", [str(a)], lambda a=a: [F.nim_sqrt_o(a)], sq_s)
        row("nim_trace", f"t{i}", [str(a)], lambda a=a: [F.nim_trace_o(a)],
            same([F.nim_trace_s(a)]))
        def order_s(o: list | None, a: int = a) -> object:
            if a == 0:
                return True if o is None else "0 has no order"
            n = int(o[0])
            if a < 256:
                return True if F.nim_order_brute(a) == n else "brute force order differs"
            return True if F.nim_order_check_s(a, n) else "order check fails"
        row("nim_order", f"r{i}", [str(a)], lambda a=a: [F.nim_order_o(a)], order_s)


def nimpos_rows() -> None:
    """nim_winning_move, misere_nim_is_p_position, moore_nim_is_p_position."""
    small = [[], [0], [1], [3], [1, 1], [1, 1, 1], [1, 2, 3], [3, 4, 5], [2, 2], [1, 4, 5],
             [0, 0, 1], [1, 1, 2], [2, 3, 5, 6], [7, 1, 6], [4, 4, 4, 4], [5, 2, 7, 1]]
    small += [[RNG.randrange(8) for _ in range(RNG.randrange(1, 5))] for _ in range(20)]
    big = [[U64, U64], [U64, U64 - 1, 1], [2**63, 2**62, 2**62 + 2**63],
           [RNG.getrandbits(64) for _ in range(6)], [RNG.getrandbits(64) for _ in range(3)]]
    for i, h in enumerate(small + big):
        tiny = h in small and sum(h) <= 16
        def move(h: list = h) -> list:
            m = F.nim_winning_move_o(h)
            return ["none"] if m is None else [m[0], m[1]]
        def move_s(o: list, h: list = h, *, tiny: bool = tiny) -> object:
            if not tiny:
                return True
            p = F.p_position_s(tuple(sorted(h)), 1, misere=False)
            if o == ["none"]:
                return True if p else "brute force: an N-position"
            nxt = list(h)
            nxt[int(o[0])] = int(o[1])
            ok = not p and F.p_position_s(tuple(sorted(nxt)), 1, misere=False)
            return True if ok else "brute force: not a winning move"
        row("nim_winning_move", f"h{i}", [lst(h)], move, move_s)
        row("misere_nim_is_p_position", f"h{i}", [lst(h)],
            lambda h=h: [boolean(F.misere_p_o(h))],
            same([boolean(F.p_position_s(tuple(sorted(h)), 1, misere=True))]) if tiny else None)
        for k in (0, 1, 2, 3):
            if k == 0 and i % 4:
                continue
            row("moore_nim_is_p_position", f"h{i}k{k}", [lst(h), str(k)],
                lambda h=h, k=k: [boolean(F.moore_p_o(h, k))],
                (same(None) if k == 0 else same([boolean(F.p_position_s(tuple(sorted(h)), k,
                                                                         misere=False))]))
                if tiny and len(h) <= 4 else None)


# ---------------------------------------------------------------- subtraction and octal


def subtraction_rows() -> None:
    """subtraction_grundy, subtraction_period."""
    sets = [[1], [2], [1, 2], [1, 2, 3], [1, 3, 4], [2, 5, 6], [3, 5, 8], [1, 4, 9, 16],
            [2, 3, 7], [5, 6, 9, 13], [64], [1, 64], [3, 17, 40, 63], [1, 2, 4, 8, 16, 32, 64],
            list(range(1, 65)), [7, 11, 29, 30, 41]]
    sets += [sorted(RNG.sample(range(1, 33), RNG.randrange(2, 6))) for _ in range(12)]
    for i, s in enumerate(sets):
        n = 60 if max(s) <= 16 else 160
        brute = max(s) <= 16
        row("subtraction_grundy", f"s{i}", [lst(s), str(n)],
            lambda s=s, n=n: [lst(F.subtraction_grundy_o(s, n))],
            same([lst(F.subtraction_grundy_s(s, n))]) if brute else None)
        def period(s: list = s) -> list:
            seq = F.subtraction_grundy_o(s, 20000)
            mu, lam = F.minimal_period(seq, 4000)
            return [mu, lam]
        row("subtraction_period", f"s{i}", [lst(s)], period,
            same(list(F.subtraction_period_s(s))))
    row("subtraction_grundy", "n0", [lst([1, 3, 4]), "0"], lambda: ["empty"])
    for case, s in [("empty", []), ("zero", [0, 2]), ("order", [3, 2]), ("repeat", [2, 2]),
                    ("big", [1, 65])]:
        def bad(s: list = s) -> list:
            del s
            name = "set"
            raise F.InvalidInputError(name)
        row("subtraction_grundy", case, [lst(s), "10"], bad)
        row("subtraction_period", case, [lst(s)], bad)


def octal_rows() -> None:
    """octal_grundy, octal_period."""
    codes = ["0.77", "0.07", "0.137", "0.6", "0.4", "0.51", "0.007", "0.37", "0.15", "0.26",
             "0.31", "0.52", "0.71", "0.75", "0.04", "0.14", "0.3", "0.1", "0.7", "0.17",
             "0.123", "0.4444", "0.007777", "0.33333333333333333333333333333333"]
    for i, c in enumerate(codes):
        n = 24
        row("octal_grundy", f"c{i}", [c, str(n)], lambda c=c, n=n: [lst(F.octal_grundy_o(c, n))],
            same([lst([F.octal_position_grundy_s(tuple(F.parse_octal(c)), (k,))
                       for k in range(n)])]))
        n2 = 400
        row("octal_grundy", f"c{i}long", [c, str(n2)],
            lambda c=c, n=n2: [lst(F.octal_grundy_o(c, n))])
        def period(c: str = c, n: int = n2) -> list:
            r = F.octal_period_o(c, F.octal_grundy_o(c, n))
            return ["none"] if r is None else list(r)
        def period_s(o: list, c: str = c, n: int = n2) -> object:
            # route S: the found period holds in a sequence three times as long
            if o == ["none"]:
                return True
            n0, p = int(o[0]), int(o[1])
            g = F.octal_grundy_o(c, 3 * n)
            ok = all(g[k + p] == g[k] for k in range(n0, 3 * n - p))
            ok = ok and (n0 == 0 or g[n0 - 1] != g[n0 - 1 + p])
            return True if ok else "the period does not hold in the long sequence"
        row("octal_period", f"c{i}", [c, str(n2)], period, period_s)
    row("octal_period", "short", ["0.77", "100"], lambda: ["none"],
        same(["none"] if F.octal_period_o("0.77", F.octal_grundy_o("0.77", 100)) is None
             else ["found"]))
    row("octal_grundy", "n0", ["0.77", "0"], lambda: ["empty"])
    for case, c in [("int", "1.07"), ("digit", "0.8"), ("trail", "0.70"), ("nodigit", "0."),
                    ("long", "0." + "1" * 33), ("nodot", "07")]:
        def bad(c: str = c) -> list:
            F.parse_octal(c)
            return ["unreachable"]
        row("octal_grundy", case, [c, "5"], bad)
        row("octal_period", case, [c, "5"], bad)


# ---------------------------------------------------------------- surreal numbers


def surreal_rows() -> None:
    """birthday, simplest_between, sign_expansion, from_sign_expansion, canonical_options."""
    table = F.surreal_days(9)
    xs = sorted(table)[:: max(1, len(table) // 60)]
    big = [Fraction(2**62), Fraction(-(2**63)), Fraction(2**63 - 1), Fraction(1, 2**62),
           Fraction(-(2**63) + 1, 2**62), Fraction(2**63 - 1, 2**62), Fraction(12345, 2**20)]
    for i, x in enumerate(xs + big):
        inside = x in table
        row("birthday", f"x{i}", [F.dy(x)], lambda x=x: [F.birthday_o(x)],
            same([table[x][0]]) if inside else None)
        lo, hi = F.canonical_options_o(x)
        row("canonical_options", f"x{i}", [F.dy(x)], lambda lo=lo, hi=hi: [opt(lo), opt(hi)],
            canonical_s(x, lo, hi))
        if inside or abs(x) < 200:
            se = F.sign_expansion_o(x)
            cap = len(se)
            row("sign_expansion", f"x{i}", [F.dy(x), str(cap)],
                lambda se=se: [len(se), se or "empty"],
                same([len(table[x][1]), table[x][1] or "empty"]) if inside else None)
            if se:
                row("sign_expansion", f"x{i}short", [F.dy(x), str(cap - 1)],
                    bad_input("out"))
            row("from_sign_expansion", f"x{i}", [se or "empty"],
                lambda se=se: [F.dy(F.from_sign_expansion_o(se))],
                same([F.dy(x)]))
    for i, se in enumerate(["+" * 63, "-" * 63, "+" * 64, "+" + "-" * 62, "+" + "-" * 63,
                            "-" + "+" * 63]):
        row("from_sign_expansion", f"long{i}", [se],
            lambda se=se: [F.dy(F.from_sign_expansion_o(se))])
    row("from_sign_expansion", "badsign", ["+0+"], bad_input("signs"))
    bounds = [(None, None), (Fraction(0), None), (None, Fraction(0)), (Fraction(1, 3), None)]
    pts = [Fraction(v) for v in ["-7/2", "-1", "-3/8", "0", "1/8", "1/4", "5/16", "1/2",
                                 "3/4", "1", "17/8", "3", "33/4"]]
    bounds.extend((a, b) for a in pts for b in pts if a < b)
    bounds += [(None, Fraction(-5)), (Fraction(5), None), (Fraction(1, 2**62), Fraction(1, 2**61)),
               (Fraction(2**63 - 1), None), (None, Fraction(-(2**63))), (Fraction(3), Fraction(3)),
               (Fraction(4), Fraction(1, 2))]
    for i, (lo, hi) in enumerate(bounds):
        if lo is not None and lo.denominator == 3:
            continue
        row("simplest_between", f"b{i}", [opt(lo), opt(hi)],
            lambda lo=lo, hi=hi: [F.dy(F.simplest_between_o(lo, hi))],
            simplest_s(lo, hi, table))


def canonical_s(x: Fraction, lo: Fraction | None, hi: Fraction | None) -> object:
    """Build route S of the canonical options.

    {lo | hi} has the value x by the simplicity rule, and lo, hi are born before x.
    """
    def check(o: list) -> object:
        del o
        if x.denominator == 1 and abs(x) > 2**40:
            return True
        v = F.simplest_number(lo, hi)
        if v != x:
            return f"the simplest number between the options is {v}"
        older = all(F.birthday_o(y) < F.birthday_o(x) for y in (lo, hi) if y is not None)
        return True if older else "an option is not older"
    return check


def simplest_s(lo: Fraction | None, hi: Fraction | None, table: dict) -> object:
    """Route S of simplest_between: the youngest number of the day table in the interval."""
    def check(o: list | None) -> object:
        if lo is not None and hi is not None and lo >= hi:
            return True if o is None else "an empty interval has a value"
        if o is None:
            return True  # NoValue: outside the range of the type; checked by the test of P
        v = Fraction(o[0])
        inside = (lo is None or lo > -200) and (hi is None or hi < 200)
        if inside and max(F.birthday_o(v), 0) <= 9 and all(
                y is None or y in table for y in (lo, hi)):
            return True if F.simplest_between_s(lo, hi, table) == v else "route S differs"
        return True if F.simplest_number(lo, hi) == v else "tree search differs"
    return check


def bad_input(name: str) -> object:
    """Build a compute function that gives InvalidInput:name."""
    def compute() -> list:
        raise F.InvalidInputError(name)
    return compute


# ---------------------------------------------------------------- Hackenbush and Wythoff


def hackenbush_rows() -> None:
    """blue_red_string_value, green_tree_value."""
    strings = ["", "B", "R", "BR", "RB", "BRR", "BBR", "RBBR", "BRBRBR", "BBBBB", "RRRRRRR",
               "BRRRRRRRRR", "BBRRBBRR", "B" * 63, "BR" * 31 + "B", "B" + "R" * 62,
               "B" + "R" * 63, "B" * 40 + "R" * 23, "R" * 10 + "B" * 53, "R" + "B" * 63]
    strings += ["".join(RNG.choice("BR") for _ in range(RNG.randrange(1, 30))) for _ in range(25)]
    for i, c in enumerate(strings):
        row("blue_red_string_value", f"c{i}", [c or "empty"],
            lambda c=c: [F.dy(F.blue_red_o(c))],
            same(None) if len(c) > 40 and not is_ok(c) else same([F.dy(F.blue_red_s(c))]))
    trees = [[], [0], [0, 0], [0, 1], [0, 1, 2], [0, 0, 0], [0, 1, 1], [0, 1, 1, 0, 4, 4],
             [0, 1, 2, 3, 4, 5, 6], [0, 1, 1, 2, 2, 3, 3], [0, 0, 1, 2, 3, 3, 3, 0, 8]]
    for _ in range(14):
        m = RNG.randrange(3, 15)
        trees.append([RNG.randrange(i) for i in range(1, m + 1)])
    trees.extend([RNG.randrange(i) for i in range(1, 257)] for _ in range(4))
    trees.append([max(0, i - 1) for i in range(1, 257)])  # a stalk of 256 edges
    for i, t in enumerate(trees):
        row("green_tree_value", f"t{i}", [lst(t)], lambda t=t: [F.green_tree_o(t)],
            same([F.green_tree_s(t)]) if len(t) <= 14 else None)
    for case, t in [("self", [0, 2]), ("ahead", [0, 3, 1]), ("big", [0] * 257)]:
        row("green_tree_value", case, [lst(t)], bad_input("parent"))


def is_ok(c: str) -> bool:
    """Return True when the value of a Blue-Red string fits the dyadic type."""
    try:
        F.dy(F.blue_red_o(c))
    except F.NoValueError:
        return False
    return True


def wythoff_rows() -> None:
    """wythoff_pair, is_wythoff_p_position, wythoff_winning_move."""
    ks = [*range(12), 100, 1000, 10**6, 10**12, 10**18, 2**62, 7 * 10**18,
          7_049_000_000_000_000_000, 7_050_000_000_000_000_000, U64]
    ks += [RNG.getrandbits(40) for _ in range(10)]
    for i, k in enumerate(ks):
        row("wythoff_pair", f"k{i}", [str(k)], lambda k=k: list(F.wythoff_pair_o(k)),
            same(None) if k > 7 * 10**18 and F.wythoff_pair_or_none(k) is None
            else same(list(F.wythoff_pair_s(k))),
            x_value=(lambda k=k: list(F.wythoff_pair_s(k))))
    table = F.wythoff_table_s(48)
    pos = [(a, b) for a in range(0, 48, 3) for b in range(0, 48, 4)]
    pos += [(3, 5), (5, 3), (4, 7), (13, 8), (0, 0), (10, 10), (1, 2)]
    for i, (a, b) in enumerate(pos):
        row("is_wythoff_p_position", f"q{i}", [str(a), str(b)],
            lambda a=a, b=b: [boolean(F.is_wythoff_p_o(a, b))], same([boolean(table[a][b])]))
        def move_s(o: list, a: int = a, b: int = b) -> object:
            cands = [(x + y, x, y) for x in range(a + 1) for y in range(b + 1)
                     if (x, y) != (a, b) and (x == a or y == b or a - x == b - y) and table[x][y]]
            want = ["none"] if not cands else [max(cands)[1], max(cands)[2]]
            return True if o == [str(v) for v in want] else f"brute force gives {want}"
        row("wythoff_winning_move", f"q{i}", [str(a), str(b)],
            lambda a=a, b=b: wmove(a, b), move_s)
    big = [F.wythoff_pair_o(10**17), F.wythoff_pair_o(2**61), (10**18, 10**18 + 1),
           (U64, U64), (U64, 0), (2**63, U64), (RNG.getrandbits(62), RNG.getrandbits(62))]
    for i, (a, b) in enumerate(big):
        row("is_wythoff_p_position", f"big{i}", [str(a), str(b)],
            lambda a=a, b=b: [boolean(F.is_wythoff_p_o(a, b))])
        row("wythoff_winning_move", f"big{i}", [str(a), str(b)], lambda a=a, b=b: wmove(a, b),
            big_move_s(a, b))


def wmove(a: int, b: int) -> list:
    """Return the output fields of wythoff_winning_move."""
    m = F.wythoff_winning_move_o(a, b)
    return ["none"] if m is None else [m[0], m[1]]


def big_move_s(a: int, b: int) -> object:
    """Build route S for large heaps.

    The target is a P-position by the mpmath pairs and is reachable in one move.
    """
    def check(o: list) -> object:
        if o == ["none"]:
            return True if F.is_wythoff_p_o(a, b) else "none for an N-position"
        x, y = int(o[0]), int(o[1])
        lo, hi = min(x, y), max(x, y)
        pa, pb = F.wythoff_pair_s(hi - lo)
        reach = (x, y) != (a, b) and x <= a and y <= b and (x == a or y == b or a - x == b - y)
        return True if reach and (pa, pb) == (lo, hi) else "not a reachable P-position"
    return check


# ---------------------------------------------------------------- thermographs


def thermo_fields(th: tuple) -> list:
    """mast; temperature; left wall points; right wall points ('t:v' with ',')."""
    def wall(ps: list) -> str:
        return ",".join(f"{F.dy(t)}:{F.dy(v)}" for t, v in ps)
    return [F.dy(th[0]), F.dy(th[1]), wall(th[2]), wall(th[3])]


def thermo_s(g: object) -> object:
    """Build route S of a thermograph.

    The pointwise walls agree with the route O walls at every point, at the midpoints, at the
    temperature and at sample temperatures above it.
    """
    def check(o: list | None) -> object:
        try:
            pw = F.Pointwise(g)
            pw.solve()
        except F.NoValueError:
            return True if o is None else "route S: NoValue"
        except F.InvalidInputError as e:
            return True if o is None else f"route S: InvalidInput {e.args[0]}"
        if o is None:
            return f"route S gives a value {pw.mast} {pw.temp}"
        mast, temp = Fraction(o[0]), Fraction(o[1])
        if (mast, temp) != (pw.mast, pw.temp):
            return f"route S mast/temperature {pw.mast} {pw.temp}"
        walls = [[tuple(map(Fraction, p.split(":"))) for p in w.split(",")] for w in o[2:]]
        ts = sorted({t for w in walls for t, _ in w} | {temp + 1, temp + 3, Fraction(-1)})
        ts += [(a + b) / 2 for a, b in itertools.pairwise(ts)]
        for t in ts:
            want = pw.walls(t)
            got = (F.wall_at(walls[0], t), F.wall_at(walls[1], t))
            if got != want:
                return f"at t = {t}: route S {want}, route O {got}"
        return True
    return check


def thermograph_rows() -> None:
    """thermograph_of_number, thermograph."""
    nums = ["0", "1", "-1", "5", "-17", "1/2", "-1/2", "3/4", "-5/8", "7/16", "11/4", "-37/32",
            "1/1024", "123/64", "9223372036854775807", "-9223372036854775808"]
    for i, x in enumerate(nums):
        v = Fraction(x)
        row("thermograph_of_number", f"n{i}", [x], lambda v=v: thermo_fields(F.thermo_number_o(v)),
            thermo_s(v))
    games = ["{1|-1}", "{2|-1}", "{0|0}", "{0|{0|0}}", "{{0|0}|0}", "{{0|0}|1}", "{3|1}",
             "{{3|1}|-2}", "{{2|0}|{0|-2}}", "{4,{3|1}|{-1|-2},0}", "{3/4|-1/8}", "{-5|5}",
             "{1|1}", "{1/2|1/2}", "{{4|2}|{-2|-4}}", "{{{6|4}|2}|-3}", "{10|{2|-6}}",
             "{{5|3},{4|1}|{0|-3},-2}", "{0,{1|0}|{0|-1}}", "{{2|1}|{1|0}}", "{7/8|{1/4|-3/4}}",
             "{{1|0},{0|0}|{0|-1}}", "{{{3|2}|{1|0}}|{{0|-1}|{-2|-3}}}", "{|5}", "{5|}",
             "{{|1}|0}", "{0|0,1,2}", "{100|-100}", "{1/1024|-1/1024}", "{{1|0}|{1|0}}"]
    for i, gs in enumerate(games):
        g = F.parse_game(gs)
        row("thermograph", f"g{i}", [gs], lambda g=g: thermo_fields(F.thermo_game_o(g)),
            thermo_s(g))


# ---------------------------------------------------------------- output


def header(date: str) -> list:
    """Return the header lines of exact.tsv."""
    return [
        (f"# generator: tools/oracle/gen_fixtures.py {VERSION}; python {platform.python_version()};"
         f" mpmath {mp.__version__}; date {date}"),
        f"# file: exact results of every function of the plan; {len(ROWS)} rows",
        ("# args: the arguments with ';' between them ('-': none); a list argument has ',' between"
         " its values ('empty': no value); a dyadic rational is 'n' or 'n/d' (d a power of two);"
         " 'none': no bound or no option; a game is a number or '{a,b|c}'"),
        ("# error: '-' (a value), NoValue or InvalidInput:<name>; o: the route O output fields"
         " (';' between them; lists with ','; 'none' for no move or no option; booleans true or"
         " false; a thermograph is mast;temperature;left wall;right wall, a wall the points t:v"
         " from t = -1 to the temperature)"),
        ("# route O check: the output equals o exactly. Route S (a second method in Python"
         " integers and fractions, brute force over positions or a pointwise evaluation) agreed"
         f" with o in every row where it ran ({CHECKS['S']} checks)"),
        ("# x (route X): mpmath at 60 digits for the Wythoff pairs ('-': none); it equals o"
         f" ({CHECKS['X']} rows)"),
    ]


def write(date: str) -> None:
    """Write exact.tsv and MANIFEST."""
    FIX.mkdir(parents=True, exist_ok=True)
    lines = [*header(date), "\t".join(COLUMNS)] + ["\t".join(r) for r in ROWS]
    (FIX / "exact.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")
    man = [("# sha256 of each fixture file and of the generator sources; rows = data rows (0 for"
            " a source file). Written by tools/oracle/gen_fixtures.py; checked by"
            " tools/check_fixtures.py.")]
    data = (FIX / "exact.tsv").read_bytes()
    man.append(f"{hashlib.sha256(data).hexdigest()}  {len(ROWS)}  tests/fixtures/exact.tsv")
    for rel in SOURCES:
        h = hashlib.sha256((ROOT / rel).read_bytes()).hexdigest()
        man.append(f"{h}  0  {rel}")
    (FIX / "MANIFEST").write_text("\n".join(man) + "\n", encoding="utf-8")


def main() -> int:
    """Make every row, check the routes, write the files."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    date = ap.parse_args().date
    for make in (nim_rows, nimfield_rows, nimpos_rows, subtraction_rows, octal_rows,
                 surreal_rows, hackenbush_rows, wythoff_rows, thermograph_rows):
        make()
    write(date)
    counts: dict = {}
    for r in ROWS:
        counts[r[0]] = counts.get(r[0], 0) + 1
    print(f"gen_fixtures: {len(ROWS)} rows, {CHECKS['S']} route S checks,"
          f" {CHECKS['X']} route X rows")
    for k, v in sorted(counts.items()):
        print(f"  {k} {v}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
