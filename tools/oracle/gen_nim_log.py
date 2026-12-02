"""Generate exact nimber logarithms; stop when independent routes disagree."""

import argparse
import functools
import importlib.util
import math
import pathlib
import platform
from collections.abc import Iterator

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
SPEC = importlib.util.spec_from_file_location("formulas", HERE / "formulas.py")
if SPEC is None or SPEC.loader is None:
    message = "cannot load formulas.py"
    raise SystemExit(message)
F = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(F)
# Cache only arithmetic values; both oracle methods remain independent.
F.nim_mul_o = functools.lru_cache(maxsize=65536)(F.nim_mul_o)
F.nim_order_o = functools.cache(F.nim_order_o)
U64 = (1 << 64) - 1


def prime_log(base: int, target: int, prime: int) -> int:
    """Solve a prime subgroup by baby-step giant-step with route O products."""
    width = math.isqrt(prime - 1) + 1
    babies, value = {}, 1
    for exponent in range(width):
        babies[value] = exponent
        value = F.nim_mul_o(value, base)
    step = F.nim_pow_o(base, (-width) % prime)
    for giant in range(width):
        if target in babies:
            exponent = giant * width + babies[target]
            if exponent < prime:
                return exponent
        target = F.nim_mul_o(target, step)
    raise F.NoValueError


def logarithm(base: int, target: int) -> int:
    """Apply Pohlig-Hellman and integer CRT; verify subgroup membership."""
    if base == 0:
        name = "base"
        raise F.InvalidInputError(name)
    if target == 0:
        name = "a"
        raise F.InvalidInputError(name)
    order, exponent = F.nim_order_o(base), 0
    for prime in F.PRIMES64:
        if order % prime == 0:
            cofactor = order // prime
            residue = prime_log(F.nim_pow_o(base, cofactor),
                                F.nim_pow_o(target, cofactor), prime)
            exponent += residue * cofactor * pow(cofactor, -1, prime)
    exponent %= order
    if F.nim_pow_o(base, exponent) != target:
        raise F.NoValueError
    return exponent


def brute_powers(base: int) -> dict[int, int]:
    """Enumerate a subfield cycle using only the independent route S product."""
    table, value = {}, 1
    while value not in table:
        table[value] = len(table)
        value = F.nim_mul_s(value, base)
    return table


def log_row(case: str, base: int, target: int) -> list[str]:
    """Check success, minimality and errors against independent powers."""
    error, output = "-", "-"
    try:
        exponent = logarithm(base, target)
        assert F.nim_pow_s(base, exponent) == target
        assert exponent < F.nim_order_o(base)
        output = str(exponent)
    except F.InvalidInputError as exc:
        error = f"InvalidInput:{exc.args[0]}"
    except F.NoValueError:
        error = "NoValue"
        assert F.nim_pow_s(target, F.nim_order_o(base)) != 1
    if error.startswith("InvalidInput:"):
        assert error == ("InvalidInput:base" if base == 0 else "InvalidInput:a")
        assert base == 0 or target == 0
    if 0 < base < 256:
        expected = brute_powers(base).get(target)
        assert output == ("-" if expected is None else str(expected))
    return ["nim_discrete_log", case, f"{base};{target}", error, output, output]


def seeded_values() -> Iterator[int]:
    """Yield deterministic full-width xorshift inputs from a fixed seed."""
    state = 20261201
    while True:
        state ^= (state << 13) & U64
        state ^= state >> 7
        state ^= (state << 17) & U64
        yield state


def main() -> None:
    """Write deterministic fixtures after all cross-checks pass."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    values = iter(seeded_values())
    bases = [1, 2, 3, 16, 255, 256, 65535, 65536, (1 << 32) - 1]
    bases += [1 << (1 << k) for k in range(6)]
    bases += [next(values) or 1 for _ in range(7)]
    rows = []
    for index, base in enumerate(bases):
        exponent = next(values)
        rows.append(log_row(f"power-{index}", base, F.nim_pow_s(base, exponent)))
    for index, base in enumerate([1, 2, 256, 1 << 32, bases[-1]]):
        rows.append(log_row(f"unit-{index}", base, 1))
        rows.append(log_row(f"base-{index}", base, base))
    for index, (base, target) in enumerate([(0, 0), (0, 1), (1, 0), (2, 0),
                                            (1, 2), (2, 4), (256, 1 << 32)]):
        rows.append(log_row(f"edge-{index}", base, target))
    for index, base in enumerate([0, 1, 2, *bases[-7:]]):
        primitive = base != 0 and F.nim_order_o(base) == U64
        if base:
            assert F.nim_order_check_s(base, F.nim_order_o(base))
        output = str(primitive).lower()
        rows.append(["nim_is_primitive", f"primitive-{index}", str(base), "-", output, output])
    header = [(f"# generator: tools/oracle/gen_nim_log.py 1.0; python {platform.python_version()};"
              f" mpmath {F.mp.__version__}; date {date}"),
              "# exact integers and booleans; args separated by ; ; errors have - outputs",
              "# O: Pohlig-Hellman; X: independent powers and subfield cycle tables",
              "# function\tcase\targs\terror\to\tx"]
    path = ROOT / "tests" / "data" / "nim_log.tsv"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join([*header, *("\t".join(row) for row in rows)]) + "\n",
                    encoding="utf-8")
    print(f"nim_log: {len(rows)} rows; all independent checks passed")


if __name__ == "__main__":
    main()
