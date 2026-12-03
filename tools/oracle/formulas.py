"""The oracle of ricemath-cgt: route O and route S of every function, in exact Python.

Route O is the definition or the standard method in Python integers and fractions. Route S is
a second method that shares no code with route O (brute force over game positions, the mex
definition, other recurrences, a pointwise evaluation). The generator stops when they differ.
Nothing here imports or calls the crate.
"""

import functools
import itertools
import math
from collections.abc import Callable
from fractions import Fraction

import mpmath as mp

MASK64 = (1 << 64) - 1
ORDER64 = MASK64  # the order of the multiplicative group of the nimbers below 2^64
PRIMES64 = [3, 5, 17, 257, 641, 65537, 6700417]  # the primes of 2^64 - 1
MAX_EXP = 62  # the largest exponent k of a dyadic rational m / 2^k
MAX_POINTS = 32  # the largest number of points of a thermograph wall


class NoValueError(Exception):
    """The inputs are valid, but the function gives no value (Error::NoValue)."""


class InvalidInputError(Exception):
    """An input is not valid (Error::InvalidInput); the argument is the input name."""


# ---------------------------------------------------------------- nimbers, route O


def nim_mul_o(a: int, b: int, bits: int = 64) -> int:
    """Nim product by the half split: F = 2^h, F (x) F = F + F/2 (nim sum)."""
    if bits == 1:
        return a & b
    h = bits // 2
    m = (1 << h) - 1
    a0, a1, b0, b1 = a & m, a >> h, b & m, b >> h
    lo = nim_mul_o(a0, b0, h)
    hi = nim_mul_o(a1, b1, h)
    mid = nim_mul_o(a0 ^ a1, b0 ^ b1, h)
    return ((mid ^ lo) << h) ^ lo ^ nim_mul_o(hi, 1 << (h - 1), h)


def nim_pow_o(a: int, e: int) -> int:
    """a^e by square and multiply with the route O product (a^0 = 1)."""
    r = 1
    while e:
        if e & 1:
            r = nim_mul_o(r, a)
        a = nim_mul_o(a, a)
        e >>= 1
    return r


def nim_inv_o(a: int) -> int:
    """1 / a = a^(2^64 - 2)."""
    if a == 0:
        msg = "a"
        raise InvalidInputError(msg)
    return nim_pow_o(a, ORDER64 - 1)


def nim_sqrt_o(a: int) -> int:
    """Return the square root: a^(2^63) (the Frobenius map is a bijection)."""
    return nim_pow_o(a, 1 << 63)


def nim_trace_o(a: int) -> int:
    """Return the trace to GF(2): a + a^2 + a^4 + ... + a^(2^63)."""
    t, x = 0, a
    for _ in range(64):
        t ^= x
        x = nim_mul_o(x, x)
    return t


