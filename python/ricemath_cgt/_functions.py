"""The public functions, made from one table by one factory."""

import ctypes as c
import inspect
from collections.abc import Callable, Sequence
from dataclasses import dataclass

from ._errors import check
from ._native import CU128, LIB, CDyadic, CPair, ErrorDetail


@dataclass(frozen=True)
class Dyadic:
    """The dyadic rational `num / 2**exp`, in lowest terms."""

    num: int
    exp: int


class _Move(c.Structure):
    """C move layout: index and token count."""

    _fields_ = (("found", c.c_int32), ("heap", c.c_size_t), ("size", c.c_uint64))


class _Period(c.Structure):
    """C period layout: start and period length."""

    _fields_ = (("found", c.c_int32), ("start", c.c_size_t), ("period", c.c_size_t))


class _Options(c.Structure):
    """C canonical options layout."""

    _fields_ = (
        ("has_left", c.c_int32),
        ("has_right", c.c_int32),
        ("left", CDyadic),
        ("right", CDyadic),
    )


class _Graph(c.Structure):
    """C thermograph layout, including both fixed-capacity walls."""

    _fields_ = (
        ("mast", CDyadic),
        ("temperature", CDyadic),
        ("left_len", c.c_size_t),
        ("right_len", c.c_size_t),
        ("left", (CDyadic * 2) * 32),
        ("right", (CDyadic * 2) * 32),
    )


_Output = (
    CDyadic
    | CU128
    | CPair
    | _Move
    | _Period
    | _Options
    | _Graph
    | c.c_uint64
    | c.c_int32
    | c.c_size_t
)

_MASK = (1 << 64) - 1
_LIMITS = {"u64": 64, "u32": 32, "u128": 128}
_ARRAYS = {"bits": c.c_uint8, "u32s": c.c_uint32, "heaps": c.c_uint64, "signs": c.c_int8}


def _scalar(value: int, kind: str) -> list[int]:
    """Return the C arguments of an unsigned integer; a 128-bit value gives two halves."""
    if not isinstance(value, int) or not 0 <= value < 1 << _LIMITS[kind]:
        message = f"expected an integer of {_LIMITS[kind]} bits without sign, got {value!r}"
        raise ValueError(message)
    return [value & _MASK, value >> 64] if kind == "u128" else [value]


def _array(values: Sequence[int], kind: str) -> list[object]:
    """Return the C arguments of an array: a pointer and a length."""
    if kind in {"heaps", "u32s", "signs"}:
        for value in values:
            if kind == "signs":
                if not isinstance(value, int) or not -128 <= value <= 127:
                    message = "expected signed bytes"
                    raise ValueError(message)
            else:
                _scalar(value, "u64" if kind == "heaps" else "u32")
    return [(_ARRAYS[kind] * len(values))(*values), len(values)]


def _out(kind: str) -> _Output:
    """Make a new output place for the kind of result."""
    return {
        "u64": c.c_uint64,
        "bool": c.c_int32,
        "dyadic": CDyadic,
        "u128": CU128,
        "move": _Move,
        "period": _Period,
        "pair": CPair,
        "options": _Options,
        "graph": _Graph,
        "length": c.c_size_t,
        "none": c.c_int32,
    }[kind]()


