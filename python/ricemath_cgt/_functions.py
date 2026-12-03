"""The public functions, made from one table by one factory."""

import ctypes as c
import inspect
from collections.abc import Callable, Sequence
from dataclasses import dataclass

from ._errors import check
from ._native import CU128, LIB, CDyadic, ErrorDetail


@dataclass(frozen=True)
class Dyadic:
    """The dyadic rational `num / 2**exp`, in lowest terms."""

    num: int
    exp: int


_Output = CDyadic | CU128 | c.c_uint64 | c.c_int32

_MASK = (1 << 64) - 1
_LIMITS = {"u64": 64, "u32": 32, "u128": 128}
_ARRAYS = {"bits": c.c_uint8, "u32s": c.c_uint32}


def _scalar(value: int, kind: str) -> list[int]:
    """Return the C arguments of an unsigned integer; a 128-bit value gives two halves."""
    if not isinstance(value, int) or not 0 <= value < 1 << _LIMITS[kind]:
        message = f"expected an integer of {_LIMITS[kind]} bits without sign, got {value!r}"
        raise ValueError(message)
    return [value & _MASK, value >> 64] if kind == "u128" else [value]


def _array(values: Sequence[int], kind: str) -> list[object]:
    """Return the C arguments of an array: a pointer and a length."""
    return [(_ARRAYS[kind] * len(values))(*values), len(values)]


def _out(kind: str) -> _Output:
    """Make a new output place for the kind of result."""
    return {"u64": c.c_uint64, "bool": c.c_int32, "dyadic": CDyadic, "u128": CU128}[kind]()


def _result(out: _Output) -> Dyadic | int | bool:
    """Convert the filled output place to a Python value."""
    if isinstance(out, CDyadic):
        return Dyadic(out.num, out.exp)
    if isinstance(out, CU128):
        return out.lo | out.hi << 64
    if isinstance(out, c.c_int32):
        return bool(out.value)
    return out.value


# name, parameter names in C order with their kinds, result kind, one line of documentation.
TABLE: tuple[tuple[str, tuple[tuple[str, str], ...], str, str], ...] = (
    ("nim_product", (("a", "u64"), ("b", "u64")), "u64", "The nim product of two nimbers."),
    ("nim_square", (("a", "u64"),), "u64", "The nim square of a nimber."),
    ("nim_power", (("a", "u64"), ("e", "u64")), "u64", "The nimber `a` to the power `e`."),
    ("nim_inverse", (("a", "u64"),), "u64", "The nim inverse of a nonzero nimber."),
    ("nim_sqrt", (("a", "u64"),), "u64", "The nim square root."),
    ("nim_trace", (("a", "u64"),), "u64", "The trace of a nimber over the field of 2."),
    ("nim_order", (("a", "u64"),), "u64", "The multiplicative order of a nonzero nimber."),
    ("nim_discrete_log", (("base", "u64"), ("a", "u64")), "u64", "The discrete logarithm."),
    ("nim_is_primitive", (("a", "u64"),), "bool", "Whether the nimber generates the group."),
    ("nim_product_128", (("a", "u128"), ("b", "u128")), "u128", "The 128-bit nim product."),
    ("nim_square_128", (("a", "u128"),), "u128", "The 128-bit nim square."),
    ("nim_power_128", (("a", "u128"), ("e", "u128")), "u128", "The 128-bit nim power."),
    ("nim_inverse_128", (("a", "u128"),), "u128", "The 128-bit nim inverse."),
    ("blue_red_string_value", (("blue", "bits"),), "dyadic", "The value of a Blue-Red string."),
    ("green_tree_value", (("parent", "u32s"),), "u64", "The nimber of a Green Hackenbush tree."),
    ("green_graph_value", (("edges", "u32s"),), "u64", "The nimber of a Green graph (flat pairs)."),
)


def _make(row: tuple[str, tuple[tuple[str, str], ...], str, str]) -> Callable[..., object]:
    """Make one public function from a row of the table."""
    name, params, result, doc = row
    cfunction = getattr(LIB, f"rm_cgt_{name}")
    signature = inspect.Signature(
        [inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD) for p, _ in params],
    )

    def function(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        cargs: list[object] = []
        for pname, pkind in params:
            value = bound.arguments[pname]
            cargs += _array(value, pkind) if pkind in _ARRAYS else _scalar(value, pkind)
        out, detail = _out(result), ErrorDetail()
        check(cfunction(*cargs, c.byref(out), c.byref(detail)), detail)
        return _result(out)

    function.__name__ = function.__qualname__ = name
    function.__doc__ = doc
    function.__signature__ = signature  # type: ignore[attr-defined]
    return function


FUNCTIONS = {row[0]: _make(row) for row in TABLE}
