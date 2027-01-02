# pyrmathcgt

**Languages:** [Rust](https://github.com/ricemath/ricemath-cgt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cgt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cgt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cgt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cgt/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cgt/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cgt/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cgt/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cgt/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cgt/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cgt/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cgt/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cgt/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cgt/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cgt/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cgt/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cgt/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-cgt/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-cgt/blob/main/blood/README.md)

`pyrmathcgt` is the Python package of `ricemath-cgt`.
`ricemath-cgt` is a library of exact answers for two-player games with no luck. In these games, two players take turns, and the player who cannot move loses. Think of a pile of coins: each player takes some coins in turn, and the one who takes the last coin wins. The library tells you who wins, which move to play, and what value a position has. It never rounds a result. When the library cannot give an exact answer, it says so and does not guess. Game designers, puzzle makers, students and researchers use it.

You need no knowledge of Rust. You call plain Python functions with Python integers and lists.

## Install

```sh
pip install pyrmathcgt
```

- The package needs Python 3.11 or later (CPython).
- Wheels exist for Linux (x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (AMD64).
- A wheel has no runtime dependency. You do not need a Rust toolchain.
- The current release is 0.1.1 (2026-12-11).

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows | wheel (abi3, Python 3.11 or later) | on PyPI |
| Any platform with Rust (for example FreeBSD, riscv64 or ppc64le) | source package | not on PyPI yet |
| Free-threaded Python 3.14t | wheel for 3.14t | built in CI, not on PyPI yet |

Import the package in your program:

```python
import pyrmathcgt as cgt
```

For more, read the [install guide](https://github.com/ricemath/ricemath-cgt/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-cgt/blob/main/docs/python-wheels.md), the [Python notes](https://github.com/ricemath/ricemath-cgt/blob/main/docs/python-notes.md) and the [Python guide](https://github.com/ricemath/ricemath-cgt/blob/main/docs/python.md). The Python guide also explains how the package is built.

## Quick start

Three piles hold 3, 4 and 5 coins. Each player takes any number of coins from one pile. The player who takes the last coin wins. This program finds the winning move:

```python
import pyrmathcgt as cgt

move = cgt.nim_winning_move([3, 4, 5])
print(move)
```

The output is:

```text
(0, 1)
```

The move `(0, 1)` means: reduce the pile with index 0 to 1 coin.

When an input is not valid, the package raises an exception. This program shows it:

```python
import pyrmathcgt as cgt

try:
    cgt.nim_inverse(0)
except cgt.InvalidInputError as error:
    print("input", error.name, "-", error.reason)
```

The output is:

```text
input a - the nimber 0 has no inverse
```

## Functions

Words to know:

- **Heap:** a pile of tokens (coins or stones). Players take tokens from heaps.
- **Nimber:** a whole number that is used as the value of a game position. Nimbers have their own addition (XOR) and their own multiplication.
- **Nim product:** the product of two nimbers under the nimber rules. It is not the usual product.
- **Grundy value:** the nimber that stands for a position. A position with Grundy value 0 is a P-position.
- **P-position:** a position where the player who must move loses, if the other player plays well.
- **Dyadic rational:** a fraction `m / 2^k`, for example 3/4. The class `Dyadic` holds one. See [Number types](#number-types).

Not in this language: thermograph.

Nimber arithmetic, below `2^64`:

- [`nim_product`](#nim_product), [`nim_square`](#nim_square), [`nim_power`](#nim_power), [`nim_inverse`](#nim_inverse)
- [`nim_sqrt`](#nim_sqrt), [`nim_trace`](#nim_trace), [`nim_order`](#nim_order)
- [`nim_discrete_log`](#nim_discrete_log), [`nim_is_primitive`](#nim_is_primitive)

Nimber arithmetic, below `2^128`:

- [`nim_product_128`](#nim_product_128), [`nim_square_128`](#nim_square_128), [`nim_power_128`](#nim_power_128), [`nim_inverse_128`](#nim_inverse_128)

Nim and its variants:

- [`nim_winning_move`](#nim_winning_move), [`misere_nim_is_p_position`](#misere_nim_is_p_position), [`moore_nim_is_p_position`](#moore_nim_is_p_position)
- [`staircase_nim_winning_move`](#staircase_nim_winning_move), [`lasker_nim_grundy`](#lasker_nim_grundy), [`lasker_nim_is_p_position`](#lasker_nim_is_p_position)

Subtraction, octal and hexadecimal games:

- [`subtraction_grundy`](#subtraction_grundy), [`subtraction_period`](#subtraction_period)
- [`octal_grundy`](#octal_grundy), [`octal_period`](#octal_period), [`hex_grundy`](#hex_grundy)

Surreal numbers:

- [`birthday`](#birthday), [`simplest_between`](#simplest_between), [`sign_expansion`](#sign_expansion), [`from_sign_expansion`](#from_sign_expansion), [`canonical_options`](#canonical_options)

Hackenbush:

- [`blue_red_string_value`](#blue_red_string_value), [`green_tree_value`](#green_tree_value), [`green_graph_value`](#green_graph_value)

Wythoff's game:

- [`wythoff_pair`](#wythoff_pair), [`is_wythoff_p_position`](#is_wythoff_p_position), [`wythoff_winning_move`](#wythoff_winning_move)

Thermographs:

- [`thermograph_of_number`](#thermograph_of_number)

The package has no `_f32` forms. All results are exact integers or exact fractions.
Every example below starts with `import pyrmathcgt as cgt`.

### `nim_product`

- **In plain words:** Multiplies two nimbers by the nimber rules. Use it when you work with Grundy values and need the nimber product of two values.
- **Call:** `nim_product(a: int, b: int) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `int` | none | first nimber | 0 to 2^64 - 1 |
  | `b` | `int` | none | second nimber | 0 to 2^64 - 1 |

- **Result:** `int`, no unit. The nim product, from 0 to 2^64 - 1.
- **Errors:** none from the library. A number outside its limits raises `ValueError`.
- **Example:**

  ```python
  import pyrmathcgt as cgt

  print(cgt.nim_product(3, 5))
  ```

  ```text
  15
  ```

- **Method:** It splits each number in two halves and multiplies the halves with the nimber rules.

### `nim_square`

- **In plain words:** Gives the nim product of a nimber with itself. Use it when you need `a` times `a` under the nimber rules.
- **Call:** `nim_square(a: int) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `int` | none | the nimber | 0 to 2^64 - 1 |

- **Result:** `int`, no unit. The nim square, from 0 to 2^64 - 1.
- **Errors:** none from the library. A number outside its limits raises `ValueError`.
- **Example:**

  ```python
  import pyrmathcgt as cgt

  print(cgt.nim_square(2))
  ```

  ```text
  3
  ```

- **Method:** It calls the nim product with the same number twice.

### `nim_power`

- **In plain words:** Multiplies a nimber by itself `e` times under the nimber rules. Use it for repeated nimber products.
- **Call:** `nim_power(a: int, e: int) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `int` | none | the nimber | 0 to 2^64 - 1 |
  | `e` | `int` | none | the exponent | 0 to 2^64 - 1 |

- **Result:** `int`, no unit. The nim power. An exponent of 0 gives 1, also when `a` is 0.
- **Errors:** none from the library. A number outside its limits raises `ValueError`.
- **Example:**

  ```python
  import pyrmathcgt as cgt

  print(cgt.nim_power(2, 3))
  ```

  ```text
  1
  ```

- **Method:** It squares and multiplies along the bits of the exponent.

### `nim_inverse`

- **In plain words:** Finds the nimber that gives 1 when you multiply it with `a`. Use it to divide in nimber arithmetic.
- **Call:** `nim_inverse(a: int) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `int` | none | the nimber | 1 to 2^64 - 1 |

- **Result:** `int`, no unit. The nimber `x` with `a` times `x` equal to 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `a` is 0. The number 0 has no inverse. Pass a number from 1 up.
  - `ValueError`: `a` is outside its limits.
- **Example:**

  ```python
  import pyrmathcgt as cgt

  print(cgt.nim_inverse(2))
  ```

  ```text
  3
  ```

- **Method:** It raises `a` to the power 2^64 - 2.

### `nim_sqrt`

- **In plain words:** Finds the square root of a nimber. Every nimber has exactly one square root, so you can always ask.
- **Call:** `nim_sqrt(a: int) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `int` | none | the nimber | 0 to 2^64 - 1 |

- **Result:** `int`, no unit. The nimber whose nim square is `a`.
- **Errors:** none from the library. A number outside its limits raises `ValueError`.
- **Example:**

  ```python
  import pyrmathcgt as cgt

  print(cgt.nim_sqrt(4))
  ```

  ```text
  7
  ```

- **Method:** It raises `a` to the power 2^63, which undoes squaring.

### `nim_trace`

- **In plain words:** Reduces a nimber to a single bit, 0 or 1. Use it when you study the structure of the nimber field.
- **Call:** `nim_trace(a: int) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `int` | none | the nimber | 0 to 2^64 - 1 |

- **Result:** `int`, no unit. 0 or 1.
- **Errors:** none from the library. A number outside its limits raises `ValueError`.
- **Example:**

  ```python
  import pyrmathcgt as cgt

  print(cgt.nim_trace(5))
  ```

  ```text
  0
  ```

- **Method:** It adds (XOR) the 64 powers `a`, `a` squared, `a` to the power 4, and so on.

### `nim_order`

- **In plain words:** Tells you how many times you must multiply a nimber by itself to get 1. Use it to learn how large the cycle of a nimber is.
- **Call:** `nim_order(a: int) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `int` | none | the nimber | 1 to 2^64 - 1 |

- **Result:** `int`, no unit. The smallest exponent `e` above 0 with `a` to the power `e` equal to 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `a` is 0. Pass a number from 1 up.
  - `ValueError`: `a` is outside its limits.
- **Example:**

  ```python
  import pyrmathcgt as cgt

  print(cgt.nim_order(2))
  ```

  ```text
  3
  ```

- **Method:** It starts from 2^64 - 1 and removes each prime factor that is not needed.

### `nim_discrete_log`

- **In plain words:** Finds the exponent that turns one nimber into another. Use it when you know `base` and the target `a`, and you want the power.
- **Call:** `nim_discrete_log(base: int, a: int) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `base` | `int` | none | the base nimber | 1 to 2^64 - 1 |
  | `a` | `int` | none | the target nimber | 1 to 2^64 - 1 |

- **Result:** `int`, no unit. The smallest exponent `e`, 0 or more, with `base` to the power `e` equal to `a`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `base` or `a` is 0. Pass numbers from 1 up.
  - `NoValueError` (also an `ArithmeticError`): `a` is not a power of `base`. Choose another base, for example one that `nim_is_primitive` accepts.
  - `ValueError`: a number is outside its limits.
- **Example:**

  ```python
  import pyrmathcgt as cgt

  print(cgt.nim_discrete_log(2, 3))
  ```

  ```text
  2
  ```

- **Method:** It solves the problem in each small prime part of the group order and joins the parts.

### `nim_is_primitive`

- **In plain words:** Tells you if a nimber makes all other non-zero nimbers when you take its powers. Use it to find a good base for `nim_discrete_log`.
- **Call:** `nim_is_primitive(a: int) -> bool`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `int` | none | the nimber | 0 to 2^64 - 1 |

- **Result:** `bool`. `True` or `False`. The number 0 gives `False`.
- **Errors:** none from the library. A number outside its limits raises `ValueError`.
- **Example:**

  ```python
  import pyrmathcgt as cgt

  print(cgt.nim_is_primitive(2))
  ```

  ```text
  False
  ```

- **Method:** It checks that the order of `a` is 2^64 - 1.

### `nim_product_128`

- **In plain words:** Multiplies two large nimbers by the nimber rules. Use it when 64 bits are not enough.
- **Call:** `nim_product_128(a: int, b: int) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `int` | none | first nimber | 0 to 2^128 - 1 |
  | `b` | `int` | none | second nimber | 0 to 2^128 - 1 |

- **Result:** `int`, no unit. The nim product, from 0 to 2^128 - 1.
- **Errors:** none from the library. A number outside its limits raises `ValueError`.
- **Example:**

  ```python
  import pyrmathcgt as cgt

  print(cgt.nim_product_128(2**64, 2**64))
  ```

  ```text
  27670116110564327424
  ```

- **Method:** It splits each number in two 64-bit halves and uses the nimber rules on the halves.

### `nim_square_128`

- **In plain words:** Gives the nim square of a large nimber. Use it when 64 bits are not enough.
- **Call:** `nim_square_128(a: int) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `int` | none | the nimber | 0 to 2^128 - 1 |

- **Result:** `int`, no unit. The nim square, from 0 to 2^128 - 1.
- **Errors:** none from the library. A number outside its limits raises `ValueError`.
- **Example:**

  ```python
  import pyrmathcgt as cgt

  print(cgt.nim_square_128(2**64))
  ```

  ```text
  27670116110564327424
  ```

- **Method:** It takes the nim product of the number with itself.

### `nim_power_128`

- **In plain words:** Raises a large nimber to a power. Use it when 64 bits are not enough.
- **Call:** `nim_power_128(a: int, e: int) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `int` | none | the nimber | 0 to 2^128 - 1 |
  | `e` | `int` | none | the exponent | 0 to 2^128 - 1 |

- **Result:** `int`, no unit. The nim power. An exponent of 0 gives 1.
- **Errors:** none from the library. A number outside its limits raises `ValueError`.
- **Example:**

  ```python
  import pyrmathcgt as cgt

  print(cgt.nim_power_128(2**64, 3))
  ```

  ```text
  170141183460469231759357419826448433152
  ```

- **Method:** It squares and multiplies along the bits of the exponent.

### `nim_inverse_128`

- **In plain words:** Finds the inverse of a large nimber. Use it to divide when 64 bits are not enough.
- **Call:** `nim_inverse_128(a: int) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `int` | none | the nimber | 1 to 2^128 - 1 |

- **Result:** `int`, no unit. The nimber that gives 1 when you multiply it with `a`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `a` is 0. Pass a number from 1 up.
  - `ValueError`: `a` is outside its limits.
- **Example:**

  ```python
  import pyrmathcgt as cgt

  print(cgt.nim_inverse_128(2**64))
  ```

  ```text
  230834536417900505184213649228045032789
  ```

- **Method:** It raises `a` to the power 2^128 - 2.

### `nim_winning_move`

- **In plain words:** Tells you which heap to reduce, and to what size, so that you win at nim. Use it when it is your turn and the last token wins.
- **Call:** `nim_winning_move(heaps: Sequence[int]) -> tuple[int, int] | None`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `heaps` | sequence of `int` | tokens | the heap sizes | each 0 to 2^64 - 1; any length |

- **Result:** a tuple `(heap_index, new_size)`. The index counts from 0. The size is in tokens. It is not the number of tokens to take. The result is `None` when you are already in a losing position.
- **Errors:** none from the library. A number outside its limits raises `ValueError`.
- **Example:**

  ```python
  import pyrmathcgt as cgt

  print(cgt.nim_winning_move([3, 4, 5]))
  print(cgt.nim_winning_move([1, 1]))
  ```

  ```text
  (0, 1)
  None
  ```

- **Method:** It computes the nim sum and finds the first heap that can be reduced to cancel it.

### `misere_nim_is_p_position`

- **In plain words:** Tells you if the player to move loses at nim when the last token loses. Use it for the misere rule.
- **Call:** `misere_nim_is_p_position(heaps: Sequence[int]) -> bool`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `heaps` | sequence of `int` | tokens | the heap sizes | each 0 to 2^64 - 1; any length |

- **Result:** `bool`. `True` when the player to move loses. An empty list gives `False`.
- **Errors:** none from the library. A number outside its limits raises `ValueError`.
- **Example:**

  ```python
  import pyrmathcgt as cgt

  print(cgt.misere_nim_is_p_position([1, 1]))
  ```

  ```text
  False
  ```

- **Method:** It uses Bouton's rule: when all heaps hold at most 1 token, an odd count of 1-heaps loses; if not, a nim sum of 0 loses.

### `moore_nim_is_p_position`

- **In plain words:** Tells you if the player to move loses at Moore's nim. In this game, a move can take tokens from up to `k` heaps at once.
- **Call:** `moore_nim_is_p_position(heaps: Sequence[int], k: int) -> bool`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `heaps` | sequence of `int` | tokens | the heap sizes | each 0 to 2^64 - 1; any length |
  | `k` | `int` | heaps | how many heaps one move may touch | 1 to 2^32 - 1 |

- **Result:** `bool`. `True` when the player to move loses. An empty list gives `True`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `k` is 0. Pass `k` of 1 or more.
  - `ValueError`: a number is outside its limits.
- **Example:**

  ```python
  import pyrmathcgt as cgt

  print(cgt.moore_nim_is_p_position([1, 2, 3], 2))
  ```

  ```text
  False
  ```

- **Method:** It counts the 1-bits in each bit place over all heaps and checks that each count divides by `k + 1`.

### `staircase_nim_winning_move`

- **In plain words:** Tells you which move wins at staircase nim. In this game, coins sit on steps, and a move takes coins from a step to the step below.
- **Call:** `staircase_nim_winning_move(coins: Sequence[int]) -> tuple[int, int] | None`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `coins` | sequence of `int` | coins | the coin count on each step. Entry `i` is on step `i + 1`. | each 0 to 2^64 - 1; any length |

- **Result:** a tuple `(step_index, coins_to_move)`, or `None` when you are in a losing position.
- **Errors:** none from the library. A number outside its limits raises `ValueError`.
- **Example:**

  ```python
  import pyrmathcgt as cgt

  print(cgt.staircase_nim_winning_move([1, 2, 3]))
  print(cgt.staircase_nim_winning_move([0, 2, 0]))
  ```

  ```text
  (1, 2)
  None
  ```

- **Method:** It computes the nim sum of the coin counts on the odd steps and ignores the even steps.

### `lasker_nim_grundy`

- **In plain words:** Gives the Grundy value of one heap in Lasker's nim. In this game, a move takes tokens from a heap or splits a heap in two.
- **Call:** `lasker_nim_grundy(n: int) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `int` | tokens | the heap size | 0 to 2^64 - 1 |

- **Result:** `int`, no unit. The Grundy value. For the size 2^64 - 1 the true value does not fit, and the result is 2^64 - 1.
- **Errors:** none from the library. A number outside its limits raises `ValueError`.
- **Example:**

  ```python
  import pyrmathcgt as cgt

  print(cgt.lasker_nim_grundy(5))
  ```

  ```text
  5
  ```

- **Method:** It uses the size modulo 4: the value is `n` for 1 and 2, `n + 1` for 3, and `n - 1` for 0.

### `lasker_nim_is_p_position`

- **In plain words:** Tells you if the player to move loses at Lasker's nim. Use it to check a whole position.
- **Call:** `lasker_nim_is_p_position(heaps: Sequence[int]) -> bool`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `heaps` | sequence of `int` | tokens | the heap sizes | each 0 to 2^64 - 1; any length |

- **Result:** `bool`. `True` when the player to move loses. An empty list gives `True`.
- **Errors:** none from the library. A number outside its limits raises `ValueError`.
- **Example:**

  ```python
  import pyrmathcgt as cgt

  print(cgt.lasker_nim_is_p_position([4, 4]))
  ```

  ```text
  True
  ```

- **Method:** It checks that the nim sum of the Grundy values of the heaps is 0.

### `subtraction_grundy`

- **In plain words:** Gives the Grundy value of each heap size in a game where a move removes a number of tokens from a fixed list. Use it to find which heap sizes lose.
- **Call:** `subtraction_grundy(set_: Sequence[int], out: MutableSequence[int]) -> None`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `set_` | sequence of `int` | tokens | the allowed numbers of tokens to remove | not empty; strictly rising; each 1 to 64 |
  | `out` | `list` of `int` | none | the list to fill. Entry `n` gets the value for a heap of `n` tokens. | may be empty |

- **Result:** `None`. The list `out` is filled in place. Each value is at most the length of `set_`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `set_` is empty, not in strict order, has a repeat, or has a number outside 1 to 64. Correct `set_`.
  - `NoValueError` (also an `ArithmeticError`): a value does not fit.
- **Example:**

  ```python
  import pyrmathcgt as cgt

  values = [0] * 8
  cgt.subtraction_grundy([1, 2], values)
  print(values)
  ```

  ```text
  [0, 1, 2, 0, 1, 2, 0, 1]
  ```

- **Method:** It computes each value as the mex of the values of the heaps that one move reaches. The mex is the smallest whole number that is not in a list.

### `subtraction_period`

- **In plain words:** Tells you when the Grundy values of a subtraction game start to repeat and how long the repeating part is. Use it to describe all heap sizes at once.
- **Call:** `subtraction_period(set_: Sequence[int]) -> tuple[int, int] | None`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `set_` | sequence of `int` | tokens | the allowed numbers of tokens to remove | not empty; strictly rising; each 1 to 64 |

- **Result:** a tuple `(start, length)`. Both count heap sizes in tokens.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `set_` is not valid. Correct `set_`.
  - `NoValueError` (also an `ArithmeticError`): the search takes more than 2^24 steps.
- **Example:**

  ```python
  import pyrmathcgt as cgt

  print(cgt.subtraction_period([1, 2]))
  ```

  ```text
  (0, 3)
  ```

- **Method:** It follows the sequence in a window of fixed width until a window repeats.

### `octal_grundy`

- **In plain words:** Gives the Grundy value of each heap size in an octal game. Use it when a rule code such as `0.77` describes the game.
- **Call:** `octal_grundy(code: str, out: MutableSequence[int]) -> None`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `code` | `str` | none | the rule code | starts with `0.`, then 1 to 32 digits from 0 to 7; the last digit is not 0 |
  | `out` | `list` of `int` | none | the list to fill. Entry `n` gets the value for a heap of `n` tokens. | may be empty |

- **Result:** `None`. The list `out` is filled in place.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): the code has no `0.` start, has a wrong number of digits, has a wrong digit, or ends in 0. Correct `code`.
  - `NoValueError` (also an `ArithmeticError`): a value reaches 8192.
- **Example:**

  ```python
  import pyrmathcgt as cgt

  values = [0] * 8
  cgt.octal_grundy("0.77", values)
  print(values)
  ```

  ```text
  [0, 1, 2, 3, 1, 4, 3, 2]
  ```

- **Method:** It computes each value as the mex of the values of the positions that the code allows.

### `octal_period`

- **In plain words:** Fills in the Grundy values and tells you when they start to repeat, if the list is long enough to prove it. Use it to find the repeat of an octal game.
- **Call:** `octal_period(code: str, out: MutableSequence[int]) -> tuple[int, int] | None`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `code` | `str` | none | the rule code, as for `octal_grundy` | as for `octal_grundy` |
  | `out` | `list` of `int` | none | the list to fill. A longer list gives more proof. | may be empty |

- **Result:** a tuple `(start, length)` of the repeat, or `None` when the list is too short to prove a repeat. `None` does not prove that no repeat exists.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): the code is not valid. Correct `code`.
  - `NoValueError` (also an `ArithmeticError`): a value reaches 8192.
- **Example:**

  ```python
  import pyrmathcgt as cgt

  print(cgt.octal_period("0.77", [0] * 200))
  ```

  ```text
  (71, 12)
  ```

- **Method:** It fills the list and looks for the smallest repeat that the octal periodicity theorem proves.

### `hex_grundy`

- **In plain words:** Gives the Grundy value of each heap size in a hexadecimal game. These games also allow a heap to split in three.
- **Call:** `hex_grundy(code: str, out: MutableSequence[int]) -> None`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `code` | `str` | none | the rule code | starts with `d0.`, where `d0` is `0`, `4`, `8` or `c`; then 1 to 32 lowercase hexadecimal digits; the last digit is not 0, except that a single `0` is allowed when `d0` is not `0` |
  | `out` | `list` of `int` | none | the list to fill | may be empty |

- **Result:** `None`. The list `out` is filled in place.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): the code is not valid. Correct `code`.
  - `NoValueError` (also an `ArithmeticError`): a value reaches 8192.
- **Example:**

  ```python
  import pyrmathcgt as cgt

  values = [0] * 8
  cgt.hex_grundy("4.4", values)
  print(values)
  ```

  ```text
  [0, 0, 1, 2, 3, 1, 4, 3]
  ```

- **Method:** It computes each value as the mex of the values of the positions that the code allows.

### `birthday`

- **In plain words:** Tells you on which day a surreal number is made. A small number is made early. Use it to size the list for `sign_expansion`.
- **Call:** `birthday(x: Dyadic) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Dyadic` | none | the surreal number | `num` is a signed 64-bit integer; `exp` is 0 to 62 |

- **Result:** `int`, a count of days. Zero has birthday 0.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): the denominator in lowest terms is above 2^62. Use a smaller `exp`.
  - `ValueError`: `num` does not fit a signed 64-bit integer.
- **Example:**

  ```python
  import pyrmathcgt as cgt

  print(cgt.birthday(cgt.Dyadic(3, 2)))
  ```

  ```text
  3
  ```

- **Method:** An integer has its absolute value as birthday; any other number has the floor of its absolute value, plus 1, plus `k`.

### `simplest_between`

- **In plain words:** Finds the simplest surreal number between two bounds. Use it when you know an open range and want the number that is made first.
- **Call:** `simplest_between(lo: Dyadic | None, hi: Dyadic | None) -> Dyadic`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lo` | `Dyadic` or `None` | none | the lower bound; `None` means no bound | if both bounds exist, `lo` is below `hi` |
  | `hi` | `Dyadic` or `None` | none | the upper bound; `None` means no bound | if both bounds exist, `hi` is above `lo` |

- **Result:** `Dyadic`. The number with the smallest birthday that lies strictly between the bounds. With no bounds, the result is 0.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): both bounds exist and `lo` is not below `hi`. The error names `hi`. Swap or change the bounds.
  - `NoValueError` (also an `ArithmeticError`): the answer does not fit a dyadic rational.
- **Example:**

  ```python
  import pyrmathcgt as cgt

  print(cgt.simplest_between(cgt.Dyadic(1, 2), cgt.Dyadic(3, 2)))
  ```

  ```text
  Dyadic(num=1, exp=1)
  ```

  The result is 1/2.

- **Method:** It searches the integers and then the halves, quarters and so on, until a number lies in the range.

### `sign_expansion`

- **In plain words:** Writes a surreal number as a path of up and down steps from 0. Use it to see the number as a list of signs.
- **Call:** `sign_expansion(x: Dyadic, out: MutableSequence[int]) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Dyadic` | none | the surreal number | `num` is a signed 64-bit integer; `exp` is 0 to 62 |
  | `out` | `list` of `int` | none | the list of signs to fill | at least `birthday(x)` places |

- **Result:** `int`. The count of signs written. The signs in `out` are +1 or -1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `out` is too short. Nothing is written then. Pass a longer list.
- **Example:**

  ```python
  import pyrmathcgt as cgt

  signs = [0] * 8
  count = cgt.sign_expansion(cgt.Dyadic(3, 2), signs)
  print(count, signs)
  ```

  ```text
  3 [1, -1, 1, 0, 0, 0, 0, 0]
  ```

- **Method:** It walks from 0 to `x` in the tree of surreal numbers and records each step.

### `from_sign_expansion`

- **In plain words:** Turns a path of up and down steps back into a surreal number. Use it to read a list of signs.
- **Call:** `from_sign_expansion(signs: Sequence[int]) -> Dyadic`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `signs` | sequence of `int` | none | the path of steps | each +1 or -1; any length; an empty list means 0 |

- **Result:** `Dyadic`. The number at the end of the path.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an entry is not +1 or -1. Correct the entry.
  - `NoValueError` (also an `ArithmeticError`): the result does not fit a dyadic rational. Use a shorter path.
- **Example:**

  ```python
  import pyrmathcgt as cgt

  print(cgt.from_sign_expansion([1, -1]))
  ```

  ```text
  Dyadic(num=1, exp=1)
  ```

- **Method:** It walks from 0 in the tree of surreal numbers and follows each sign.

### `canonical_options`

- **In plain words:** Gives the left and right options that build a surreal number in its simplest form. Use it to see which two numbers make `x`.
- **Call:** `canonical_options(x: Dyadic) -> tuple[Dyadic | None, Dyadic | None]`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Dyadic` | none | the surreal number | `num` is a signed 64-bit integer; `exp` is 0 to 62 |

- **Result:** a tuple `(left, right)`. Each side is a `Dyadic` or `None`. Zero has no options. A whole number has only the option toward zero.
- **Errors:** `InvalidInputError` (also a `ValueError`) when `exp` is above 62. A `num` outside 64 bits raises `ValueError`.
- **Example:**

  ```python
  import pyrmathcgt as cgt

  print(cgt.canonical_options(cgt.Dyadic(3, 2)))
  ```

  ```text
  (Dyadic(num=1, exp=1), Dyadic(num=1, exp=0))
  ```

  The options of 3/4 are 1/2 and 1.

- **Method:** For `m / 2^k` with `k` at least 1, the options are `x` minus `1 / 2^k` and `x` plus `1 / 2^k`.

### `blue_red_string_value`

- **In plain words:** Gives the value of a stalk of blue and red edges. Blue edges help the left player. Red edges help the right player.
- **Call:** `blue_red_string_value(blue: Sequence[int]) -> Dyadic`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `blue` | sequence of `int` | none | the edges from the ground up. 1 is a blue edge. 0 is a red edge. | each 0 or 1; may be empty |

- **Result:** `Dyadic`. The exact value. An empty list gives 0.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an entry is not 0 or 1. Correct the entry.
  - `NoValueError` (also an `ArithmeticError`): the value does not fit a dyadic rational. Use a shorter stalk.
- **Example:**

  ```python
  import pyrmathcgt as cgt

  print(cgt.blue_red_string_value([1, 0, 1]))
  ```

  ```text
  Dyadic(num=3, exp=2)
  ```

  The value is 3/4.

- **Method:** It uses Berlekamp's rule: the first run of one colour counts whole, and each later edge counts half as much as the one before.

### `green_tree_value`

- **In plain words:** Gives the nimber of a green tree. Both players may cut any edge of a green tree. Use it to find who wins.
- **Call:** `green_tree_value(parent: Sequence[int]) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `parent` | sequence of `int` | none | one entry for each edge. Vertex 0 is the ground. Entry `i - 1` is the parent of vertex `i`. | each entry is below its vertex; at most 256 edges; each entry fits 32 bits |

- **Result:** `int`, no unit. The nimber of the tree. An empty list gives 0.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a parent index is not below its vertex, or there are more than 256 edges. Correct `parent`.
  - `NoValueError` (also an `ArithmeticError`): a value does not fit.
- **Example:**

  ```python
  import pyrmathcgt as cgt

  print(cgt.green_tree_value([0, 0, 1]))
  ```

  ```text
  3
  ```

- **Method:** It uses the colon principle: the value of a vertex is the nim sum of the values of its children, each plus 1.

### `green_graph_value`

- **In plain words:** Gives the nimber of a green drawing that may have loops and cycles. Use it when the picture is not a tree.
- **Call:** `green_graph_value(edges: Sequence[int]) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `edges` | sequence of `int` | none | the vertex labels, two for each edge, in one flat list. Label 0 is the ground. | each label 0 to 256; at most 256 edges |

- **Result:** `int`, no unit. The nimber of the drawing. An empty list gives 0.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): there are more than 256 edges, or a label is above 256. Correct `edges`.
  - `NoValueError` (also an `ArithmeticError`): overflow.
- **Example:**

  ```python
  import pyrmathcgt as cgt

  print(cgt.green_graph_value([0, 1, 1, 2, 2, 0]))
  ```

  ```text
  1
  ```

  The edges are 0-1, 1-2 and 2-0.

- **Method:** It finds the bridges of the drawing, fuses the other parts, and uses the colon principle.

### `wythoff_pair`

- **In plain words:** Gives the `k`-th losing position of Wythoff's game. Use it to list all losing positions in order.
- **Call:** `wythoff_pair(k: int) -> tuple[int, int] | None`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `k` | `int` | none | the index of the pair | 0 to 2^64 - 1 |

- **Result:** a tuple of two heap sizes in tokens, the smaller first. The index 0 gives `(0, 0)`.
- **Errors:**
  - `NoValueError` (also an `ArithmeticError`): the larger heap does not fit in 64 bits. Use a smaller `k`.
  - `ValueError`: `k` is outside its limits.
- **Example:**

  ```python
  import pyrmathcgt as cgt

  print(cgt.wythoff_pair(10))
  ```

  ```text
  (16, 26)
  ```

- **Method:** The smaller heap is `k` times the golden ratio, rounded down. The larger heap is the smaller one plus `k`.

### `is_wythoff_p_position`

- **In plain words:** Tells you if the player to move loses at Wythoff's game. Use it to check a position.
- **Call:** `is_wythoff_p_position(a: int, b: int) -> bool`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `int` | tokens | size of the first heap | 0 to 2^64 - 1 |
  | `b` | `int` | tokens | size of the second heap | 0 to 2^64 - 1 |

- **Result:** `bool`. `True` when the player to move loses. The order of `a` and `b` does not matter. The position (0, 0) gives `True`.
- **Errors:** none from the library. A number outside its limits raises `ValueError`.
- **Example:**

  ```python
  import pyrmathcgt as cgt

  print(cgt.is_wythoff_p_position(16, 26))
  ```

  ```text
  True
  ```

- **Method:** It checks if the pair is one of the pairs from `wythoff_pair`.

### `wythoff_winning_move`

- **In plain words:** Tells you what heap sizes to leave so that you win at Wythoff's game. A move takes tokens from one heap, or the same number from both.
- **Call:** `wythoff_winning_move(a: int, b: int) -> tuple[int, int] | None`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `int` | tokens | size of the first heap | 0 to 2^64 - 1 |
  | `b` | `int` | tokens | size of the second heap | 0 to 2^64 - 1 |

- **Result:** a tuple with the new heap sizes, in the same order as the input. The result is `None` when the position is already losing.
- **Errors:** none from the library. A number outside its limits raises `ValueError`.
- **Example:**

  ```python
  import pyrmathcgt as cgt

  print(cgt.wythoff_winning_move(5, 9))
  print(cgt.wythoff_winning_move(16, 26))
  ```

  ```text
  (5, 3)
  None
  ```

- **Method:** It finds a losing position that one move can reach, and it keeps the most tokens.

### `thermograph_of_number`

- **In plain words:** Builds the thermograph of a surreal number. Use it as a base to build the thermograph of a game.
- **Call:** `thermograph_of_number(x: Dyadic) -> tuple[Dyadic, Dyadic, tuple[tuple[Dyadic, Dyadic], ...], tuple[tuple[Dyadic, Dyadic], ...]]`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Dyadic` | none | the surreal number | `num` is a signed 64-bit integer; `exp` is 0 to 62 |

- **Result:** a tuple `(mast, temperature, left_wall, right_wall)`.
  - `mast`: a `Dyadic`, the mean value of the game. It equals `x`.
  - `temperature`: a `Dyadic`. A whole number has temperature -1. Another number `m / 2^k` has temperature -1 / 2^k.
  - `left_wall` and `right_wall`: tuples of points. Each point is a pair `(temperature, value)` of `Dyadic` values.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `exp` is above 62.
  - `NoValueError` (also an `ArithmeticError`): a coordinate does not fit a dyadic rational, or a wall needs more than 32 points.
- **Example:**

  ```python
  import pyrmathcgt as cgt

  mast, temperature, left, right = cgt.thermograph_of_number(cgt.Dyadic(3, 2))
  print(mast)
  print(temperature)
  print(len(left), len(right))
  ```

  ```text
  Dyadic(num=3, exp=2)
  Dyadic(num=-1, exp=2)
  3 2
  ```

- **Method:** It builds two vertical walls at the value of the number.

## Errors

Every library error is a subclass of `CgtError`. Read these attributes in an `except` block:

- `kind_name`: the kind of error, for example `invalid_input`.
- `name`: the name of the input that caused the error, for example `a`.
- `reason`: a sentence that explains the error.
- `position`: the position of the argument, counted from 0, or `None`.

```python
import pyrmathcgt as cgt

try:
    cgt.moore_nim_is_p_position([1, 2, 3], 0)
except cgt.InvalidInputError as error:
    print(error.kind_name, error.name, error.reason)
    print(isinstance(error, ValueError))
```

The output is:

```text
invalid_input k k must be at least 1
True
```

The classes are:

- `InvalidInputError`: an input is not valid. It is also a built-in `ValueError`.
- `NoValueError`: the input is valid, but the exact result does not exist or does not fit the result type. It is also a built-in `ArithmeticError`.
- `NullPointerError`, `PanicError`, `UnknownError`: internal failures. You should not see them.

Python raises other errors before the library runs:

- A number that is not an integer, or is outside its limits, raises `ValueError`.
- A wrong number of arguments raises `TypeError`.
- `LibraryNotFoundError` is an `OSError`. It means that the native library file is missing.

## Number types

All functions in the number-form list use exact whole numbers or `Dyadic` values.
They have no extra `float`, `numpy.float32`, measured-number, `_ratio` or `_i64`
forms. Rounding a heap size, nimber or game value would change the input.
Python integers already carry whole numbers exactly within the limits below;
`Dyadic` carries the supported fractions without rounding.
There is no conversion from `fractions.Fraction`, and results use `Dyadic`
instead of `fractions.Fraction`. A dyadic denominator is a power of two and
cannot be zero. Lists, graph edges and output buffers keep their existing
integer and dyadic types as well.

- Inputs are Python integers. Results are Python integers, `bool` values, tuples or `Dyadic` values.
- Unsigned inputs must fit 64 bits. The `_128` functions accept 128 bits.
- Moore's `k` and the vertex entries of trees and graphs must fit 32 bits.
- `Dyadic(num, exp)` is the fraction `num / 2**exp`. For example, `Dyadic(3, 2)` is 3/4.
- `num` must fit a signed 64-bit integer. `exp` must be at most 62.
- The constructor of `Dyadic` does not check or reduce the value. A function call checks it.
- Array inputs accept integer sequences. Use a list for each output buffer.
- Heap sizes count tokens. Nimbers, game values and temperatures have no unit.

An integer above the range where a `float` holds every whole number stays exact:

```python
import pyrmathcgt as cgt

print(cgt.nim_product(2**53 + 1, 1))
print(cgt.from_sign_expansion([1, -1]))
```

```text
9007199254740993
Dyadic(num=1, exp=1)
```

## Accuracy

All results are exact, so there is no rounding error.
The [validation report](https://github.com/ricemath/ricemath-cgt/blob/main/docs/validation-report.json) compares 26 functions of the Rust core with their expected outputs.
It has 1961 test rows: 1840 rows of exact output and 121 rows of errors.
The largest error is 0: the tests compare every output field for equality, with no tolerance.
The report does not cover the functions that were added later.
One of its 26 functions, the general `thermograph`, is not in this package.
Speed is not measured.

## Release notes

- **Unreleased:** the library has 37 functions in all. Eleven are new since 0.1.0: `nim_discrete_log`, `nim_is_primitive`, `nim_product_128`, `nim_square_128`, `nim_power_128`, `nim_inverse_128`, `staircase_nim_winning_move`, `lasker_nim_grundy`, `lasker_nim_is_p_position`, `hex_grundy` and `green_graph_value`.
- **0.1.1 (2026-12-11):** `pyrmathcgt` on PyPI. It has the same functions as the Rust crate `ricemath-cgt` 0.1.1.

For the full list, read the [CHANGELOG](https://github.com/ricemath/ricemath-cgt/blob/main/CHANGELOG.d/).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-cgt/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