def _result(out: _Output) -> object:
    """Convert the filled output place to a Python value."""
    if isinstance(out, CPair | _Move | _Period):
        fields = {CPair: ("a", "b"), _Move: ("heap", "size"), _Period: ("start", "period")}
        return tuple(getattr(out, f) for f in fields[type(out)]) if out.found else None
    if isinstance(out, _Options):
        return (
            _result(out.left) if out.has_left else None,
            _result(out.right) if out.has_right else None,
        )
    if isinstance(out, _Graph):
        walls = tuple(
            tuple(tuple(_result(d) for d in point) for point in wall[:length])
            for wall, length in ((out.left, out.left_len), (out.right, out.right_len))
        )
        return (_result(out.mast), _result(out.temperature), *walls)
    if isinstance(out, CDyadic):
        return Dyadic(out.num, out.exp)
    if isinstance(out, CU128):
        return out.lo | out.hi << 64
    return bool(out.value) if isinstance(out, c.c_int32) else out.value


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
    ("nim_winning_move", (("heaps", "heaps"),), "move", "First winning heap and remaining size."),
    ("misere_nim_is_p_position", (("heaps", "heaps"),), "bool", "Whether misere nim loses."),
    (
        "moore_nim_is_p_position",
        (("heaps", "heaps"), ("k", "u32")),
        "bool",
        "Whether Moore nim loses.",
    ),
    (
        "staircase_nim_winning_move",
        (("coins", "heaps"),),
        "move",
        "First winning step and coins moved.",
    ),
    ("lasker_nim_grundy", (("n", "u64"),), "u64", "Lasker heap value, saturated at the u64 limit."),
    ("lasker_nim_is_p_position", (("heaps", "heaps"),), "bool", "Whether Lasker nim loses."),
    ("octal_grundy", (("code", "text"), ("out", "out32")), "none", "Fill the octal Grundy prefix."),
    (
        "octal_period",
        (("code", "text"), ("out", "out32")),
        "period",
        "Fill the prefix and return a certified period, or None.",
    ),
    (
        "hex_grundy",
        (("code", "text"), ("out", "out32")),
        "none",
        "Fill the hexadecimal Grundy prefix.",
    ),
    (
        "subtraction_grundy",
        (("set_", "u32s"), ("out", "out32")),
        "none",
        "Fill the subtraction Grundy prefix.",
    ),
    (
        "subtraction_period",
        (("set_", "u32s"),),
        "period",
        "Return the subtraction preperiod and period.",
    ),
    ("birthday", (("x", "dyadic"),), "u64", "Birthday of a finite surreal."),
    (
        "simplest_between",
        (("lo", "bound"), ("hi", "bound")),
        "dyadic",
        "Simplest dyadic strictly between optional bounds.",
    ),
    (
        "sign_expansion",
        (("x", "dyadic"), ("out", "out8")),
        "length",
        "Fill the signs and return the written length.",
    ),
    ("from_sign_expansion", (("signs", "signs"),), "dyadic", "Dyadic value of a sign expansion."),
    (
        "canonical_options",
        (("x", "dyadic"),),
        "options",
        "Optional left and right canonical options.",
    ),
    (
        "thermograph_of_number",
        (("x", "dyadic"),),
        "graph",
        "Return mast, temperature, left wall and right wall.",
    ),
    ("wythoff_pair", (("k", "u64"),), "pair", "Wythoff P-position at index k."),
    (
        "is_wythoff_p_position",
        (("a", "u64"), ("b", "u64")),
        "bool",
        "Whether the Wythoff position loses.",
    ),
    (
        "wythoff_winning_move",
        (("a", "u64"), ("b", "u64")),
        "pair",
        "Winning Wythoff destination, or None.",
    ),
)


def _input(value: object, kind: str) -> list[object]:
    """Convert one input without losing integer bits or introducing null pointers."""
    if kind in _ARRAYS:
        return _array(value, kind)
    if kind in {"dyadic", "bound"}:
        if value is None and kind == "bound":
            return [0, c.byref(CDyadic())]
        if not isinstance(value, Dyadic) or not -(1 << 63) <= value.num < 1 << 63:
            message = "expected a Dyadic with a signed 64-bit numerator"
            raise ValueError(message)
        _scalar(value.exp, "u32")
        args = [c.byref(CDyadic(value.num, value.exp))]
        return [1, *args] if kind == "bound" else args
    if kind == "text":
        if not isinstance(value, str) or "\0" in value:
            message = "expected text without a NUL character"
            raise ValueError(message)
        return [value.encode("utf-8")]
    if kind in {"out32", "out8"}:
        element = c.c_uint32 if kind == "out32" else c.c_int8
        return [(element * len(value))(*value), len(value)]
    return _scalar(value, kind)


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
        buffers = []
        for pname, pkind in params:
            value = bound.arguments[pname]
            converted = _input(value, pkind)
            cargs += converted
            if pkind in {"out32", "out8"}:
                buffers.append((value, converted[0]))
        out, detail = _out(result), ErrorDetail()
        outputs = [] if result == "none" else [c.byref(out)]
        check(cfunction(*cargs, *outputs, c.byref(detail)), detail)
        for target, buffer in buffers:
            target[:] = list(buffer)
        return None if result == "none" else _result(out)

    function.__name__ = function.__qualname__ = name
    function.__doc__ = doc
    function.__signature__ = signature  # type: ignore[attr-defined]
    return function


FUNCTIONS = {row[0]: _make(row) for row in TABLE}
