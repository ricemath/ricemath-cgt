"""Tests of the pyo3 package python/pyo3: workspace, lint tables, and exception classes.

Plain pytest (the owner rule for the pyo3 rows: no pytest-bdd). Each test is one scenario of the
row: its name says which. The gate builds the module and gives its path in RICEMATH_CGT_PYO3.
"""

import importlib.machinery
import importlib.util
import json
import os
import shutil
import subprocess
import tomllib
from pathlib import Path
from types import ModuleType

import pytest
from pyrmcgt import _errors, _native

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = ROOT / "python" / "pyo3"
CLASS_NAMES = (
    "CgtError",
    "InvalidInputError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
)


@pytest.fixture(scope="module")
def native() -> ModuleType:
    """Load the built module `pyrmcgt._native_pyo3` from the path that the gate gives."""
    path = os.environ.get("RICEMATH_CGT_PYO3")
    if not path:
        pytest.skip("RICEMATH_CGT_PYO3 is not set (the gate sets it after the pyo3 build step)")
    loader = importlib.machinery.ExtensionFileLoader("pyrmcgt._native_pyo3", path)
    spec = importlib.util.spec_from_file_location("pyrmcgt._native_pyo3", path, loader=loader)
    assert spec is not None
    module = importlib.util.module_from_spec(spec)
    loader.exec_module(module)
    return module


def ctypes_error(code: int) -> _errors.CgtError:
    """Return the exception that the ctypes layer raises for the status `code`, with an empty detail."""
    with pytest.raises(_errors.CgtError) as raised:
        _errors.check(code, _native.ErrorDetail())
    return raised.value


def test_pyo3_package_is_outside_the_root_workspace() -> None:
    """Scenario 'pyo3 package is outside the root workspace'."""
    cargo = shutil.which("cargo")
    assert cargo is not None
    out = subprocess.run(
        [cargo, "metadata", "--offline", "--no-deps", "--format-version", "1"],
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
    ).stdout
    data = json.loads(out)
    manifests = {Path(p["manifest_path"]).resolve() for p in data["packages"]}
    assert (PACKAGE / "Cargo.toml").resolve() not in manifests
    assert (ROOT / "capi" / "Cargo.toml").resolve() in manifests
    root = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    assert root["workspace"]["exclude"] == ["python/pyo3"]


def test_pyo3_package_builds_with_root_lints() -> None:
    """Scenario 'pyo3 package builds with root lints' (the gate step builds it)."""
    root = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    package = tomllib.loads((PACKAGE / "Cargo.toml").read_text(encoding="utf-8"))
    assert package["workspace"]["lints"] == root["workspace"]["lints"]
    assert package["lints"] == {"workspace": True}
    assert package["lib"]["crate-type"] == ["cdylib"]
    pyo3 = package["dependencies"]["pyo3"]
    assert pyo3["version"].startswith("=")
    assert sorted(pyo3["features"]) == ["abi3-py311", "extension-module"]
    assert package["dependencies"]["ricemath-cgt"] == {"path": "../.."}
    assert "numpy" not in package["dependencies"]
    assert "unsafe" not in (PACKAGE / "src" / "lib.rs").read_text(encoding="utf-8")


def test_exception_classes_match_the_ctypes_layer(native: ModuleType) -> None:
    """Scenario 'exception classes match the ctypes layer': names, bases, fields, statuses."""
    for name in CLASS_NAMES:
        ours, theirs = getattr(native, name), getattr(_errors, name)
        assert ours.__name__ == theirs.__name__
        assert ours.__module__ == "pyrmcgt._native_pyo3"
        assert [b.__name__ for b in ours.__bases__] == [b.__name__ for b in theirs.__bases__]
        for base in theirs.__bases__:
            if base.__module__ == "builtins":
                assert issubclass(ours, base)
        assert issubclass(ours, native.CgtError)
    for kind in (1, 2):
        with pytest.raises(native.CgtError) as raised:
            native.raise_test_error(kind)
        assert set(vars(raised.value)) == set(vars(ctypes_error(kind)))


def test_rust_errors_map_to_the_ctypes_error_classes(native: ModuleType) -> None:
    """Scenario 'Rust errors map to the ctypes error classes'."""
    for kind in range(1, 8):
        assert native.class_of_kind(kind).__name__ == type(ctypes_error(kind)).__name__
    for kind, cls in ((1, "InvalidInputError"), (2, "NoValueError")):
        with pytest.raises(native.CgtError) as raised:
            native.raise_test_error(kind)
        ours, theirs = raised.value, ctypes_error(kind)
        assert type(ours).__name__ == type(theirs).__name__ == cls
        for field in ("status", "kind", "kind_name", "position", "expected", "found", "index"):
            assert getattr(ours, field) == getattr(theirs, field), field
        assert str(ours).startswith(f"{theirs.kind_name}: ")


def test_gate_builds_the_pyo3_package() -> None:
    """Scenario 'gate builds the pyo3 package': the gate has the pyo3 build and lint step."""
    gate = (ROOT / "tools" / "gate.sh").read_text(encoding="utf-8")
    assert 'step "Python: pyo3 package build and lint (python/pyo3)"' in gate
    assert gate.index("pyo3 package build") < gate.index("package tests under pytest")
