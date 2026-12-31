"""The maturin wheel of `pyrmathcgt`: build configuration, workflow, docs, gate step and contents.

Plain pytest (this project has no pytest-bdd). The tests that need a built and installed wheel
run when RICEMATH_CGT_WHEEL gives the wheel path; the gate wheel step and wheels.yml set it.
"""

import os
import re
import sys
import tomllib
import zipfile
from pathlib import Path

import pyrmathcgt
import pytest
from test_replay import TABLE

ROOT = Path(__file__).resolve().parents[2]
WHEEL_ENV = "RICEMATH_CGT_WHEEL"
# The platforms of wheels.yml, as (os, arch).
PLATFORMS = {
    ("linux-x86_64", "ubuntu-24.04"),
    ("linux-aarch64", "ubuntu-24.04-arm"),
    ("linux-i686", "ubuntu-24.04"),
    ("musllinux-x86_64", "ubuntu-24.04"),
    ("musllinux-aarch64", "ubuntu-24.04-arm"),
    ("macos-x86_64", "macos-15-intel"),
    ("macos-arm64", "macos-15"),
    ("windows-x64", "windows-2025"),
    ("windows-arm64", "windows-11-arm"),
}


def wheel_path() -> Path:
    """Give the built wheel of RICEMATH_CGT_WHEEL, or skip when it is not set."""
    path = os.environ.get(WHEEL_ENV)
    if not path:
        pytest.skip(f"{WHEEL_ENV} is not set (the gate wheel step sets it)")
    return Path(path)


def test_pyproject_uses_maturin() -> None:
    """Scenario 'pyproject uses maturin': backend, bindings, module name and abi3."""
    data = tomllib.loads((ROOT / "python" / "pyproject.toml").read_text(encoding="utf-8"))
    assert data["build-system"]["build-backend"] == "maturin"
    assert any(r.startswith("maturin") for r in data["build-system"]["requires"])
    maturin = data["tool"]["maturin"]
    assert maturin["bindings"] == "pyo3"
    assert maturin["module-name"] == "pyrmathcgt._native_pyo3"
    cargo = tomllib.loads((ROOT / "python" / "pyo3" / "Cargo.toml").read_text(encoding="utf-8"))
    assert cargo["features"]["default"] == ["abi3"]
    assert cargo["features"]["abi3"] == ["pyo3/abi3-py311"]
    assert cargo["features"]["free-threaded"] == []
    assert "setuptools" not in data.get("tool", {})


def test_workflow_publishes_on_py_tag() -> None:
    """Scenario "workflow publishes on a py-v tag": platforms, pins, trusted publishing."""
    text = (ROOT / ".github" / "workflows" / "wheels.yml").read_text(encoding="utf-8")
    platforms = set(re.findall(r"^ +- \{ name: ([\w.-]+), os: ([\w.-]+),", text, re.MULTILINE))
    assert platforms == PLATFORMS
    uses = re.findall(r"^ +(?:- )?uses: (\S+)", text, re.MULTILINE)
    assert "maturin build" in text
    assert not any(u.startswith("ricemath/") for u in uses)
    assert any(u.startswith("pypa/gh-action-pypi-publish@") for u in uses)
    for use in uses:
        assert re.fullmatch(r"[\w.-]+/[\w.-]+@[0-9a-f]{40}", use), use
    assert "secrets." not in text
    assert 'tags: ["py-v*"]' in text
    assert re.search(r"^permissions:\n  contents: read\n(?! )", text, re.MULTILINE)
    assert text.count("id-token: write") == 1
    assert text.index("id-token: write") > text.index("\n  publish:\n")


def test_docs_name_the_compiled_module() -> None:
    """Scenario 'docs name the compiled module'."""
    text = (ROOT / "docs" / "python.md").read_text(encoding="utf-8")
    assert "The wheel uses the compiled pyo3 module `pyrmathcgt._native_pyo3`" in text
    assert "there is no wheel" not in text


def test_gate_wheel_step_runs() -> None:
    """Scenario 'gate wheel step runs': the step needs maturin and never prints SKIPPED."""
    gate = (ROOT / "tools" / "gate.sh").read_text(encoding="utf-8")
    start = gate.index('step "Python: wheel build with maturin')
    step = gate[start : gate.index("\nstep ", start + 1)]
    assert "SKIPPED" not in step
    preflight = re.search(r"^check_tools\s+((?:[^\n]*\\\n)*[^\n]*)", gate, re.MULTILINE)
    assert preflight is not None
    assert "maturin" in preflight[1].replace("\\\n", " ").split()
    assert preflight.end() < gate.index('\nstep "')
    assert "maturin build" in step
    assert f"{WHEEL_ENV}=" in step
    assert "test_pyo3_wheel.py" in step
    assert "test_replay.py" in step


def test_wheel_holds_both_layers() -> None:
    """Scenario 'wheel holds both layers': the pyo3 module, the ctypes layer and the C library."""
    names = zipfile.ZipFile(wheel_path()).namelist()
    assert "-abi3-" in wheel_path().name
    assert [n for n in names if re.fullmatch(r"pyrmathcgt/_native_pyo3\.(abi3\.so|pyd)", n)]
    lib = [n for n in names if n.startswith("pyrmathcgt/_lib/")]
    assert len(lib) == 1, lib
    assert re.fullmatch(r"pyrmathcgt/_lib/(lib)?ricemath_cgt_capi\.(so|dylib|dll)", lib[0])
    for need in ("__init__.py", "__init__.pyi", "_native.py", "_functions.py", "py.typed"):
        assert f"pyrmathcgt/{need}" in names, need


def test_installed_wheel_uses_pyo3_module() -> None:
    """Scenario 'installed wheel uses the pyo3 module'."""
    wheel_path()

    package = Path(pyrmathcgt.__file__).resolve().parent
    assert ROOT / "python" not in package.parents, package
    native = sys.modules.get("pyrmathcgt._native_pyo3")
    assert native is not None
    assert native.__name__ == "pyrmathcgt._native_pyo3"
    assert Path(native.__file__).resolve().parent == package
    for name in pyrmathcgt.__all__:
        value = getattr(native, name, None)
        if callable(value) and name in dir(native):
            assert getattr(pyrmathcgt, name) is value, name
    assert pyrmathcgt.CgtError is native.CgtError
    assert pyrmathcgt.InvalidInputError is native.InvalidInputError


def test_replay_goes_through_pyo3() -> None:
    """Scenario 'fixture replay has equal bits': each replayed function is the pyo3 function.

    The gate runs `test_replay.py` in the same installed environment, so its equal-bits replay
    (the ABI slots carry the f64 and the f32 bits unchanged) passes through the pyo3 module.
    """
    wheel_path()

    native = sys.modules.get("pyrmathcgt._native_pyo3")
    assert native is not None
    replayed = [name for name, (function, _, _) in TABLE.items() if callable(function)]
    assert replayed
    for name in replayed:
        assert TABLE[name][0] is getattr(native, name), name
