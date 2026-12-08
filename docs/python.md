# Python

## Status

The package `pyrmathcgt` in `python/` wraps the 36 computing functions
of the C library. The wheel uses the compiled pyo3 module
`pyrmathcgt._native_pyo3`; the ctypes layer stays as the fallback. General game
`thermograph` construction is absent; `thermograph_of_number` is available.
Python 3.11 or later is required. Runtime imports use only the standard library.

## Install

Install the package from PyPI:

```sh
pip install pyrmathcgt
```

```python
import pyrmathcgt
```

The package needs CPython 3.11 or later. Wheels are built for these platforms:

- Linux: x86_64 and aarch64
- macOS: x86_64 and arm64
- Windows: AMD64

A wheel holds the C library, so it needs no Rust toolchain and no environment variable.

The wheel uses the compiled pyo3 module `pyrmathcgt._native_pyo3`: `import pyrmathcgt`
takes its public functions and error classes from that module. The wheel also
holds the ctypes layer and the C library in `pyrmathcgt/_lib/`, and a source checkout
without the compiled module uses the ctypes layer. The wheel is one `cp311-abi3`
wheel per platform (pyo3 with the stable ABI), so it serves CPython 3.11 or later.

### Build from source

You need a Rust toolchain and maturin. Start at the repository root.
First, put the C library into `pyrmathcgt/_lib/`. Then build and install the wheel.

```sh
cargo build --release --locked -p ricemath-cgt-capi
mkdir -p python/pyrmathcgt/_lib
cp target/release/libricemath_cgt_capi.so python/pyrmathcgt/_lib/
(cd python && maturin build --release --locked --out ../target/wheels)
pip install target/wheels/pyrmathcgt-*.whl
```

These commands are for Linux.
On macOS, copy `libricemath_cgt_capi.dylib`. On Windows, copy `ricemath_cgt_capi.dll`.

To check which layer is in use, read `pyrmathcgt._PYO3`: it is the module
`pyrmathcgt._native_pyo3`, or `None` when the ctypes layer is in use.

## Why ctypes

`ctypes` calls the existing C library without a Python extension build or an
additional runtime dependency. The Rust core computes exact integers, nimbers
and dyadic rationals. Python converts arguments, owns each call's buffers and
error detail, and returns Python values. See [the C guide](c-api.md) for the
underlying ABI and [the Rust guide index](guide/index.md) for game rules.

## Setup

