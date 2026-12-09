# pyrmathcgt

`pyrmathcgt` calculates exact results of combinatorial game theory in Python.
It is for game developers, engineers and scientists.
It uses the standard methods of the subject, for example Sprague-Grundy values, Conway's nim arithmetic and thermographs.
All calculations use exact integer arithmetic, not floating point.

## Install

```sh
pip install pyrmathcgt
```

The package needs Python 3.11 or later (CPython).
Wheels are built for these platforms:

- Linux: x86_64 and aarch64
- macOS: x86_64 and arm64
- Windows: AMD64

A wheel has no runtime dependency. You do not need a Rust toolchain to use a wheel.
For more, read the [install guide](https://github.com/ricemath/ricemath-cgt/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-cgt/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-cgt/blob/main/docs/python-notes.md).

## Example

```python
import pyrmathcgt as cgt

print(cgt.nim_product(16, 16))
print(cgt.nim_winning_move([1, 2]))
print(cgt.wythoff_pair(10))
value = cgt.simplest_between(cgt.Dyadic(1, 2), cgt.Dyadic(3, 2))
print(f"{value.num}/2^{value.exp}")
```

The output is:

```text
24
(1, 1)
(16, 26)
1/2^1
```

The move `(1, 1)` means: leave 1 token in the heap with index 1.

## What you can calculate

Nimber arithmetic, below `2^64`:

- `nim_product`, `nim_square`, `nim_power`: products and powers.
- `nim_inverse`, `nim_sqrt`: inverse and square root.
- `nim_trace`, `nim_order`: field trace and multiplicative order.
- `nim_discrete_log`, `nim_is_primitive`: discrete logarithm and primitive test.

Nimber arithmetic, below `2^128`:

- `nim_product_128`, `nim_square_128`, `nim_power_128`, `nim_inverse_128`.

Nim and its variants:

- `nim_winning_move`: a winning move in normal play.
- `misere_nim_is_p_position`, `moore_nim_is_p_position`: misere nim and Moore's Nim_k.
- `staircase_nim_winning_move`: a winning move in staircase nim.
- `lasker_nim_grundy`, `lasker_nim_is_p_position`: Lasker's nim.

Subtraction, octal and hexadecimal games:

- `subtraction_grundy`, `subtraction_period`: Grundy values and periods.
- `octal_grundy`, `octal_period`: Grundy values and certified periods.
- `hex_grundy`: Grundy values of hexadecimal games.

Surreal numbers with a finite birthday:

- `birthday`, `simplest_between`, `canonical_options`.
- `sign_expansion`, `from_sign_expansion`.

Hackenbush:

- `blue_red_string_value`: the value of a Blue-Red string.
- `green_tree_value`, `green_graph_value`: the nimber of a Green tree or graph.

Wythoff's game:

- `wythoff_pair`, `is_wythoff_p_position`, `wythoff_winning_move`.

Thermographs:

- `thermograph_of_number`: mast, temperature and walls of a number.

The package does not construct thermographs of general games.
A P-position is a losing position for the player to move.
Heap sizes count tokens. Nimbers, game values and temperatures are dimensionless.
The [Python guide](https://github.com/ricemath/ricemath-cgt/blob/main/docs/python.md) shows the result type of each function.

## Errors and number types

Inputs are Python integers. Dyadic rationals use the class `Dyadic`.

- Unsigned integer inputs must fit 64 bits. The `_128` functions accept 128 bits.
- Moore's `k` and the vertex entries of trees and graphs must fit 32 bits.
- `Dyadic(num, exp)` is `num / 2**exp`.
- `num` must fit a signed 64-bit integer. `exp` must be at most 62.
- The constructor of `Dyadic` does not check or reduce the value. A function call checks it.
- Array inputs accept integer sequences. Use a list for each output buffer.

All library errors are subclasses of `CgtError`:

- `InvalidInputError`: an input is not valid. It is also a `ValueError`.
- `NoValueError`: no result exists, or it does not fit. It is also an `ArithmeticError`.
- `NullPointerError`, `PanicError`, `UnknownError`: internal failures of the native library.

An input that Python cannot convert raises `ValueError`.
A wrong call signature raises `TypeError`.
`LibraryNotFoundError` is an `OSError`. It means that the native library file is absent.

## Accuracy

All results are exact, so there is no rounding error.
The [validation report](https://github.com/ricemath/ricemath-cgt/blob/main/docs/validation-report.json) covers 26 functions of the Rust core.
It has 1961 test rows: 1840 exact-output rows and 121 error rows.
It does not cover the functions that were added later.
One of its 26 functions, the general `thermograph`, is not in this package.
The tests compare every output field for equality, with no tolerance.
Speed is not measured.

## Rust core

The package calls the Rust crate [ricemath-cgt](https://crates.io/crates/ricemath-cgt).

## Licence

`MIT OR Apache-2.0`
