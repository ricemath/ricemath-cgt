"""Parity of the pyo3 module `pyrmathcgt._native_pyo3` with the ctypes layer.

Plain pytest (the owner rule for the pyo3 rows: no pytest-bdd). Each test is one scenario of the
row: its name says which. The gate builds the module and gives its path in RICEMATH_CGT_PYO3.
The tests compare the two layers with each other; no expected value is typed here.
"""

import ast
import importlib.machinery
import importlib.util
import inspect
import os
import re
import subprocess
import sys
import tomllib
from array import array
from collections.abc import Callable
from pathlib import Path
from types import ModuleType

import pytest
from pyrmathcgt import _errors
from pyrmathcgt._dyadic import Dyadic
from pyrmathcgt._functions import FUNCTIONS

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = ROOT / "python" / "pyo3"
STUBS = ROOT / "python" / "pyrmathcgt" / "__init__.pyi"
HALF = Dyadic(1, 1)
BIG = Dyadic(1 << 62, 0)

# Sample arguments for each function; a list stands for a fresh output list of that length.
SAMPLES: dict[str, list[tuple[object, ...]]] = {
    "nim_product": [(3, 5), (1 << 63, 7), (-1, 2), (1 << 64, 1), (1.5, 2)],
    "nim_square": [(6,), (True,)],
    "nim_power": [(3, 4)],
    "nim_inverse": [(5,), (0,)],
    "nim_sqrt": [(9,)],
    "nim_trace": [(9,)],
    "nim_order": [(7,), (0,)],
    "nim_discrete_log": [(2, 3), (0, 3), (2, 0)],
    "nim_is_primitive": [(2,)],
    "nim_product_128": [(1 << 100, 3), (1 << 128, 1)],
    "nim_square_128": [(1 << 70,)],
    "nim_power_128": [(1 << 70, 3)],
    "nim_inverse_128": [(1 << 90,), (0,)],
    "blue_red_string_value": [([1, 0, 1],), ([],), ([2],), ([0, 1, 1, 0],)],
    "green_tree_value": [([0, 0, 1],), ([],), ([5],)],
    "green_graph_value": [([0, 1, 1, 2],), ([0],), ([],)],
    "nim_winning_move": [([3, 4, 5],), ([1, 1],), ([],), ([-1],)],
    "misere_nim_is_p_position": [([1, 1],), ([2, 3],)],
    "moore_nim_is_p_position": [([1, 2, 3], 2), ([1], 0)],
    "staircase_nim_winning_move": [([1, 2, 3],), ([],)],
    "lasker_nim_grundy": [(7,)],
    "lasker_nim_is_p_position": [([3, 4],)],
    "octal_grundy": [("0.07", [0] * 12), ("bad", [0] * 4), ("0.07\0", [0] * 2)],
    "octal_period": [("0.07", [0] * 40), ("0.07", [0] * 3)],
    "hex_grundy": [("0.f", [0] * 10), ("zz", [0] * 4)],
    "subtraction_grundy": [([1, 2], [0] * 10), ([], [0] * 3)],
    "subtraction_period": [([1, 3],), ([],)],
    "birthday": [(HALF,), (BIG,), (Dyadic(1, 70),), (3,)],
    "simplest_between": [(None, None), (HALF, None), (HALF, Dyadic(1, 0)), (Dyadic(1, 0), HALF)],
    "sign_expansion": [(HALF, [0] * 8), (BIG, [0] * 2)],
    "from_sign_expansion": [([1, -1],), ([],), ([300],)],
    "canonical_options": [(HALF,), (Dyadic(0, 0),)],
    "thermograph_of_number": [(HALF,), (Dyadic(3, 0),)],
    "wythoff_pair": [(4,), (1 << 63,)],
    "is_wythoff_p_position": [(1, 2), (2, 2)],
    "wythoff_winning_move": [(4, 7), (1, 2)],
}


