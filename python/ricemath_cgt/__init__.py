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
    "blue_red_string_value",
    "green_graph_value",
    "green_tree_value",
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
]
