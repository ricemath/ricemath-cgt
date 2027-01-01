"""Tests of the ctypes package: values equal the Rust core bits, errors carry the C detail."""

import ast
import inspect
import os
import re
import subprocess
import sys
from pathlib import Path
from typing import cast

import pyrmathcgt as cgt
import pytest
from pyrmathcgt import _errors, _native

ROOT = Path(__file__).resolve().parents[2]
BIG = 0x0123456789ABCDEF
HALVES = (0xFEDCBA9876543210 << 64) | BIG
OTHER = HALVES ^ 1
HIGH_BIT = 1 << 70

# Expected values: bit patterns from one run of the Rust core functions, written as hex
# (a 32-bit float would be packed with struct.pack("<f", v); this part has none).
VALUES = [
    ("nim_product", (2, 3), 0x1),
    ("nim_product", (0xDEADBEEF, BIG), 0xB2910A628326ED7),
    ("nim_square", (3,), 0x2),
    ("nim_square", (BIG,), 0x1B605F6DB5ADB1E),
    ("nim_power", (7, 5), 0x3),
    ("nim_power", (BIG, 1000), 0xE1C91FE56CE462B2),
    ("nim_inverse", (2,), 0x3),
    ("nim_inverse", (BIG,), 0x48A4760130BF1974),
    ("nim_sqrt", (12345,), 0x2758),
    ("nim_sqrt", (BIG,), 0x1D37E7CE75D9220),
    ("nim_trace", (6,), 0x0),
    ("nim_trace", (BIG,), 0x0),
    ("nim_order", (2,), 0x3),
    ("nim_order", (7,), 0xF),
    ("nim_discrete_log", (2, 3), 0x2),
    ("nim_discrete_log", (2, 2), 0x1),
    ("nim_is_primitive", (2,), False),
    ("nim_is_primitive", (3,), False),
    ("nim_product_128", (HALVES, 3), 0xA9B86574EDFC21300312CFDE47568B9A),
    ("nim_product_128", (HALVES, OTHER), 0x63C528CA31F27EF90000F292528EA418),
    ("nim_square_128", (HALVES,), 0x9D19925247A64CE90123B7F5DB2569F7),
    ("nim_square_128", (HIGH_BIT,), 0x678F00000000000000),
    ("nim_power_128", (HALVES, 9), 0xA861CA0F542F6C3BC5F2681CD04690E7),
    ("nim_power_128", (HIGH_BIT | 3, 12345), 0x15F0A1C1DA8233EBD43EDAA36010D4CB),
    ("nim_inverse_128", (HALVES,), 0xA78A9276D2DD8F89A3C915C229F81EAA),
    ("nim_inverse_128", (HIGH_BIT | 3,), 0xF89780FF9619B8545550819EBF571608),
    ("blue_red_string_value", ([1, 0, 1],), cgt.Dyadic(3, 2)),
    ("blue_red_string_value", ([1, 1, 0, 1, 0],), cgt.Dyadic(13, 3)),
    ("green_tree_value", ([0, 0, 1],), 0x3),
    ("green_tree_value", ([0, 1, 1, 2, 2],), 0x1),
    ("green_graph_value", ([0, 1, 1, 2, 2, 0],), 0x1),
    ("green_graph_value", ([0, 1, 1, 2, 2, 3],), 0x3),
]
# name, arguments, class, status, name of the detail, position, reason
ERRORS = [
    ("nim_inverse", (0,), cgt.InvalidInputError, 257, "a", 0, "the nimber 0 has no inverse"),
    (
        "nim_discrete_log",
        (0, 3),
        cgt.InvalidInputError,
        257,
        "base",
        0,
        "the logarithm base must be nonzero",
    ),
    ("nim_inverse_128", (0,), cgt.InvalidInputError, 257, "a", 0, "the nimber 0 has no inverse"),
    (
        "blue_red_string_value",
        ([2],),
        cgt.InvalidInputError,
        257,
        "blue",
        0,
        "each byte must be 0 or 1",
    ),
    (
        "green_graph_value",
        ([0, 1, 2],),
        cgt.InvalidInputError,
        257,
        "edges",
        0,
        "at most 256 pairs of vertex labels at most 256",
    ),
]


@pytest.mark.parametrize(("name", "args", "expected"), VALUES)
def test_value_equals_core_bits(name: str, args: tuple, expected: object) -> None:
    """Each function returns the bits of the Rust core."""
    assert getattr(cgt, name)(*args) == expected


@pytest.mark.parametrize("a", [HALVES, HIGH_BIT | 3, 2])
def test_inverse_128_halves_round_trip(a: int) -> None:
    """The 128-bit inverse times the value is 1, so the two halves are joined right."""
    assert cgt.nim_product_128(a, cgt.nim_inverse_128(a)) == 1


@pytest.mark.parametrize("row", ERRORS)
def test_error_carries_c_detail(row: tuple) -> None:
    """An error input raises the class with the status, name, reason and position of the C call."""
    name, args, cls, status, field, position, reason = row
    with pytest.raises(cls) as caught:
        getattr(cgt, name)(*args)
    error = caught.value
    assert (error.status, error.name, error.position, error.reason) == (
        status,
        field,
        position,
        reason,
    )
    assert error.kind == status & 255
    assert error.kind_name == "invalid_input"