From the repository root, build the shared C library and run the example:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-cgt-capi
PYTHONPATH=python python3 python/examples/example.py
```

The loader looks in three places, in this order: the path in `RICEMATH_CGT_LIB`,
the folder `_lib/` of the installed package (a wheel), and `target/release/` of the
checkout. The library is `libricemath_cgt_capi.so` on Linux,
`libricemath_cgt_capi.dylib` on macOS, or `ricemath_cgt_capi.dll` on Windows.
To select another build, set `RICEMATH_CGT_LIB` to its shared-library path:

```sh
PYTHONPATH=python RICEMATH_CGT_LIB="$PWD/target/release/libricemath_cgt_capi.so" python3 python/examples/example.py
```

`PYTHONPATH` makes the source package importable; `RICEMATH_CGT_LIB` selects the
native library and does not replace the Python import path. Import loads the
library immediately, so set the environment before importing the package.

## API

Import with `import pyrmathcgt as cgt`. The table lists every name in
`__all__`. Each computing function calls the C function shown. Argument names
and order are the same as Python's type declarations in
[the package stub](../python/pyrmathcgt/__init__.pyi).

`D` below means `Dyadic`, `Pair` means `tuple[int, int]`, and `Wall` means
`tuple[tuple[Dyadic, Dyadic], ...]`, whose points are `(temperature, value)`.
A nim move returns `(heap_index, remaining_tokens)`; a staircase move returns
`(step_index, coins_moved)`. A period is `(start, length)` in heap sizes.
`None` from a move or period search is a successful absence of a result.
Heap sizes count tokens; nimbers, game values and temperatures are dimensionless.

| Python name | C function or representation | Result or role |
|---|---|---|
| `nim_product` | `rm_cgt_nim_product` | `int` nimber |
| `nim_square` | `rm_cgt_nim_square` | `int` nimber |
| `nim_power` | `rm_cgt_nim_power` | `int` nimber |
| `nim_inverse` | `rm_cgt_nim_inverse` | `int` nimber |
| `nim_sqrt` | `rm_cgt_nim_sqrt` | `int` nimber |
| `nim_trace` | `rm_cgt_nim_trace` | `int`, 0 or 1 |
| `nim_order` | `rm_cgt_nim_order` | `int` order |
| `nim_discrete_log` | `rm_cgt_nim_discrete_log` | `int` exponent |
| `nim_is_primitive` | `rm_cgt_nim_is_primitive` | `bool` |
| `nim_product_128` | `rm_cgt_nim_product_128` | `int` nimber |
| `nim_square_128` | `rm_cgt_nim_square_128` | `int` nimber |
| `nim_power_128` | `rm_cgt_nim_power_128` | `int` nimber |
| `nim_inverse_128` | `rm_cgt_nim_inverse_128` | `int` nimber |
| `nim_winning_move` | `rm_cgt_nim_winning_move` | `Pair` or `None` |
| `misere_nim_is_p_position` | `rm_cgt_misere_nim_is_p_position` | `bool` |
| `moore_nim_is_p_position` | `rm_cgt_moore_nim_is_p_position` | `bool` |
| `staircase_nim_winning_move` | `rm_cgt_staircase_nim_winning_move` | `Pair` or `None` |
| `lasker_nim_grundy` | `rm_cgt_lasker_nim_grundy` | `int` nimber |
| `lasker_nim_is_p_position` | `rm_cgt_lasker_nim_is_p_position` | `bool` |
| `subtraction_grundy` | `rm_cgt_subtraction_grundy` | `None`; fills `out` |
| `subtraction_period` | `rm_cgt_subtraction_period` | `Pair` or `None` |
| `octal_grundy` | `rm_cgt_octal_grundy` | `None`; fills `out` |
| `octal_period` | `rm_cgt_octal_period` | `Pair` or `None`; fills `out` |
| `hex_grundy` | `rm_cgt_hex_grundy` | `None`; fills `out` |
| `birthday` | `rm_cgt_birthday` | `int` birthday |
| `simplest_between` | `rm_cgt_simplest_between` | `D` |
| `sign_expansion` | `rm_cgt_sign_expansion` | `int` written length; fills `out` |
| `from_sign_expansion` | `rm_cgt_from_sign_expansion` | `D` |
| `canonical_options` | `rm_cgt_canonical_options` | `tuple[D or None, D or None]` |
| `blue_red_string_value` | `rm_cgt_blue_red_string_value` | `D` |
| `green_tree_value` | `rm_cgt_green_tree_value` | `int` nimber |
| `green_graph_value` | `rm_cgt_green_graph_value` | `int` nimber; edges are flat vertex pairs |
| `thermograph_of_number` | `rm_cgt_thermograph_of_number` | `tuple[D, D, Wall, Wall]`: mast, temperature, left, right |
| `wythoff_pair` | `rm_cgt_wythoff_pair` | `Pair` or `None` |
| `is_wythoff_p_position` | `rm_cgt_is_wythoff_p_position` | `bool` |
| `wythoff_winning_move` | `rm_cgt_wythoff_winning_move` | `Pair` or `None` |
| `Dyadic` | `rm_cgt_dyadic` | Frozen dataclass with `num: int`, `exp: int` |
| `ErrorKind` | C status low byte | `IntEnum`: OK, INVALID_INPUT, NO_VALUE, NULL_POINTER, PANIC, UNKNOWN_ERROR |
| `CgtError` | C status and `rm_cgt_error_detail` | Base exception for native errors |
| `InvalidInputError` | Kind 1 | `CgtError` and `ValueError` |
| `NoValueError` | Kind 2 | `CgtError` and `ArithmeticError` |
| `NullPointerError` | Kind 3 | `CgtError` |
| `PanicError` | Kind 4 | `CgtError` |
| `UnknownError` | Unrecognized kind | `CgtError` |
| `LibraryNotFoundError` | Loader, no computing call | `OSError` raised when the selected library file is absent |
| `__version__` | `rm_cgt_version` | `str` native version |

Unsigned scalar inputs must fit 64 bits (128 bits for the `_128` operations);
Moore's `k` and tree/graph vertex entries must fit 32 bits. Inputs remain Python
integers throughout. `Dyadic(num, exp)` represents `num / 2**exp`; the wrapper
checks the signed 64-bit numerator and unsigned 32-bit exponent, and the core
checks `exp <= 62` and normalizes successful results. Constructing the dataclass
alone does not validate or normalize it. Optional bounds accept `None`.

Array inputs accept integer sequences. Use mutable lists for output buffers;
their length selects the prefix starting at heap size zero. Successful calls
copy the computed buffer back; a failed native call raises before copying it.
Sign expansions write +1 or -1 into the returned-length prefix of `out`.
Invalid Python conversions raise `ValueError`; invalid call signatures raise
`TypeError`. Native failures raise one of the `CgtError` subclasses above.
An existing library that cannot load can raise `OSError` from `ctypes`.

Every `CgtError` copies these fields from its own call:

- `status`: full integer C status; `kind`: low-byte integer kind;
  `kind_name`: its string name, such as `invalid_input`.
- `name`: the core field name, such as `hi`; `reason`: explanatory text.
- `position`: zero-based C argument position, or `None` for an unpositioned status.
  Split Python arguments can occupy several C positions.
- `expected`, `found`, `index`: optional integer payloads.
- `expected_value`, `found_value`: optional reserved numeric payloads.
  Payloads without their C detail flag are `None`; the current library sets no
  numeric payload flags. These reserved fields do not introduce approximate results.

## Threads

The C library has no stored error state. Each Python call owns its detail struct,
input arrays and output storage. `ctypes.CDLL` releases the interpreter lock
while the native function runs. Use separate mutable output lists for concurrent
calls. The package does not synchronize caller mutations of a shared list.

[The thread test](../python/tests/test_threads.py) uses
`ThreadPoolExecutor(max_workers=8)` to run every bound function on every native
fixture argument four times. It compares every output bit and each error's class,
`status` and `name` with a serial run, including fresh output buffers per call,
and requires the test to complete within 20 seconds.

## Equal bits

[The replay test](../python/tests/test_replay.py) reads the `R` rows named by
`RICEMATH_CGT_RESULTS`. The gate generates that native stream from the Rust
fixture example and runs pytest with the C shared library selected. Integer slots
stay integers; dyadic numerators and exponents, optional flags, every buffer
entry and every thermograph point are compared without tolerance. The native
stream's unsupported general `thermograph` rows are explicitly accounted for.
No computation uses floating point, even for integers above `2**53`.

To reproduce the gate's Python checks after building the C library:

```sh
ruff check --config tools/lint/ruff.toml python
ruff format --config tools/lint/ruff.toml --check python
mkdir -p target/python
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-cgt-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python RICEMATH_CGT_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
```

## Example

Run [python/examples/example.py](../python/examples/example.py) with the setup
above. [The example test](../python/tests/test_example.py) compares its stdout
with this nonempty block and with the C example block in [c-api.md](c-api.md).
It also checks that the API table covers every exported name.

<!-- expected output of python/examples/example.py -->
```text
nim_product(16, 16): 24
nim_inverse(2): 3
subtraction_grundy({1, 2}): 0 1 2 0 1 2 0 1
octal_period(0.77): 71 12
wythoff_pair(10): 16 26
blue_red_string_value({1, 0, 1}): 3/2^2
simplest_between(1/4, 3/4): 1/2^1
thermograph_of_number(3/4): mast 3/2^2 temperature -1/2^2
error: code 1025 kind 1 invalid_input position 3 (hi)
```
