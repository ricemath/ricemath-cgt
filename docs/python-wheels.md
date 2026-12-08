# pyrmathcgt wheels

The workflow `.github/workflows/wheels.yml` builds the wheels of `pyrmathcgt` with maturin.
The [install guide](python-install.md) tells how to build a wheel yourself.

## Platforms

| Operating system | CPU | Runner | Wheel platform tag | Python tag |
| --- | --- | --- | --- | --- |
| Linux | x86_64 | `ubuntu-24.04` | `manylinux_*_x86_64` | `cp311-abi3` |
| Linux | aarch64 | `ubuntu-24.04-arm` | `manylinux_*_aarch64` | `cp311-abi3` |
| macOS | x86_64 | `macos-15-intel` | `macosx_*_x86_64` | `cp311-abi3` |
| macOS | arm64 | `macos-15` | `macosx_*_arm64` | `cp311-abi3` |
| Windows | AMD64 | `windows-2022` | `win_amd64` | `cp311-abi3` |

The Linux wheels are built in a manylinux container (`manylinux: auto`).
The C library is built in the same container, so it has the same glibc floor as the wheel.
The workflow builds no musllinux wheel and no 32-bit wheel.

A `cp311-abi3` wheel uses the stable ABI of CPython 3.11.
Thus one wheel serves CPython 3.11 and every later version.

## Contents of a wheel

- `pyrmathcgt/_native_pyo3`: the compiled pyo3 module. It calls the Rust crate directly.
- `pyrmathcgt/_lib/`: the C library of `capi/` for the platform.
- `pyrmathcgt/_native.py`, `_errors.py`, `_functions.py`: the ctypes layer over the C library.
- `pyrmathcgt/__init__.pyi` and `pyrmathcgt/py.typed`: type stubs for type checkers.
- The licence files `LICENSE-MIT` and `LICENSE-APACHE`.

The package uses the pyo3 module when it can import it.
Otherwise it uses the ctypes layer.
The [Python notes](python-notes.md) tell how to see which one is in use.

## Dependencies

A wheel has no runtime dependency (`dependencies = []`).
The build needs `maturin>=1.9,<2.0`.

## Source distribution

The workflow builds no source distribution.
On a platform without a wheel, build from a checkout of the repository.

## Tests of each wheel

Each job installs its wheel into a new virtual environment.
Then it runs `python/tests/test_pyo3_wheel.py` and `python/tests/test_replay.py`.
These tests check the file list of the wheel and the pyo3 module.
They also compare each result with the fixture results of the Rust core, bit for bit.

## How a release is made

The workflow starts when a tag `v<version>` is pushed, or by hand (`workflow_dispatch`).
It uploads each wheel as a workflow artifact with the name `wheel-<os>-<arch>`.
The workflow has no upload step to PyPI and uses no secret.