@pytest.fixture(scope="module")
def native() -> ModuleType:
    """Load the built module `pyrmathcgt._native_pyo3` from the path that the gate gives."""
    path = os.environ.get("RICEMATH_CGT_PYO3")
    if not path:
        pytest.skip("RICEMATH_CGT_PYO3 is not set (the gate sets it after the pyo3 build step)")
    loader = importlib.machinery.ExtensionFileLoader("pyrmathcgt._native_pyo3", path)
    spec = importlib.util.spec_from_file_location("pyrmathcgt._native_pyo3", path, loader=loader)
    assert spec is not None
    module = importlib.util.module_from_spec(spec)
    loader.exec_module(module)
    NATIVE_ERRORS.append(module.CgtError)
    return module


# The error classes that a call can raise; their class and fields are the outcome of the call.
CAUGHT: tuple[type[Exception], ...] = (
    _errors.CgtError,
    ArithmeticError,
    BufferError,
    LookupError,
    TypeError,
    ValueError,
)
# The pyo3 error base class; the `native` fixture adds it when the module is loaded.
NATIVE_ERRORS: list[type[Exception]] = []


def outcome(function: Callable[..., object], args: tuple[object, ...]) -> tuple[object, ...]:
    """Call `function` with copies of the list arguments; give the result or the error fields."""
    copies = tuple(list(a) if isinstance(a, list) else a for a in args)
    try:
        value = function(*copies)
    except (*CAUGHT, *NATIVE_ERRORS) as error:
        fields = tuple(getattr(error, f, None) for f in ("status", "name", "reason", "position"))
        return ("error", type(error).__name__, str(error), fields)
    return ("ok", value, [a for a in copies if isinstance(a, list)])


def parameters(function: Callable[..., object]) -> list[tuple[str, object]]:
    """Give the parameter names and defaults of a function."""
    return [(p.name, p.default) for p in inspect.signature(function).parameters.values()]


def test_public_names_have_parity(native: ModuleType) -> None:
    """Scenario 'public names have parity': names, signatures, results and error classes."""
    assert set(SAMPLES) == set(FUNCTIONS)
    for name, function in FUNCTIONS.items():
        ours = getattr(native, name)
        assert parameters(ours) == parameters(function), name
        for args in SAMPLES[name]:
            assert outcome(ours, args) == outcome(function, args), (name, args)
    for name in ("CgtError", "InvalidInputError", "NoValueError", "NullPointerError"):
        assert getattr(native, name).__name__ == getattr(_errors, name).__name__


def test_f64_and_f32_forms_have_parity(native: ModuleType) -> None:
    """Scenario 'f64 and f32 forms have parity'.

    The ctypes layer of `ricemath-cgt` has integer functions only, so the set of names with a
    float form is the same (empty) set in both, and each such name would match its signature.
    """
    forms = re.compile(r"_f(32|64)$")
    theirs = {n for n in FUNCTIONS if forms.search(n)}
    ours = {n for n in dir(native) if forms.search(n)}
    assert ours == theirs
    for name in theirs:
        assert parameters(getattr(native, name)) == parameters(FUNCTIONS[name])


def test_buffer_protocol_inputs(native: ModuleType) -> None:
    """Scenario 'buffer protocol inputs': bytes-like and array.array inputs give equal results."""
    cases = [
        ("nim_winning_move", array("Q", [3, 4, 5])),
        ("nim_winning_move", bytes([3, 4, 5])),
        ("lasker_nim_is_p_position", bytearray([3, 4])),
        ("blue_red_string_value", bytes([1, 0, 1])),
        ("blue_red_string_value", memoryview(bytes([0, 1]))),
        ("from_sign_expansion", array("b", [1, -1, 1])),
        ("green_tree_value", array("I", [0, 0, 1])),
        ("subtraction_period", array("I", [1, 3])),
    ]
    for name, buffer in cases:
        ours = outcome(getattr(native, name), (buffer,))
        assert ours[0] == "ok", (name, ours)
        theirs = outcome(FUNCTIONS[name], (buffer,))
        assert ours == theirs, (name, buffer)
        # The list form also gives the copied list; the result part must be equal.
        assert theirs[:2] == outcome(FUNCTIONS[name], (list(buffer),))[:2], (name, buffer)


