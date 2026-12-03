"""Combinatorial game theory over the C library of `ricemath-cgt`, with ctypes only."""

from ._errors import (
    CgtError,
    ErrorKind,
    InvalidInputError,
    NoValueError,
    NullPointerError,
    PanicError,
    UnknownError,
)
from ._functions import FUNCTIONS, Dyadic
from ._native import LIB, LibraryNotFoundError

blue_red_string_value = FUNCTIONS["blue_red_string_value"]
green_graph_value = FUNCTIONS["green_graph_value"]
green_tree_value = FUNCTIONS["green_tree_value"]
nim_discrete_log = FUNCTIONS["nim_discrete_log"]
nim_inverse = FUNCTIONS["nim_inverse"]
nim_inverse_128 = FUNCTIONS["nim_inverse_128"]
nim_is_primitive = FUNCTIONS["nim_is_primitive"]
nim_order = FUNCTIONS["nim_order"]
nim_power = FUNCTIONS["nim_power"]
nim_power_128 = FUNCTIONS["nim_power_128"]
nim_product = FUNCTIONS["nim_product"]
nim_product_128 = FUNCTIONS["nim_product_128"]
nim_sqrt = FUNCTIONS["nim_sqrt"]
nim_square = FUNCTIONS["nim_square"]
nim_square_128 = FUNCTIONS["nim_square_128"]
nim_trace = FUNCTIONS["nim_trace"]

nim_winning_move = FUNCTIONS["nim_winning_move"]
misere_nim_is_p_position = FUNCTIONS["misere_nim_is_p_position"]
moore_nim_is_p_position = FUNCTIONS["moore_nim_is_p_position"]
staircase_nim_winning_move = FUNCTIONS["staircase_nim_winning_move"]
lasker_nim_grundy = FUNCTIONS["lasker_nim_grundy"]
lasker_nim_is_p_position = FUNCTIONS["lasker_nim_is_p_position"]
octal_grundy = FUNCTIONS["octal_grundy"]
octal_period = FUNCTIONS["octal_period"]
hex_grundy = FUNCTIONS["hex_grundy"]
subtraction_grundy = FUNCTIONS["subtraction_grundy"]
subtraction_period = FUNCTIONS["subtraction_period"]
birthday = FUNCTIONS["birthday"]
simplest_between = FUNCTIONS["simplest_between"]
sign_expansion = FUNCTIONS["sign_expansion"]
from_sign_expansion = FUNCTIONS["from_sign_expansion"]
canonical_options = FUNCTIONS["canonical_options"]
thermograph_of_number = FUNCTIONS["thermograph_of_number"]
wythoff_pair = FUNCTIONS["wythoff_pair"]
is_wythoff_p_position = FUNCTIONS["is_wythoff_p_position"]
wythoff_winning_move = FUNCTIONS["wythoff_winning_move"]

__version__ = LIB.rm_cgt_version().decode()
__all__ = [
    "CgtError",
    "Dyadic",
    "ErrorKind",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
    "__version__",
    "birthday",
    "blue_red_string_value",
    "canonical_options",
    "from_sign_expansion",
    "green_graph_value",
    "green_tree_value",
    "hex_grundy",
    "is_wythoff_p_position",
    "lasker_nim_grundy",
    "lasker_nim_is_p_position",
    "misere_nim_is_p_position",
    "moore_nim_is_p_position",
    "nim_discrete_log",
    "nim_inverse",
    "nim_inverse_128",
    "nim_is_primitive",
    "nim_order",
    "nim_power",
    "nim_power_128",
    "nim_product",
    "nim_product_128",
    "nim_sqrt",
    "nim_square",
    "nim_square_128",
    "nim_trace",
    "nim_winning_move",
    "octal_grundy",
    "octal_period",
    "sign_expansion",
    "simplest_between",
    "staircase_nim_winning_move",
    "subtraction_grundy",
    "subtraction_period",
    "thermograph_of_number",
    "wythoff_pair",
    "wythoff_winning_move",
]
