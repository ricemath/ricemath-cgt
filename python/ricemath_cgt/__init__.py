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

globals().update(FUNCTIONS)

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
    "nim_product",
    "nim_square",
    "nim_power",
    "nim_inverse",
    "nim_sqrt",
    "nim_trace",
    "nim_order",
    "nim_discrete_log",
    "nim_is_primitive",
    "nim_product_128",
    "nim_square_128",
    "nim_power_128",
    "nim_inverse_128",
    "blue_red_string_value",
    "green_tree_value",
    "green_graph_value",
]
