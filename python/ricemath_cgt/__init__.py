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
]
__all__ += list(FUNCTIONS)