def test_input_outside_range_is_rejected() -> None:
    """A negative or too large integer is refused before the call."""
    with pytest.raises(ValueError, match="without sign"):
        cgt.nim_product(1, -1)
    with pytest.raises(ValueError, match="without sign"):
        cgt.nim_square(1 << 64)


@pytest.mark.parametrize(
    "value",
    [float("nan"), float("inf"), -1.0, 0.5, float((1 << 53) + 1), sys.float_info.max],
    ids=["nan", "infinity", "negative", "fraction", "unsafe-integer", "float-max"],
)
def test_float_integer_inputs_are_rejected(value: float) -> None:
    """D3.9: actual ctypes calls reject conversions before any rounding or native call."""
    # cast leaves the float unchanged for deliberate runtime validation of invalid input.
    invalid = cast("int", value)
    with pytest.raises(ValueError, match="integer of 64 bits without sign"):
        cgt.nim_square(invalid)
    with pytest.raises(ValueError, match="integer of 32 bits without sign"):
        cgt.moore_nim_is_p_position([1], invalid)


def test_large_python_integer_is_preserved() -> None:
    """The exact integer 2^53+1 remains valid; only its float conversion is refused."""
    value = (1 << 53) + 1
    assert cgt.nim_product(value, 1) == value


def test_stub_names_and_parameters_match() -> None:
    """Every name of `__all__` is in `__init__.pyi`, and functions have the same parameters."""
    tree = ast.parse((ROOT / "python/pyrmathcgt/__init__.pyi").read_text(encoding="utf-8"))
    stubs = {
        node.name: [a.arg for a in node.args.args]
        for node in tree.body
        if isinstance(node, ast.FunctionDef)
    }
    declared = {n.name for n in tree.body if isinstance(n, ast.ClassDef | ast.FunctionDef)}
    declared |= {
        n.target.id
        for n in tree.body
        if isinstance(n, ast.AnnAssign) and isinstance(n.target, ast.Name)
    }
    for name in cgt.__all__:
        assert name in declared, name
        if inspect.isfunction(getattr(cgt, name)):
            function = getattr(cgt, name)
            assert function.__name__ == function.__qualname__ == name
            assert function.__doc__
            assert inspect.signature(function) == function.__signature__
            assert list(inspect.signature(function).parameters) == stubs[name], name


def test_version_equals_cargo_toml() -> None:
    """`__version__` is the version of the crate."""
    text = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    match = re.search(r'^version\s*=\s*"([^"]+)"', text, re.MULTILINE)
    assert match
    assert cgt.__version__ == match[1]


def test_missing_library_fails_import() -> None:
    """A `RICEMATH_CGT_LIB` file that does not exist makes the import fail."""
    env = os.environ | {"RICEMATH_CGT_LIB": str(ROOT / "target/python/absent.so")}
    env["PYTHONPATH"] = str(ROOT / "python")
    done = subprocess.run(
        [sys.executable, "-c", "import pyrmathcgt"],
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )
    assert done.returncode != 0
    assert "LibraryNotFoundError" in done.stderr


def test_native_prototypes_match_table() -> None:
    """The loaded C functions use the declared argument and result types."""
    for name, args in _native.PROTOTYPES.items():
        function = getattr(_native.LIB, name)
        assert function.argtypes == list(args)
        assert function.restype is _native.I32
    for name, (result, args) in _native.FIXED.items():
        function = getattr(_native.LIB, name)
        assert function.argtypes == list(args)
        assert function.restype is result


def test_success_and_unknown_error_kinds() -> None:
    """Success returns normally; an unknown status keeps its kind and call detail."""
    detail = _native.ErrorDetail()
    _errors.check(cgt.ErrorKind.OK, detail)
    with pytest.raises(cgt.UnknownError) as caught:
        _errors.check(cgt.ErrorKind.UNKNOWN_ERROR, detail)
    assert caught.value.kind == cgt.ErrorKind.UNKNOWN_ERROR


@pytest.mark.parametrize(
    ("code", "cls", "kind_name"),
    [
        (1, cgt.InvalidInputError, "invalid_input"),
        (2, cgt.NoValueError, "no_value"),
        (3, cgt.NullPointerError, "null_pointer"),
        (4, cgt.PanicError, "panic"),
        (5, cgt.UnknownError, "unknown_error"),
        (255, cgt.UnknownError, None),
        ((7 << 8) | 1, cgt.InvalidInputError, "invalid_input"),
        ((7 << 8) | 2, cgt.NoValueError, "no_value"),
    ],
)
def test_every_status_kind_maps_to_its_exception(
    code: int, cls: type, kind_name: str | None
) -> None:
    """Given each C status kind, when checked, then the documented exception class is raised."""
    with pytest.raises(cls) as caught:
        _errors.check(code, _native.ErrorDetail())
    assert type(caught.value) is cls
    assert caught.value.status == code
    assert caught.value.kind == code & 255
    assert caught.value.position == (6 if code >= 256 else None)
    if kind_name is not None:
        assert caught.value.kind_name == kind_name


def test_runtime_names_equal_stub_names() -> None:
    """Given the runtime __all__, when compared with the stub, then every public name is in both."""
    stub = Path(cgt.__file__).with_name("__init__.pyi").read_text()
    for name in cgt.__all__:
        assert hasattr(cgt, name), name
        if name != "__version__":
            assert re.search(rf"\b{name}\b", stub), name
