"""Combinatorial game theory over `ricemath-cgt`.

The public functions come from the pyo3 module `pyrmathcgt._native_pyo3` when it is importable, else
from the ctypes layer over the C library. The error classes come from the same source as the
functions, so that `except pyrmathcgt.InvalidInputError` catches the errors of the functions.
"""

import importlib
from collections.abc import Callable
from types import ModuleType

from . import _errors
from ._errors import ErrorKind
from ._functions import FUNCTIONS, Dyadic
from ._native import LIB, LibraryNotFoundError


def _load_pyo3() -> ModuleType | None:
    """Return the pyo3 module, or None when it is not importable."""
    try:
        return importlib.import_module(f"{__name__}._native_pyo3")
    except ImportError:
        return None


_PYO3 = _load_pyo3()
_SOURCE: ModuleType = _errors if _PYO3 is None else _PYO3


def _pick(name: str) -> Callable[..., object]:
    """Return the public function `name` of the pyo3 module, else of the ctypes layer."""
    return FUNCTIONS[name] if _PYO3 is None else getattr(_PYO3, name)


CgtError = _SOURCE.CgtError
InvalidInputError = _SOURCE.InvalidInputError
NoValueError = _SOURCE.NoValueError
NullPointerError = _SOURCE.NullPointerError
PanicError = _SOURCE.PanicError
UnknownError = _SOURCE.UnknownError

birthday = _pick("birthday")
blue_red_string_value = _pick("blue_red_string_value")
canonical_options = _pick("canonical_options")
from_sign_expansion = _pick("from_sign_expansion")
green_graph_value = _pick("green_graph_value")
green_tree_value = _pick("green_tree_value")
hex_grundy = _pick("hex_grundy")
is_wythoff_p_position = _pick("is_wythoff_p_position")
lasker_nim_grundy = _pick("lasker_nim_grundy")
lasker_nim_is_p_position = _pick("lasker_nim_is_p_position")
misere_nim_is_p_position = _pick("misere_nim_is_p_position")
moore_nim_is_p_position = _pick("moore_nim_is_p_position")
nim_discrete_log = _pick("nim_discrete_log")
nim_inverse = _pick("nim_inverse")
nim_inverse_128 = _pick("nim_inverse_128")
nim_is_primitive = _pick("nim_is_primitive")
nim_order = _pick("nim_order")
nim_power = _pick("nim_power")
nim_power_128 = _pick("nim_power_128")
nim_product = _pick("nim_product")
nim_product_128 = _pick("nim_product_128")
nim_sqrt = _pick("nim_sqrt")
nim_square = _pick("nim_square")
nim_square_128 = _pick("nim_square_128")
nim_trace = _pick("nim_trace")
nim_winning_move = _pick("nim_winning_move")
octal_grundy = _pick("octal_grundy")
octal_period = _pick("octal_period")
sign_expansion = _pick("sign_expansion")
simplest_between = _pick("simplest_between")
staircase_nim_winning_move = _pick("staircase_nim_winning_move")
subtraction_grundy = _pick("subtraction_grundy")
subtraction_period = _pick("subtraction_period")
thermograph_of_number = _pick("thermograph_of_number")
wythoff_pair = _pick("wythoff_pair")
wythoff_winning_move = _pick("wythoff_winning_move")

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
