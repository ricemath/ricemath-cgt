# pyrmathcgt: notes for Python users

This page tells where `pyrmathcgt` acts in a way that is special to Python.
The [install guide](python-install.md) and the [wheel notes](python-wheels.md) tell how to get the package.

## Two backends: pyo3 module or ctypes layer

The package uses the compiled pyo3 module `pyrmathcgt._native_pyo3` when it can import it.
Otherwise it uses the ctypes layer over the C library.
Both backends have the same function names, parameter names, results and error classes.
The `__module__` of a function tells which backend is in use.

```python
import pyrmathcgt as cgt

print(cgt.nim_product.__module__ in {"pyrmathcgt._native_pyo3", "pyrmathcgt._functions"})
```

`pyrmathcgt._native_pyo3` is the pyo3 module, and `pyrmathcgt._functions` is the ctypes layer.

## Number types

All inputs and results are exact Python integers.
No function takes or gives a `float`, so NaN and infinity do not occur.
A `float`, a negative integer or a too large integer raises `ValueError`.

```python
import pyrmathcgt as cgt

for value in (2.0, -1, 1 << 64):
    try:
        cgt.nim_product(value, 3)
    except ValueError as error:
        print(type(error).__name__)
```

Most integer inputs must fit 64 bits without sign.
The `_128` functions take and give one Python integer of up to 128 bits.
The C library splits such a value into two 64-bit halves; Python does not.

## Dyadic rationals

`Dyadic(num, exp)` is the number `num / 2**exp`.
It is a frozen dataclass with the fields `num` and `exp`.
The constructor does not check or reduce the value; a function call checks it.

```python
import pyrmathcgt as cgt

value = cgt.simplest_between(cgt.Dyadic(1, 2), cgt.Dyadic(3, 2))
print(value, cgt.birthday(value))
```

`simplest_between` accepts `None` for a bound that is not there.

## Sequences in

An array input accepts a list, a tuple or another iterable of integers.
The pyo3 module reads an object with the buffer protocol directly when the item type fits.
An `array.array` is an example.

```python
from array import array

import pyrmathcgt as cgt

print(cgt.nim_winning_move([1, 2]), cgt.nim_winning_move((1, 2)))
print(cgt.misere_nim_is_p_position(array("Q", [1, 1])))
```

## Output lists

Some functions fill a list that you give, as the C library fills a buffer.
The length of the list sets how many values the function writes.
The list must be mutable; use a new list for each call.

```python
import pyrmathcgt as cgt

out = [0] * 8
cgt.subtraction_grundy([1, 2], out)
print(out)
```

`subtraction_grundy`, `octal_grundy`, `octal_period`, `hex_grundy` and `sign_expansion` use an output list.

## Results

A move or a pair is a tuple, and `None` means that no such move exists.
A dyadic result is a `Dyadic`.
`thermograph_of_number` gives a tuple: mast, temperature, left wall and right wall.

```python
import pyrmathcgt as cgt

print(cgt.nim_winning_move([1, 1]))
print(cgt.wythoff_pair(10))
```

## Errors

All errors of the library are subclasses of `CgtError`.
Each error class matches one kind of C status code (the low byte of the status).

| Python class | Status kind | Also a subclass of |
| --- | --- | --- |
| `InvalidInputError` | 1, invalid input | `ValueError` |
| `NoValueError` | 2, no value | `ArithmeticError` |
| `NullPointerError` | 3, null pointer | |
| `PanicError` | 4, panic | |
| `UnknownError` | other | |

The Rust errors `Error::InvalidInput` and `Error::NoValue` become the first two classes.
An error has the attributes `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
`position` is the index of the bad C argument, or `None`.

```python
import pyrmathcgt as cgt

try:
    cgt.simplest_between(cgt.Dyadic(3, 0), cgt.Dyadic(1, 0))
except cgt.CgtError as error:
    print(isinstance(error, cgt.InvalidInputError), error.status, error.name)
```

An input that the package cannot convert raises `ValueError` before the call.
A wrong call signature raises `TypeError`.

## Keyword arguments

Each function accepts its arguments by position or by name.
No parameter has a default value.

```python
import pyrmathcgt as cgt

print(cgt.nim_product(a=16, b=16))
```

## Threads and the GIL

You can call the functions from many threads at the same time.
The library keeps no state between calls.
The pyo3 module releases the GIL while the Rust code calculates (`Python::detach`).
The ctypes layer releases the GIL during each call into the C library.
Use a separate output list in each thread.

## Source package and free-threaded Python

The source package holds the Rust sources of the library, of `capi/` and of `python/pyo3/`, and no built library.
The pyo3 module links the C functions of `capi/` into itself (`keep.rs`, made by `tools/gen_keep.py`), and the ctypes layer loads them from the module file when it finds no other library.
The wheels for free-threaded Python 3.14t use the Cargo feature `free-threaded` in place of `abi3`, and the module declares that it runs without the GIL.

## Differences from the Rust API

- All functions are in one flat namespace. The Rust crate groups them in modules, for example `nim` and `wythoff`.
- A Rust `Result` error becomes a Python exception.
- A Rust `Option` becomes a value or `None`.
- The `_128` functions take one Python integer, not two 64-bit halves.
- `__version__` is the version of the native library.
