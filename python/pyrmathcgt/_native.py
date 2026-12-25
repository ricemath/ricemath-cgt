"""Load the C library of `capi/` and describe its structs and functions for ctypes."""

import ctypes as c
import importlib.util
import os
import sys
from pathlib import Path

ENV = "RICEMATH_CGT_LIB"


class LibraryNotFoundError(OSError):
    """The C library is in none of the three places that `load` looks."""


class ErrorDetail(c.Structure):
    """Mirror of `rm_cgt_error_detail`."""

    _fields_ = (
        ("code", c.c_int32),
        ("set", c.c_uint32),
        ("expected", c.c_uint64),
        ("found", c.c_uint64),
        ("index", c.c_uint64),
        ("expected_value", c.c_double),
        ("found_value", c.c_double),
        ("field", c.c_char * 32),
        ("reason", c.c_char * 128),
    )


class CDyadic(c.Structure):
    """Mirror of `rm_cgt_dyadic`."""

    _fields_ = (("num", c.c_int64), ("exp", c.c_uint32))


class CU128(c.Structure):
    """Mirror of `rm_cgt_u128`."""

    _fields_ = (("lo", c.c_uint64), ("hi", c.c_uint64))


class CPair(c.Structure):
    """Mirror of `rm_cgt_pair`."""

    _fields_ = (("found", c.c_int32), ("a", c.c_uint64), ("b", c.c_uint64))


# Kinds of C argument: a name maps to its ctypes type.
U64, U32, I32, USIZE = c.c_uint64, c.c_uint32, c.c_int32, c.c_size_t
P_U64, P_U32, P_U8, P_I8 = (c.POINTER(t) for t in (U64, U32, c.c_uint8, c.c_int8))
P_DYADIC, P_TEXT = c.POINTER(CDyadic), c.c_char_p
P_I32, P_USIZE = c.POINTER(I32), c.POINTER(USIZE)
P_U128, P_PAIR, P_DETAIL = c.POINTER(CU128), c.POINTER(CPair), c.POINTER(ErrorDetail)

