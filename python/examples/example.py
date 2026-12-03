"""Print exact results in the same formats as the C library example."""

import sys

import ricemath_cgt as cgt

sys.stdout.write(f"nim_product(16, 16): {cgt.nim_product(16, 16)}\n")
sys.stdout.write(f"nim_inverse(2): {cgt.nim_inverse(2)}\n")
values = [0] * 8
cgt.subtraction_grundy([1, 2], values)
sys.stdout.write("subtraction_grundy({1, 2}):" + "".join(f" {v}" for v in values) + "\n")
cycle = cgt.octal_period("0.77", [0] * 400)
assert cycle is not None
start, period = cycle
sys.stdout.write(f"octal_period(0.77): {start} {period}\n")
pair = cgt.wythoff_pair(10)
assert pair is not None
a, b = pair
sys.stdout.write(f"wythoff_pair(10): {a} {b}\n")
value = cgt.blue_red_string_value([1, 0, 1])
sys.stdout.write(f"blue_red_string_value({{1, 0, 1}}): {value.num}/2^{value.exp}\n")
value = cgt.simplest_between(cgt.Dyadic(1, 2), cgt.Dyadic(3, 2))
sys.stdout.write(f"simplest_between(1/4, 3/4): {value.num}/2^{value.exp}\n")
mast, temperature, _, _ = cgt.thermograph_of_number(cgt.Dyadic(3, 2))
sys.stdout.write(
    f"thermograph_of_number(3/4): mast {mast.num}/2^{mast.exp} "
    f"temperature {temperature.num}/2^{temperature.exp}\n"
)
try:
    cgt.simplest_between(cgt.Dyadic(3, 0), cgt.Dyadic(3, 0))
except cgt.InvalidInputError as error:
    sys.stdout.write(
        f"error: code {error.status} kind {error.kind} {error.kind_name} "
        f"position {error.position} ({error.name})\n"
    )
