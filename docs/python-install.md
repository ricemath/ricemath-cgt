# Install pyrmathcgt

This page tells you how to install, check and remove the Python package `pyrmathcgt`.
The [wheel notes](python-wheels.md) list the platforms that have a wheel.
The [Python notes](python-notes.md) tell where the package acts in a special way.

## Python versions

The package needs CPython 3.11 or later (`requires-python = ">=3.11"`).
Each wheel has the tag `cp311-abi3`.
Thus one wheel serves CPython 3.11 and every later version on the same platform.

## Install with pip

```sh
pip install pyrmathcgt
```

A wheel has no runtime dependency.
You do not need a Rust toolchain or a C compiler to install a wheel.

## Install in a virtual environment

A virtual environment keeps the package apart from the system Python.

On Linux and macOS:

```sh
python3 -m venv .venv
. .venv/bin/activate
python -m pip install pyrmathcgt
```

On Windows (PowerShell or the command prompt):

```bat
python -m venv .venv
.venv\Scripts\activate
python -m pip install pyrmathcgt
```

## Check the installation

Run this program. It must print `24`.

```python
import pyrmathcgt as cgt

print(cgt.nim_product(16, 16))
```

`cgt.__version__` gives the version of the native library.

## Build from source

Do this step only when no wheel matches your platform.
You need the Rust toolchain of `rust-toolchain.toml` (the `stable` channel), a C linker and maturin 1.9 or later.
Start at the root of a checkout of the repository.

1. Build the C library of `capi/`:

   ```sh
   cargo build --release --locked -p ricemath-cgt-capi
   ```

2. Copy the C library into the package.
   On Linux the file is `libricemath_cgt_capi.so`.
   On macOS it is `libricemath_cgt_capi.dylib`, and on Windows it is `ricemath_cgt_capi.dll`.

   ```sh
   mkdir -p python/pyrmathcgt/_lib
   cp target/release/libricemath_cgt_capi.so python/pyrmathcgt/_lib/
   ```

3. Build the wheel with the same command as the repository check (`tools/gate.sh`):

   ```sh
   cd python
   maturin build --release --locked --out ../target/wheels
   ```

4. Install the wheel:

   ```sh
   python -m pip install ../target/wheels/pyrmathcgt-*.whl
   ```

## Use a C library that you built

The environment variable `RICEMATH_CGT_LIB` sets the path of the C library.
The package looks for the library in this order:

1. The file in `RICEMATH_CGT_LIB`.
2. The file in `pyrmathcgt/_lib/` (the wheel puts it there).
3. The file in `target/release/` of a source checkout.

```sh
RICEMATH_CGT_LIB="$PWD/target/release/libricemath_cgt_capi.so" python3 -c "import pyrmathcgt"
```

When no library is found, `import pyrmathcgt` stops with this error:

```text
pyrmathcgt._native.LibraryNotFoundError: library not found: RICEMATH_CGT_LIB=None, package library ... or default ...
```

`LibraryNotFoundError` is a subclass of `OSError`.
The message shows the three places that the package examined.

## Uninstall

```sh
python -m pip uninstall pyrmathcgt
```