# Every C function in the export order of `capi/src/lib.rs`: outputs and `detail` last.
PROTOTYPES: dict[str, tuple[object, ...]] = {
    "rm_cgt_nim_product": (U64, U64, P_U64, P_DETAIL),
    "rm_cgt_nim_square": (U64, P_U64, P_DETAIL),
    "rm_cgt_nim_power": (U64, U64, P_U64, P_DETAIL),
    "rm_cgt_nim_inverse": (U64, P_U64, P_DETAIL),
    "rm_cgt_nim_sqrt": (U64, P_U64, P_DETAIL),
    "rm_cgt_nim_trace": (U64, P_U64, P_DETAIL),
    "rm_cgt_nim_order": (U64, P_U64, P_DETAIL),
    "rm_cgt_wythoff_pair": (U64, P_PAIR, P_DETAIL),
    "rm_cgt_is_wythoff_p_position": (U64, U64, P_I32, P_DETAIL),
    "rm_cgt_wythoff_winning_move": (U64, U64, P_PAIR, P_DETAIL),
    "rm_cgt_birthday": (P_DYADIC, P_U64, P_DETAIL),
    "rm_cgt_nim_winning_move": (P_U64, USIZE, c.c_void_p, P_DETAIL),
    "rm_cgt_misere_nim_is_p_position": (P_U64, USIZE, P_I32, P_DETAIL),
    "rm_cgt_moore_nim_is_p_position": (P_U64, USIZE, U32, P_I32, P_DETAIL),
    "rm_cgt_subtraction_grundy": (P_U32, USIZE, P_U32, USIZE, P_DETAIL),
    "rm_cgt_subtraction_period": (P_U32, USIZE, c.c_void_p, P_DETAIL),
    "rm_cgt_octal_grundy": (P_TEXT, P_U32, USIZE, P_DETAIL),
    "rm_cgt_octal_period": (P_TEXT, P_U32, USIZE, c.c_void_p, P_DETAIL),
    "rm_cgt_blue_red_string_value": (P_U8, USIZE, P_DYADIC, P_DETAIL),
    "rm_cgt_green_tree_value": (P_U32, USIZE, P_U64, P_DETAIL),
    "rm_cgt_simplest_between": (I32, P_DYADIC, I32, P_DYADIC, P_DYADIC, P_DETAIL),
    "rm_cgt_sign_expansion": (P_DYADIC, P_I8, USIZE, P_USIZE, P_DETAIL),
    "rm_cgt_from_sign_expansion": (P_I8, USIZE, P_DYADIC, P_DETAIL),
    "rm_cgt_canonical_options": (P_DYADIC, c.c_void_p, P_DETAIL),
    "rm_cgt_thermograph_of_number": (P_DYADIC, c.c_void_p, P_DETAIL),
    "rm_cgt_green_graph_value": (P_U32, USIZE, P_U64, P_DETAIL),
    "rm_cgt_nim_discrete_log": (U64, U64, P_U64, P_DETAIL),
    "rm_cgt_nim_is_primitive": (U64, P_I32, P_DETAIL),
    "rm_cgt_nim_product_128": (U64, U64, U64, U64, P_U128, P_DETAIL),
    "rm_cgt_nim_square_128": (U64, U64, P_U128, P_DETAIL),
    "rm_cgt_nim_power_128": (U64, U64, U64, U64, P_U128, P_DETAIL),
    "rm_cgt_nim_inverse_128": (U64, U64, P_U128, P_DETAIL),
    "rm_cgt_staircase_nim_winning_move": (P_U64, USIZE, c.c_void_p, P_DETAIL),
    "rm_cgt_lasker_nim_grundy": (U64, P_U64, P_DETAIL),
    "rm_cgt_lasker_nim_is_p_position": (P_U64, USIZE, P_I32, P_DETAIL),
    "rm_cgt_hex_grundy": (P_TEXT, P_U32, USIZE, P_DETAIL),
}
# The fixed functions: result type and arguments.
FIXED: dict[str, tuple[object, tuple[object, ...]]] = {
    "rm_cgt_error_kind": (I32, (I32,)),
    "rm_cgt_error_kind_name": (c.c_char_p, (I32,)),
    "rm_cgt_version": (c.c_char_p, ()),
}


def library_name() -> str:
    """Return the file name of the C library on this platform."""
    if sys.platform == "win32":
        return "ricemath_cgt_capi.dll"
    suffix = ".dylib" if sys.platform == "darwin" else ".so"
    return f"libricemath_cgt_capi{suffix}"


def module_file() -> Path | None:
    """Return the file of the pyo3 module, found without importing it, or None."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    return Path(spec.origin) if spec is not None and spec.origin else None


def load() -> c.CDLL:
    """Open `RICEMATH_CGT_LIB`, else `_lib/`, else `target/release`, else the pyo3 module file."""
    name = library_name()
    bundled = Path(__file__).resolve().parent / "_lib" / name
    default = Path(__file__).resolve().parents[2] / "target" / "release" / name
    given = os.environ.get(ENV)
    module = module_file()
    if given:
        path = Path(given)
    elif bundled.is_file():
        path = bundled
    elif default.is_file() or module is None:
        path = default
    else:
        path = module
    if not path.is_file():
        message = (
            f"library not found: {ENV}={given!r}, package library {bundled}, "
            f"default {default} or pyo3 module file {module}"
        )
        raise LibraryNotFoundError(message)
    lib = c.CDLL(str(path))
    for name, args in PROTOTYPES.items():
        function = getattr(lib, name)
        function.restype, function.argtypes = I32, list(args)
    for name, (result, args) in FIXED.items():
        function = getattr(lib, name)
        function.restype, function.argtypes = result, list(args)
    return lib


LIB = load()