def test_bad_buffer_inputs_raise_the_ctypes_errors(native: ModuleType) -> None:
    """Scenario 'bad buffer inputs raise the ctypes errors': wrong item type or empty buffer."""
    cases = [
        ("nim_winning_move", array("d", [1.0])),
        ("green_tree_value", array("d", [0.5])),
        ("from_sign_expansion", array("d", [1.0])),
        ("from_sign_expansion", bytes([200])),
        ("blue_red_string_value", bytes([2])),
        ("green_tree_value", array("I")),
        ("green_graph_value", b""),
        ("subtraction_period", array("I")),
        ("blue_red_string_value", b""),
    ]
    for name, buffer in cases:
        ours = outcome(getattr(native, name), (buffer,))
        assert ours == outcome(FUNCTIONS[name], (buffer,)), (name, buffer)
    assert outcome(native.nim_winning_move, (array("d", [1.0]),))[1] == "ValueError"


def run_import(preload: str | None) -> str:
    """Import `pyrmathcgt` in a new process; give the modules of a function and an error class."""
    env = os.environ | {"PYTHONPATH": str(ROOT / "python"), "PRELOAD": preload or ""}
    done = subprocess.run(
        [
            sys.executable,
            "-c",
            (
                "import importlib.machinery as m, importlib.util as u, os, sys\n"
                "p = os.environ['PRELOAD']\n"
                "if p:\n"
                "    n = 'pyrmathcgt._native_pyo3'\n"
                "    s = u.spec_from_file_location(n, p, loader=m.ExtensionFileLoader(n, p))\n"
                "    sys.modules[n] = u.module_from_spec(s)\n"
                "    s.loader.exec_module(sys.modules[n])\n"
                "import pyrmathcgt\n"
                "print(pyrmathcgt.nim_product.__module__, "
                "pyrmathcgt.InvalidInputError.__module__)\n"
            ),
        ],
        capture_output=True,
        text=True,
        check=True,
        env=env,
        timeout=60,
    )
    return done.stdout.strip()


def test_import_selection_with_fallback(native: ModuleType) -> None:
    """Scenario 'import selection with fallback'."""
    assert native.__name__ == "pyrmathcgt._native_pyo3"
    path = os.environ["RICEMATH_CGT_PYO3"]
    assert run_import(path) == "pyrmathcgt._native_pyo3 pyrmathcgt._native_pyo3"
    assert run_import(None) == "pyrmathcgt._functions pyrmathcgt._errors"


def test_stubs_match_the_module(native: ModuleType) -> None:
    """Scenario 'stubs match the module': each public name has a stub with equal parameters."""
    tree = ast.parse(STUBS.read_text(encoding="utf-8"))
    stubs = {node.name: node for node in tree.body if isinstance(node, ast.FunctionDef)}
    for name in FUNCTIONS:
        stub = stubs[name].args
        assert not stub.defaults, name
        assert not stub.kwonlyargs, name
        assert [(a.arg, inspect.Parameter.empty) for a in stub.args] == parameters(
            getattr(native, name)
        ), name


def test_no_unsafe_and_no_numpy_crate() -> None:
    """Scenario 'no unsafe and no numpy crate'."""
    for source in (PACKAGE / "src").rglob("*.rs"):
        assert not re.search(r"\bunsafe\b", source.read_text(encoding="utf-8")), source
    package = tomllib.loads((PACKAGE / "Cargo.toml").read_text(encoding="utf-8"))
    for table in ("dependencies", "dev-dependencies", "build-dependencies"):
        assert not any("numpy" in name for name in package.get(table, {})), table
    assert "numpy" not in (PACKAGE / "Cargo.lock").read_text(encoding="utf-8")
