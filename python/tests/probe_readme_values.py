"""Print real values for the README (helper of the author)."""

import sys

sys.path.insert(0, "python")
import pyrmathcgt as c

D = c.Dyadic


def t(s):
    try:
        print(s, "->", repr(eval(s, {"c": c, "D": D})))
    except Exception as e:
        print(s, "!!", type(e).__name__, getattr(e, "name", None), getattr(e, "reason", None), getattr(e, "position", None))


for s in [
    "c.nim_product(3,5)", "c.nim_square(2)", "c.nim_power(2,3)", "c.nim_inverse(2)", "c.nim_inverse(0)",
    "c.nim_sqrt(4)", "c.nim_trace(5)", "c.nim_order(2)", "c.nim_order(0)", "c.nim_discrete_log(2,3)",
    "c.nim_discrete_log(2,0)", "c.nim_is_primitive(2)", "c.nim_is_primitive(0)",
    "c.nim_product_128(2**64,2**64)", "c.nim_square_128(2**64)", "c.nim_power_128(2**64,3)",
    "c.nim_inverse_128(2**64)", "c.nim_inverse_128(0)", "c.nim_product(2**64,1)", "c.nim_product(-1,1)",
    "c.nim_product('a',1)", "c.nim_product(1)",
    "c.blue_red_string_value([1,0,1])", "c.blue_red_string_value([2])", "c.green_tree_value([0,0,1])",
    "c.green_tree_value([5])", "c.green_tree_value([])", "c.green_graph_value([0,1,1,2,2,0])",
    "c.green_graph_value([0,0])", "c.nim_winning_move([3,4,5])", "c.nim_winning_move([1,1])",
    "c.misere_nim_is_p_position([1,1])", "c.moore_nim_is_p_position([1,2,3],2)",
    "c.moore_nim_is_p_position([1],0)", "c.staircase_nim_winning_move([1,2,3])",
    "c.staircase_nim_winning_move([0,2,0])", "c.lasker_nim_grundy(5)", "c.lasker_nim_is_p_position([4,4])",
    "c.birthday(D(3,2))", "c.birthday(D(1,63))", "c.simplest_between(D(1,2),D(3,2))",
    "c.simplest_between(None,None)", "c.simplest_between(D(1,0),D(1,0))", "c.from_sign_expansion([1,-1])",
    "c.from_sign_expansion([2])", "c.canonical_options(D(3,2))", "c.canonical_options(D(0,0))",
    "c.thermograph_of_number(D(3,2))", "c.thermograph_of_number(D(3,4))", "c.wythoff_pair(10)",
    "c.wythoff_pair(0)", "c.wythoff_pair(10**30)", "c.is_wythoff_p_position(16,26)",
    "c.wythoff_winning_move(5,9)", "c.wythoff_winning_move(16,26)", "c.subtraction_period([1,2])",
    "c.subtraction_period([])", "c.subtraction_period([0])", "c.nim_trace(0)", "c.nim_sqrt(0)",
    "c.nim_power(0,0)",
]:
    t(s)

for name, args, n in [
    ("subtraction_grundy", ([1, 2],), 8), ("subtraction_grundy", ([],), 8), ("subtraction_grundy", ([0],), 8),
    ("octal_grundy", ("0.77",), 8), ("octal_grundy", ("9",), 8), ("octal_grundy", ("0.7",), 0),
    ("octal_period", ("0.77",), 200), ("octal_period", ("0.77",), 5), ("hex_grundy", ("4.4",), 8),
    ("sign_expansion", (D(3, 2),), 8), ("sign_expansion", (D(3, 2),), 1),
]:
    out = [0] * n
    try:
        r = getattr(c, name)(*args, out)
        print(name, args, n, "->", r, out[:8])
    except Exception as e:
        print(name, args, n, "!!", type(e).__name__, e.name, e.reason, e.position)
try:
    c.simplest_between(D(3, 2), D(1, 2))
except c.CgtError as e:
    print("sb", type(e).__name__, e.name, e.reason, e.position, e.kind_name, e.status)
