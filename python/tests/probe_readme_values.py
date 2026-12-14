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
    "c.nim_discrete_log(0,1)", "c.nim_discrete_log(2,1)", "c.nim_discrete_log(2,2)", "c.nim_discrete_log(1,2)",
    "c.nim_discrete_log(2,3)", "c.nim_discrete_log(3,2)", "c.nim_is_primitive(3)", "c.nim_is_primitive(4)",
    "c.nim_sqrt(2**64-1)", "c.nim_power(2,2**64-1)", "c.nim_order(2**64-1)", "c.nim_power_128(0,0)",
    "c.nim_product_128(2**128,1)", "c.nim_inverse(2**64-1)", "c.nim_winning_move([3,4,5])",
    "c.nim_winning_move([2**64])", "c.moore_nim_is_p_position([1,2,3],2**32)", "c.moore_nim_is_p_position([1,1],1)",
    "c.misere_nim_is_p_position([])", "c.misere_nim_is_p_position([1])", "c.misere_nim_is_p_position([2,1])",
    "c.staircase_nim_winning_move([])", "c.lasker_nim_grundy(2**64-1)", "c.lasker_nim_grundy(0)",
    "c.lasker_nim_is_p_position([])", "c.green_graph_value([0,1,2])", "c.green_graph_value([0,5])",
    "c.green_graph_value([0,1])", "c.green_tree_value([0,0,0])", "c.green_tree_value([0,1,2])",
    "c.blue_red_string_value([])", "c.blue_red_string_value([0,0,1,1])", "c.blue_red_string_value([1]*70)",
    "c.birthday(D(0,0))", "c.birthday(D(-3,2))", "c.birthday(D(2,1))", "c.sign_expansion(D(-3,2),[0]*8)",
    "c.from_sign_expansion([])", "c.from_sign_expansion([1]*70)", "c.from_sign_expansion([1,1,1])",
    "c.simplest_between(D(1,2),None)", "c.simplest_between(None,D(-1,0))", "c.simplest_between(D(1,63),None)",
    "c.simplest_between(D(0,0),D(1,1))", "c.canonical_options(D(2,1))", "c.canonical_options(D(1,63))",
    "c.canonical_options(D(-3,2))", "c.thermograph_of_number(D(1,63))", "c.thermograph_of_number(D(0,0))",
    "c.thermograph_of_number(D(1,1))", "c.wythoff_pair(2**64-1)", "c.wythoff_pair(2**40)", "c.wythoff_pair(1)",
    "c.wythoff_winning_move(0,0)", "c.wythoff_winning_move(2**64-1,2**64-1)", "c.wythoff_winning_move(3,5)",
    "c.is_wythoff_p_position(2**64-1,2**64-2)", "c.nim_product(2**64-1,2**64-1)",
]:
    t(s)

for name, args, n in [
    ("octal_grundy", ("0.77",), 3), ("octal_grundy", ("0.x",), 3), ("octal_grundy", ("",), 3),
    ("octal_grundy", ("0.8",), 3), ("octal_period", ("0.7",), 100), ("octal_period", ("0.6",), 100),
    ("hex_grundy", ("4.4",), 3), ("hex_grundy", ("9",), 3), ("hex_grundy", ("4.4",), 3),
    ("subtraction_grundy", ([1, 2, 65],), 3), ("subtraction_grundy", ([2, 1],), 3),
    ("octal_grundy", ("0.77",), 10**6), ("subtraction_grundy", ([1, 2],), 10**6),
]:
    out = [0] * n
    try:
        r = getattr(c, name)(*args, out)
        print(name, args, n, "->", r, out[:8])
    except Exception as e:
        print(name, args, n, "!!", type(e).__name__, getattr(e, "name", None), getattr(e, "reason", None), getattr(e, "position", None))
