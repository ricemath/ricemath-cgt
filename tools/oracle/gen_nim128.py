"""Generate exact 128-bit nimbers with mex and field-law certificates."""
import argparse
import functools
import importlib.util
import pathlib
import platform

MASK = (1 << 128) - 1


# Load a private oracle module so its default field width can be configured here.
spec = importlib.util.spec_from_file_location(
    "formulas", pathlib.Path(__file__).resolve().with_name("formulas.py"))
if spec is None or spec.loader is None:
    message = "cannot load formulas.py"
    raise SystemExit(message)
formulas = importlib.util.module_from_spec(spec)
spec.loader.exec_module(formulas)
# Reuse the recursive half split at width 128, including recursive cache hits.
formulas.nim_mul_o.__defaults__ = (128,)
product = functools.lru_cache(maxsize=65536)(formulas.nim_mul_o)
vars(formulas).update(nim_mul_o=product)
power = formulas.nim_pow_o

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--date", required=True)
date = parser.parse_args().date
mex = formulas.mex_table(64)
for a in range(64):
    for b in range(64):
        assert mex[a][b] == product(a, b)
# Preserve the seeded sequence; 66 case draws plus 3 draws for each of 128 rows.
state, samples = 20261201, []
for _ in range(450):
    state = (state * 47026247687942121848144207491837523525 + 1) & MASK
    samples.append(state)
draw = iter(samples).__next__
edges = [0, 1, 1 << 63, 1 << 64, 1 << 127, MASK]
cases = [("product", [a, b]) for a in edges for b in edges]
cases += [("product", [draw(), draw()]) for _ in range(16)]
cases += [("square", [a]) for a in edges + [draw() for _ in range(16)]]
cases += [("power", [a, e]) for a in edges for e in (0, 1, 2, MASK - 1, MASK)]
cases += [("inverse", [a]) for a in edges + [draw() for _ in range(18)]]
rows = []
for index, (operation, args) in enumerate(cases):
    a, b, c = draw(), draw(), draw()
    assert product(product(a, b), c) == product(a, product(b, c))
    assert product(a, b ^ c) == product(a, b) ^ product(a, c)
    assert not a or product(a, power(a, MASK - 1)) == 1
    value, error, x = "-", "-", "-"
    if operation == "inverse" and args[0] == 0:
        error = "InvalidInput:a"
    else:
        value = str(product(*args) if operation == "product" else
                    product(args[0], args[0]) if operation == "square" else
                    power(*args) if operation == "power" else power(args[0], MASK - 1))
        if operation == "product" and max(args) < 64:
            x = str(mex[args[0]][args[1]])
    rows.append(f"nim_{operation}_128\tc{index}\t{';'.join(map(str, args))}"
                f"\t{error}\t{value}\t{x}")
header = (f"# generator: tools/oracle/gen_nim128.py 1.0; python {platform.python_version()}; "
          f"mpmath unused; date {date}; integers; args ;, errors -; x=mex or -\n"
          "# function\tcase\targs\terror\to\tx\n")
path = pathlib.Path(__file__).resolve().parents[2] / "tests/data/nim128.tsv"
path.write_text(header + "\n".join(rows) + "\n", encoding="utf-8")