def nim_order_o(a: int) -> int:
    """Return the multiplicative order: 2^64 - 1 divided by each prime as long as a^(n / p) = 1."""
    if a == 0:
        msg = "a"
        raise InvalidInputError(msg)
    n = ORDER64
    for p in PRIMES64:
        while n % p == 0 and nim_pow_o(a, n // p) == 1:
            n //= p
    return n


# ---------------------------------------------------------------- nimbers, route S


@functools.cache
def pow2_mul_s(i: int, j: int) -> int:
    """2^i (x) 2^j from the Fermat 2-powers: distinct ones multiply as integers."""
    common = i & j
    if common == 0:
        return 1 << (i | j)
    k = common.bit_length() - 1
    big = 1 << k  # F = 2^(2^k) = 2^big
    x = pow2_mul_s(i - big, j - big)
    # 2^i (x) 2^j = X (x) F (x) F = X (x) (F + F/2)
    return nim_mul_s(x, 1 << big) ^ nim_mul_s(x, 1 << (big - 1))


def nim_mul_s(a: int, b: int) -> int:
    """Nim product by distributivity over the bits of a and b."""
    r = 0
    for i in range(a.bit_length()):
        if a >> i & 1:
            for j in range(b.bit_length()):
                if b >> j & 1:
                    r ^= pow2_mul_s(i, j)
    return r


def nim_pow_s(a: int, e: int) -> int:
    """a^e with the route S product (right-to-left bits)."""
    r = 1
    for bit in f"{e:b}":
        r = nim_mul_s(r, r)
        if bit == "1":
            r = nim_mul_s(r, a)
    return r


@functools.cache
def mex_table(n: int) -> tuple:
    """Return the nim products a (x) b for a, b < n by the mex definition (Conway)."""
    t = [[0] * n for _ in range(n)]
    for a in range(n):
        for b in range(n):
            seen = {t[x][b] ^ t[a][y] ^ t[x][y] for x in range(a) for y in range(b)}
            m = 0
            while m in seen:
                m += 1
            t[a][b] = m
    return tuple(tuple(r) for r in t)


def nim_trace_s(a: int) -> int:
    """Return the trace by linearity: the nim sum of the traces of the powers of two in a."""
    t = 0
    for i in range(64):
        if a >> i & 1:
            x, s = 1 << i, 0
            for _ in range(64):
                s ^= x
                x = nim_mul_s(x, x)
            t ^= s
    return t


def nim_order_check_s(a: int, n: int) -> bool:
    """Return True when a^n = 1 and a^(n / p) != 1 for each prime p of n (route S product)."""
    if nim_pow_s(a, n) != 1:
        return False
    return all(nim_pow_s(a, n // p) != 1 for p in PRIMES64 if n % p == 0)


def nim_order_brute(a: int) -> int:
    """Return the order by repeated products (a < 256)."""
    x, k = a, 1
    while x != 1:
        x = nim_mul_s(x, a)
        k += 1
    return k


# ---------------------------------------------------------------- nim positions


def nim_winning_move_o(heaps: list) -> tuple | None:
    """Return the first heap (lowest index) that can be cut to make the nim sum 0, and its size."""
    s = functools.reduce(lambda x, y: x ^ y, heaps, 0)
    if s == 0:
        return None
    for i, h in enumerate(heaps):
        if h ^ s < h:
            return (i, h ^ s)
    msg = "unreachable"
    raise AssertionError(msg)


def misere_p_o(heaps: list) -> bool:
    """Bouton's rule for misere nim."""
    s = functools.reduce(lambda x, y: x ^ y, heaps, 0)
    if all(h <= 1 for h in heaps):
        return sum(heaps) % 2 == 1
    return s == 0


def moore_p_o(heaps: list, k: int) -> bool:
    """Moore's Nim_k: each binary column sum is divisible by k + 1."""
    if k == 0:
        msg = "k"
        raise InvalidInputError(msg)
    top = max(heaps, default=0).bit_length()
    return all(sum(h >> b & 1 for h in heaps) % (k + 1) == 0 for b in range(top))


@functools.cache
def p_position_s(pos: tuple, k: int, *, misere: bool) -> bool:
    """Brute force: P-position of nim (k = 1) or Moore's Nim_k, normal or misere play."""
    moves = False
    nz = [i for i, h in enumerate(pos) if h > 0]
    for c in range(1, k + 1):
        for idx in itertools.combinations(nz, c):
            for cuts in itertools.product(*[range(pos[i]) for i in idx]):
                nxt = list(pos)
                for i, v in zip(idx, cuts, strict=True):
                    nxt[i] = v
                moves = True
                if p_position_s(tuple(sorted(nxt)), k, misere=misere):
                    return False
    if not moves:
        return not misere
    return True


# ---------------------------------------------------------------- subtraction games


def mex(values: set) -> int:
    """Return the least natural number not in the set."""
    m = 0
    while m in values:
        m += 1
    return m


def subtraction_grundy_o(subset: list, n: int) -> list:
    """G(0..n-1) of the subtraction game with the subtraction set."""
    g = []
    for k in range(n):
        g.append(mex({g[k - s] for s in subset if s <= k}))
    return g


def minimal_period(seq: list, guard: int) -> tuple:
    """Return (preperiod, period) of a long sequence.

    The period is the smallest p whose tail of length `guard` repeats, then the smallest start;
    the tail must hold `guard` values beyond.
    """
    n = len(seq)
    for p in range(1, n // 4):
        if all(seq[i] == seq[i + p] for i in range(n - guard - p, n - p)):
            start = n - p
            while start > 0 and seq[start - 1] == seq[start - 1 + p]:
                start -= 1
            return (start, p)
    msg = "no period found"
    raise NoValueError(msg)


def subtraction_period_s(subset: list) -> tuple:
    """Floyd's cycle method on the windows of the last max(S) values."""
    w = max(subset)

    def step(state: tuple) -> tuple:
        nxt = mex({state[w - s] for s in subset})
        return (*state[1:], nxt)

    # the first window: the values of the positions 0..w-1
    first = tuple(subtraction_grundy_o(subset, w))
    slow, fast = step(first), step(step(first))
    while slow != fast:
        slow, fast = step(slow), step(step(fast))
    mu, slow = 0, first
    while slow != fast:
        slow, fast, mu = step(slow), step(fast), mu + 1
    lam, fast = 1, step(slow)
    while slow != fast:
        fast, lam = step(fast), lam + 1
    return (mu, lam)


@functools.cache
def heap_plus_nim_is_p(subset: tuple, n: int, g: int) -> bool:
    """Brute force: a subtraction-game heap n plus a nim heap g is a P-position."""
    for s in subset:
        if s <= n and heap_plus_nim_is_p(subset, n - s, g):
            return False
    return all(not heap_plus_nim_is_p(subset, n, h) for h in range(g))


def subtraction_grundy_s(subset: list, n: int) -> list:
    """G(k) = the g with heap k + nim heap g a P-position (Sprague-Grundy), no mex."""
    out = []
    for k in range(n):
        g = 0
        while not heap_plus_nim_is_p(tuple(subset), k, g):
            g += 1
        out.append(g)
    return out


# ---------------------------------------------------------------- octal games


def parse_octal(code: str) -> list:
    """Return the digits d1, d2, ... of a code '0.d1d2...' (each 0..7, at most 32, last not 0)."""
    if not code.startswith("0.") or not 1 <= len(code) - 2 <= 32:
        msg = "code"
        raise InvalidInputError(msg)
    digits = code[2:]
    if any(c not in "01234567" for c in digits) or digits[-1] == "0":
        msg = "code"
        raise InvalidInputError(msg)
    return [int(c) for c in digits]


def octal_options(digits: list, n: int) -> list:
    """Return the options of one heap n: lists of the heaps left (0, 1 or 2 heaps)."""
    opts = []
    for j, d in enumerate(digits, start=1):
        if j > n:
            break
        rest = n - j
        if d & 1 and rest == 0:
            opts.append([])
        if d & 2 and rest > 0:
            opts.append([rest])
        if d & 4 and rest >= 2:
            opts.extend([a, rest - a] for a in range(1, rest // 2 + 1))
    return opts


def octal_grundy_o(code: str, n: int) -> list:
    """G(0..n-1) of the octal game: the mex of the nim sums of the heaps left."""
    digits = parse_octal(code)
    g = []
    for k in range(n):
        vals = set()
        for opt in octal_options(digits, k):
            v = 0
            for h in opt:
                v ^= g[h]
            vals.add(v)
        g.append(mex(vals))
    return g


def octal_period_o(code: str, g: list) -> tuple | None:
    """Return the smallest period p with a certificate of the octal periodicity theorem in g.

    Also the smallest start n0 for it: G(n + p) = G(n) for n0 <= n < 2 n0 + p + t.
    """
    t = len(parse_octal(code))
    n = len(g)
    for p in range(1, n):
        start = n - p
        while start > 0 and g[start - 1] == g[start - 1 + p]:
            start -= 1
        if 2 * start + p + t <= n:
            return (start, p)
    return None


@functools.cache
def octal_position_grundy_s(digits: tuple, pos: tuple) -> int:
    """Brute force the Grundy value of a position (a sorted tuple of heaps).

    Use the mex over every move, without the nim sum rule.
    """
    vals = set()
    for i, h in enumerate(pos):
        if i > 0 and pos[i - 1] == h:
            continue
        rest = pos[:i] + pos[i + 1:]
        for opt in octal_options(list(digits), h):
            nxt = tuple(sorted(rest + tuple(opt)))
            vals.add(octal_position_grundy_s(digits, nxt))
    return mex(vals)


# ---------------------------------------------------------------- dyadic rationals


def is_dyadic(x: Fraction) -> bool:
    """Return True when the denominator is a power of two and the numerator fits i64.

    The exponent of the denominator is at most MAX_EXP.
    """
    d = x.denominator
    return d & (d - 1) == 0 and d.bit_length() - 1 <= MAX_EXP and -(2**63) <= x.numerator < 2**63


def dy(x: Fraction) -> str:
    """Return the text of a dyadic rational: 'n' or 'n/2^k' as 'n/d'."""
    if not is_dyadic(x):
        msg = f"not a dyadic rational of the crate: {x}"
        raise NoValueError(msg)
    if x.denominator == 1:
        return str(x.numerator)
    return f"{x.numerator}/{x.denominator}"


def parse_dy(text: str) -> Fraction:
    """Return a dyadic rational from its text."""
    return Fraction(text)


# ---------------------------------------------------------------- surreal numbers, route O


def birthday_o(x: Fraction) -> int:
    """floor(|x|) + 1 + k for x = m / 2^k with k >= 1; |x| for an integer."""
    k = x.denominator.bit_length() - 1
    if k == 0:
        return abs(x.numerator)
    return int(abs(x)) + 1 + k


def simplest_between_o(lo: Fraction | None, hi: Fraction | None) -> Fraction:
    """Return the simplest dyadic rational x with lo < x < hi (None: no bound)."""
    if lo is not None and hi is not None and lo >= hi:
        msg = "hi"
        raise InvalidInputError(msg)
    if (lo is None or lo < 0) and (hi is None or hi > 0):
        return Fraction(0)
    if lo is not None and lo >= 0:
        n = int(lo) + 1  # the smallest integer above lo
        if hi is None or n < hi:
            return Fraction(n)
    else:
        n = -(int(-hi) + 1)  # the largest integer below hi
        if lo is None or n > lo:
            return Fraction(n)
    k = 1
    while True:
        d = 2**k
        m = (lo * d).__floor__() + 1
        if Fraction(m, d) < hi:
            return Fraction(m, d)
        k += 1


def sign_expansion_o(x: Fraction) -> str:
    """Return the sign expansion ('+' and '-'): the integer part as a run, then binary digits."""
    if x == 0:
        return ""
    s = "+" if x > 0 else "-"
    t = "-" if x > 0 else "+"
    a = abs(x)
    n = int(a)
    frac = a - n
    if frac == 0:
        return s * n
    out = s * (n + 1) + t
    # after n + 1 steps away from 0 and one step back, the walk is at n + 1/2: halve toward a
    lo, hi = Fraction(n), Fraction(n + 1)
    mid = (lo + hi) / 2
    while mid != a:
        if a > mid:
            out += s
            lo = mid
        else:
            out += t
            hi = mid
        mid = (lo + hi) / 2
    return out


def from_sign_expansion_o(signs: str) -> Fraction:
    """Return the value of a sign expansion: walk the surreal tree."""
    x = Fraction(0)
    lo, hi = None, None
    for c in signs:
        if c == "+":
            lo = x
        else:
            hi = x
        if lo is None:
            x = hi - 1
        elif hi is None:
            x = lo + 1
        else:
            x = (lo + hi) / 2
    return x


def canonical_options_o(x: Fraction) -> tuple:
    """Return the options of the canonical form.

    Integer n > 0: {n-1 |}; n < 0: {| n+1}; m/2^k: {x - 1/2^k | x + 1/2^k}.
    """
    if x.denominator == 1:
        n = x.numerator
        if n > 0:
            return (Fraction(n - 1), None)
        if n < 0:
            return (None, Fraction(n + 1))
        return (None, None)
    e = Fraction(1, x.denominator)
    return (x - e, x + e)


# ---------------------------------------------------------------- surreal numbers, route S


def surreal_days(days: int) -> dict:
    """Return every number born by `days`, with its birthday and sign expansion.

    Build it day by day from the numbers of the earlier days (the gaps of the sorted list).
    """
    born = {Fraction(0): (0, "")}
    for day in range(1, days + 1):
        old = sorted(born)
        new = {}
        new[old[0] - 1] = (day, born[old[0]][1] + "-")
        new[old[-1] + 1] = (day, born[old[-1]][1] + "+")
        for a, b in itertools.pairwise(old):
            m = (a + b) / 2
            # the parent of the midpoint is the end of the gap that was born later
            if born[a][0] > born[b][0]:
                new[m] = (day, born[a][1] + "+")
            else:
                new[m] = (day, born[b][1] + "-")
        born.update(new)
    return born


def simplest_between_s(lo: Fraction | None, hi: Fraction | None, table: dict) -> Fraction:
    """Return the youngest number of the table strictly between lo and hi (unique)."""
    found = [(day, x) for x, (day, _) in table.items()
             if (lo is None or x > lo) and (hi is None or x < hi)]
    best = min(found)[0]
    xs = [x for day, x in found if day == best]
    if len(xs) != 1:
        msg = "two simplest numbers"
        raise AssertionError(msg)
    return xs[0]


# ---------------------------------------------------------------- Hackenbush


def blue_red_o(colors: str) -> Fraction:
    """Berlekamp's rule: the first run gives +-r, each later edge +-1/2^(i - r)."""
    if colors == "":
        return Fraction(0)
    sign = {"B": 1, "R": -1}
    r = 1
    while r < len(colors) and colors[r] == colors[0]:
        r += 1
    v = Fraction(sign[colors[0]] * r)
    for i in range(r, len(colors)):
        v += Fraction(sign[colors[i]], 2 ** (i + 1 - r))
    return v


def simplest_number(lo: Fraction | None, hi: Fraction | None) -> Fraction:
    """Return the simplest number between two numbers by a search over the dyadic tree (route S)."""
    x, a, b = Fraction(0), None, None
    while not ((lo is None or x > lo) and (hi is None or x < hi)):
        if lo is not None and x <= lo:
            a = x
        else:
            b = x
        if a is None:
            x = b - 1
        elif b is None:
            x = a + 1
        else:
            x = (a + b) / 2
    return x


def blue_red_s(colors: str) -> Fraction:
    """Return the game value: Left removes a blue edge, Right a red one; the string is cut there."""
    vals = [Fraction(0)]
    for n in range(1, len(colors) + 1):
        left = [vals[i] for i in range(n) if colors[i] == "B"]
        right = [vals[i] for i in range(n) if colors[i] == "R"]
        vals.append(simplest_number(max(left, default=None), min(right, default=None)))
    return vals[-1]


def green_tree_o(parents: list) -> int:
    """Return the colon principle: the value of a vertex is the nim sum of (value(child) + 1)."""
    n = len(parents) + 1
    for i, p in enumerate(parents, start=1):
        if not 0 <= p < i:
            msg = "parent"
            raise InvalidInputError(msg)
    val = [0] * n
    for v in range(n - 1, 0, -1):
        val[parents[v - 1]] ^= val[v] + 1
    return val[0]


def green_tree_s(parents: list) -> int:
    """Brute force: the Grundy value over the edge sets still joined to the ground."""
    m = len(parents)

    def closure(alive: int) -> int:
        keep = 0
        for v in range(1, m + 1):
            p = parents[v - 1]
            if alive >> (v - 1) & 1 and (p == 0 or keep >> (p - 1) & 1):
                keep |= 1 << (v - 1)
        return keep

    @functools.cache
    def grundy(alive: int) -> int:
        return mex({grundy(closure(alive & ~(1 << e))) for e in range(m) if alive >> e & 1})

    return grundy((1 << m) - 1)


# ---------------------------------------------------------------- Wythoff


def wythoff_pair_o(k: int) -> tuple:
    """(a_k, b_k) = (floor(k phi), floor(k phi) + k), exact by the integer square root."""
    a = (k + math.isqrt(5 * k * k)) // 2
    b = a + k
    if b >= 2**64:
        raise NoValueError
    return (a, b)


def wythoff_pair_s(k: int) -> tuple:
    """(floor(k phi), floor(k phi^2)) with phi in mpmath at 60 digits."""
    with mp.workdps(60):
        phi = (1 + mp.sqrt(5)) / 2
        return (int(mp.floor(k * phi)), int(mp.floor(k * phi * phi)))


def wythoff_pair_or_none(k: int) -> tuple | None:
    """Return the pair of k, or None when b_k does not fit u64."""
    try:
        return wythoff_pair_o(k)
    except NoValueError:
        return None


def is_wythoff_p_o(a: int, b: int) -> bool:
    """Return whether (a, b) is a P-position: with a <= b, a = a_(b - a)."""
    a, b = min(a, b), max(a, b)
    pair = wythoff_pair_or_none(b - a)
    return pair is not None and pair[0] == a


def wythoff_index(v: int, *, upper: bool) -> int | None:
    """Return the k with a_k = v (upper: b_k = v), or None; k is near v / phi (v / phi^2)."""
    k0 = (math.isqrt(5 * v * v) - v) // 2
    if upper:
        k0 = v - k0
    for k in range(max(0, k0 - 3), k0 + 4):
        pair = wythoff_pair_or_none(k)
        if pair is not None and pair[1 if upper else 0] == v:
            return k
    return None


def wythoff_moves(a: int, b: int) -> list:
    """Return the P-positions that one move reaches from (a, b) (as sorted pairs), by the pairs."""
    out = set()
    lo, hi = min(a, b), max(a, b)
    # one heap cut: the other heap stays and is a member of a pair
    for keep in {a, b}:
        other = a + b - keep
        for upper in (False, True):
            k = wythoff_index(keep, upper=upper)
            if k is not None:
                pa, pb = wythoff_pair_o(k)
                if (pa if upper else pb) < other:
                    out.add((pa, pb))
    # both heaps cut by the same amount: the difference stays
    pair = wythoff_pair_or_none(hi - lo)
    if pair is not None and pair[0] < lo:
        out.add(pair)
    return sorted(out)


def wythoff_winning_move_o(a: int, b: int) -> tuple | None:
    """Return the reachable P-position with the most tokens left, then the larger first heap.

    It is given in the heap order of the input (first heap, second heap).
    """
    cands = []
    for pa, pb in wythoff_moves(a, b):
        for x, y in ((pa, pb), (pb, pa)):
            if x <= a and y <= b and (x, y) != (a, b) and (x == a or y == b or a - x == b - y):
                cands.append((x + y, x, y))
    if not cands:
        return None
    _, x, y = max(cands)
    return (x, y)


def wythoff_table_s(n: int) -> list:
    """Brute force P-positions of Wythoff's game for heaps below n (dynamic programming)."""
    p = [[False] * n for _ in range(n)]
    for a in range(n):
        for b in range(n):
            win = any(p[x][b] for x in range(a)) or any(p[a][y] for y in range(b))
            win = win or any(p[a - d][b - d] for d in range(1, min(a, b) + 1))
            p[a][b] = not win
    return p


# ---------------------------------------------------------------- thermographs, route O
#
# A thermograph is (mast, temperature, left wall, right wall); a wall is a list of points
# (t, v) from t = -1 to t = temperature (kinks only); above the temperature both walls are
# the mast value. The walls of G = {GL | GR}: the left scaffold max(RW(GL)(t) - t), the right
# scaffold min(LW(GR)(t) + t), up to the smallest t >= -1 where left <= right.


def wall_at(points: list, t: Fraction) -> Fraction:
    """Return the value of a wall at t (constant above its last point)."""
    if t >= points[-1][0]:
        return points[-1][1]
    for (t0, v0), (t1, v1) in itertools.pairwise(points):
        if t0 <= t <= t1:
            return v0 + (v1 - v0) * (t - t0) / (t1 - t0)
    msg = "t below -1"
    raise AssertionError(msg)


def tidy(points: list) -> list:
    """Remove repeated and collinear points."""
    out = []
    for p in points:
        if out and out[-1][0] == p[0]:
            continue
        out.append(p)
        while len(out) >= 3:
            (t0, v0), (t1, v1), (t2, v2) = out[-3:]
            if (v1 - v0) * (t2 - t1) == (v2 - v1) * (t1 - t0):
                del out[-2]
            else:
                break
    return out


def thermo_integer(n: int) -> tuple:
    """Return the thermograph of an integer: a mast at n from t = -1."""
    v = Fraction(n)
    return (v, Fraction(-1), [(Fraction(-1), v)], [(Fraction(-1), v)])


def envelope(funcs: list, times: list) -> list:
    """Refine `times` with the crossing points of the linear pieces of `funcs`.

    So the largest and the smallest of them are linear between consecutive times.
    """
    out = set(times)
    for t0, t1 in itertools.pairwise(sorted(times)):
        vals0 = [f(t0) for f in funcs]
        vals1 = [f(t1) for f in funcs]
        for i, j in itertools.combinations(range(len(funcs)), 2):
            d0, d1 = vals0[i] - vals0[j], vals1[i] - vals1[j]
            if d0 * d1 < 0:
                out.add(t0 + (t1 - t0) * d0 / (d0 - d1))
    return sorted(out)


def _temperature(ls: Callable, rs: Callable, times: list) -> Fraction:
    """Return the temperature: the first time where the left scaffold meets the right one."""
    if ls(times[0]) < rs(times[0]):
        raise NoValueError
    for t0, t1 in itertools.pairwise(times):
        d0, d1 = ls(t0) - rs(t0), ls(t1) - rs(t1)
        if d0 <= 0:
            return t0
        if d1 <= 0:
            return t0 + (t1 - t0) * d0 / (d0 - d1)
    # beyond the last time the difference falls with slope -2
    t0 = times[-1]
    return t0 + (ls(t0) - rs(t0)) / 2


def thermograph_o(left: list, right: list) -> tuple:
    """Return the thermograph of {left | right} from the thermographs of the options."""
    if not left:
        msg = "left"
        raise InvalidInputError(msg)
    if not right:
        msg = "right"
        raise InvalidInputError(msg)
    lf = [lambda t, g=g: wall_at(g[3], t) - t for g in left]
    rf = [lambda t, g=g: wall_at(g[2], t) + t for g in right]
    top = max(g[1] for g in left + right)
    times = {Fraction(-1), max(top, Fraction(-1)) + 1}
    for g in left + right:
        times |= {t for t, _ in g[2] + g[3]}
    times = sorted(times)
    times = envelope(lf + rf, times)

    def ls(t: Fraction) -> Fraction:
        return max(f(t) for f in lf)

    def rs(t: Fraction) -> Fraction:
        return min(f(t) for f in rf)

    temp = _temperature(ls, rs, times)
    mast = ls(temp)
    lw = tidy([(t, ls(t)) for t in times if t < temp] + [(temp, mast)])
    rw = tidy([(t, rs(t)) for t in times if t < temp] + [(temp, mast)])
    if len(lw) > MAX_POINTS or len(rw) > MAX_POINTS:
        raise NoValueError
    for t, v in lw + rw:
        dy(t)
        dy(v)
    return (mast, temp, lw, rw)


def thermo_number_o(x: Fraction) -> tuple:
    """Return the thermograph of a number from its canonical form."""
    if x.denominator == 1:
        return thermo_integer(x.numerator)
    lo, hi = canonical_options_o(x)
    return thermograph_o([thermo_number_o(lo)], [thermo_number_o(hi)])


def parse_game(text: str) -> object:
    """Return a game text: a dyadic number, or '{a,b|c,d}' with game texts as options."""
    pos = 0

    def node() -> object:
        nonlocal pos
        if text[pos] != "{":
            end = pos
            while end < len(text) and text[end] not in ",|}":
                end += 1
            v = Fraction(text[pos:end])
            pos = end
            return v
        pos += 1
        sides: list = [[], []]
        side = 0
        while text[pos] != "}":
            if text[pos] == "|":
                side, pos = 1, pos + 1
                continue
            if text[pos] == ",":
                pos += 1
                continue
            sides[side].append(node())
        pos += 1
        return (sides[0], sides[1])

    g = node()
    if pos != len(text):
        msg = f"bad game text {text}"
        raise ValueError(msg)
    return g


def thermo_game_o(g: object) -> tuple:
    """Return the thermograph of a game tree (numbers by their canonical form)."""
    if isinstance(g, Fraction):
        return thermo_number_o(g)
    return thermograph_o([thermo_game_o(x) for x in g[0]], [thermo_game_o(x) for x in g[1]])


# ---------------------------------------------------------------- thermographs, route S
#
# Pointwise: the walls of G at one temperature t, from the walls of the options at t. The
# temperature is found by a binary search over the grid -1 + i / 2^GRID of the falling
# difference of the scaffolds, then by the linear piece between two grid points.

GRID = 16


def canonical_tree(x: Fraction) -> object:
    """Return the canonical form of a number as a game tree (integers stay leaves)."""
    if x.denominator == 1:
        return x
    lo, hi = canonical_options_o(x)
    return ([canonical_tree(lo)], [canonical_tree(hi)])


class Pointwise:
    """Pointwise walls of one game tree (numbers as canonical trees)."""

    def __init__(self, g: object) -> None:
        """Build the tree of options."""
        if isinstance(g, Fraction) and g.denominator != 1:
            g = canonical_tree(g)
        self.leaf = g if isinstance(g, Fraction) else None
        if self.leaf is None:
            if not g[0]:
                msg = "left"
                raise InvalidInputError(msg)
            if not g[1]:
                msg = "right"
                raise InvalidInputError(msg)
            self.left = [Pointwise(x) for x in g[0]]
            self.right = [Pointwise(x) for x in g[1]]
        self.temp = None
        self.mast = None

    def scaffolds(self, t: Fraction) -> tuple:
        """Return the left and right scaffold at t."""
        ls = max(x.walls(t)[1] - t for x in self.left)
        rs = min(x.walls(t)[0] + t for x in self.right)
        return ls, rs

    def solve(self) -> None:
        """Find the temperature and the mast."""
        if self.leaf is not None:
            self.temp, self.mast = Fraction(-1), self.leaf
            return
        h = Fraction(1, 2**GRID)

        def d(i: int) -> Fraction:
            ls, rs = self.scaffolds(-1 + i * h)
            return ls - rs

        if d(0) < 0:
            raise NoValueError
        hi = 1
        while d(hi) > 0:
            hi *= 2
        lo = 0
        if d(0) <= 0:
            hi = 0
        while hi - lo > 1:
            mid = (lo + hi) // 2
            if d(mid) > 0:
                lo = mid
            else:
                hi = mid
        if hi == 0:
            self.temp = Fraction(-1)
        else:
            d0, d1 = d(lo), d(hi)
            self.temp = -1 + lo * h + h * d0 / (d0 - d1)
        self.mast = self.scaffolds(self.temp)[0]

    def walls(self, t: Fraction) -> tuple:
        """(left wall, right wall) at t."""
        if self.temp is None:
            self.solve()
        if t >= self.temp:
            return (self.mast, self.mast)
        return self.scaffolds(t)
