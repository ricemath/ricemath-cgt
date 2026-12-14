# ricemath-cgt, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-cgt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cgt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cgt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cgt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cgt/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-cgt/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cgt/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-cgt/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#vb)

`ricemath-cgt` is a library of exact answers for two-player games with no luck. In these games, two players take turns, and the player who cannot move loses. Think of a pile of coins: each player takes some coins in turn, and the one who takes the last coin wins. The library tells you who wins, which move to play, and what value a position has. It never rounds a result. When the library cannot give an exact answer, it says so and does not guess. Game designers, puzzle makers, students and researchers use it. For example, take three piles of 3, 4 and 5 coins. Call `nim_winning_move` with the list `[3, 4, 5]`. It tells you to reduce the first pile to 1 coin, and then the other player is in a losing position.

In MATLAB and Octave, you call each function as `ricemath.cgt.<name>`. The package `+ricemath/+cgt` holds one function for each library function.

## Install

This binding is in this repository only. It is in no package registry. Build it from a checkout:

```sh
cargo build --release -p ricemath-cgt-capi
mkdir -p target/matlab
mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_cgt_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_cgt_mex.mex
```

Then add the folders to the path:

```matlab
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

- **Octave:** version 8.0.0 or later. The checks build and test the binding with Octave on Linux.
- **MATLAB:** the gateway uses the MEX interface (`mex.h`). The checks of this repository do not run MATLAB, so a MATLAB build is not tested.
- **Difference:** Octave builds the gateway with `mkoctfile --mex`. MATLAB uses its own `mex` command. The function calls are the same.

## Quick start

A program that gets a result:

```matlab
product = ricemath.cgt.nim_product(16, 16);
fprintf('%d\n', double(product));
```

<!-- example nim_product 16;16 -->

```text
exact result: 24
```

A program that shows an error. The inverse of the nimber 0 does not exist:

```matlab
try
    ricemath.cgt.nim_inverse(0);
catch fault
    disp(fault.identifier);
    disp(fault.message);
end
```

```text
ricemath:cgt:invalid_input
invalid input a: the nimber 0 has no inverse
```

## Functions

Each function has its own section. Every function returns an exact result.

Not in this language: thermograph

- [`birthday`](#birthday)
- [`blue_red_string_value`](#blue_red_string_value)
- [`canonical_options`](#canonical_options)
- [`from_sign_expansion`](#from_sign_expansion)
- [`green_graph_value`](#green_graph_value)
- [`green_tree_value`](#green_tree_value)
- [`hex_grundy`](#hex_grundy)
- [`is_wythoff_p_position`](#is_wythoff_p_position)
- [`lasker_nim_grundy`](#lasker_nim_grundy)
- [`lasker_nim_is_p_position`](#lasker_nim_is_p_position)
- [`misere_nim_is_p_position`](#misere_nim_is_p_position)
- [`moore_nim_is_p_position`](#moore_nim_is_p_position)
- [`nim_discrete_log`](#nim_discrete_log)
- [`nim_inverse`](#nim_inverse)
- [`nim_inverse_128`](#nim_inverse_128)
- [`nim_is_primitive`](#nim_is_primitive)
- [`nim_order`](#nim_order)
- [`nim_power`](#nim_power)
- [`nim_power_128`](#nim_power_128)
- [`nim_product`](#nim_product)
- [`nim_product_128`](#nim_product_128)
- [`nim_sqrt`](#nim_sqrt)
- [`nim_square`](#nim_square)
- [`nim_square_128`](#nim_square_128)
- [`nim_trace`](#nim_trace)
- [`nim_winning_move`](#nim_winning_move)
- [`octal_grundy`](#octal_grundy)
- [`octal_period`](#octal_period)
- [`sign_expansion`](#sign_expansion)
- [`simplest_between`](#simplest_between)
- [`staircase_nim_winning_move`](#staircase_nim_winning_move)
- [`subtraction_grundy`](#subtraction_grundy)
- [`subtraction_period`](#subtraction_period)
- [`thermograph_of_number`](#thermograph_of_number)
- [`version`](#version)
- [`wythoff_pair`](#wythoff_pair)
- [`wythoff_winning_move`](#wythoff_winning_move)

### `birthday`

- **In plain words:** Tells you on which day a surreal number is made. A small number is made early. Use it to size the list for `sign_expansion`.
- **Call:** `result = ricemath.cgt.birthday(x)` or `[result, err] = ricemath.cgt.birthday(x)`
- **Inputs:** `x`: a dyadic rational `m / 2^k`, with `m` a 64-bit signed whole number and `k` from 0 to 62. In MATLAB and Octave:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `x` | struct with fields `num` and `exp` | none | Two cells: signed whole numerator in -(2^53-1)..2^53-1, exponent in 0..62; value numerator/2^exponent. | -(2^53-1)..2^53-1 |

- **Result:** the birthday, a whole number of days. Zero has birthday 0. MATLAB and Octave return a native integer array, or a struct (`num`, `exp`) for a fraction.
- **Errors:** it never fails. With one output, MATLAB raises the error `ricemath:cgt:invalid_input` or `ricemath:cgt:no_value`. With two outputs, `err` holds the details. Correct the input that the message names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example birthday -9 -->

  ```matlab
  result = ricemath.cgt.birthday(struct('num', -9, 'exp', 0))
  ```

  ```text
  exact result: 9
  ```
- **Method:** An integer has its absolute value as birthday; any other number has the floor of its absolute value, plus 1, plus `k`.

### `blue_red_string_value`

- **In plain words:** Gives the value of a stalk of blue and red edges. Blue edges help the left player. Red edges help the right player.
- **Call:** `result = ricemath.cgt.blue_red_string_value(blue)` or `[result, err] = ricemath.cgt.blue_red_string_value(blue)`
- **Inputs:** `blue`: a list of true or false values, from the ground up. True is a blue edge. False is a red edge. The list can be empty. In MATLAB and Octave:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `blue` | real vector of whole numbers | none | Edge flags, row by row: 1 blue, 0 red; empty gives zero. | see meaning |

- **Result:** the exact value, a dyadic rational. An empty list gives 0. MATLAB and Octave return a native integer array, or a struct (`num`, `exp`) for a fraction.
- **Errors:** the value does not fit a dyadic rational (`NoValue`). With one output, MATLAB raises the error `ricemath:cgt:invalid_input` or `ricemath:cgt:no_value`. With two outputs, `err` holds the details. Correct the input that the message names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example blue_red_string_value B -->

  ```matlab
  result = ricemath.cgt.blue_red_string_value([B])
  ```

  ```text
  exact result: 1
  ```
- **Method:** It uses Berlekamp's rule: the first run of one colour counts whole, and each later edge counts half as much as the one before.

### `canonical_options`

- **In plain words:** Gives the left and right options that build a surreal number in its simplest form. Use it to see which two numbers make `x`.
- **Call:** `result = ricemath.cgt.canonical_options(x)` or `[result, err] = ricemath.cgt.canonical_options(x)`
- **Inputs:** `x`: a dyadic rational. In MATLAB and Octave:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `x` | struct with fields `num` and `exp` | none | Two cells: signed whole numerator within 2^53-1 in magnitude, exponent 0..62; value numerator/2^exponent. | 0..62 |

- **Result:** a pair. Each side is a number or nothing. Zero has no options. A whole number has only the option toward zero. MATLAB and Octave return a struct with the fields of the result.
- **Errors:** it never fails. With one output, MATLAB raises the error `ricemath:cgt:invalid_input` or `ricemath:cgt:no_value`. With two outputs, `err` holds the details. Correct the input that the message names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example canonical_options -9 -->

  ```matlab
  result = ricemath.cgt.canonical_options(struct('num', -9, 'exp', 0))
  ```

  ```text
  exact result: none;-8
  ```
- **Method:** For `m / 2^k` with `k` at least 1, the options are `x` minus `1 / 2^k` and `x` plus `1 / 2^k`.

### `from_sign_expansion`

- **In plain words:** Turns a path of up and down steps back into a surreal number. Use it to read a list of signs.
- **Call:** `result = ricemath.cgt.from_sign_expansion(signs)` or `[result, err] = ricemath.cgt.from_sign_expansion(signs)`
- **Inputs:** `signs`: a list of +1 and -1 values. It can have any length. An empty list means 0. In MATLAB and Octave:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `signs` | real vector of whole numbers | none | Dimensionless signs -1 or +1, row by row; empty gives zero. | see meaning |

- **Result:** the dyadic rational at the end of the path. MATLAB and Octave return a native integer array, or a struct (`num`, `exp`) for a fraction.
- **Errors:** an entry is not +1 or -1 (`InvalidInput` for `signs`). It fails with `NoValue` when the result does not fit a dyadic rational. With one output, MATLAB raises the error `ricemath:cgt:invalid_input` or `ricemath:cgt:no_value`. With two outputs, `err` holds the details. Correct the input that the message names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example from_sign_expansion - -->

  ```matlab
  result = ricemath.cgt.from_sign_expansion([-])
  ```

  ```text
  exact result: -1
  ```
- **Method:** It walks from 0 in the tree of surreal numbers and follows each sign.

### `green_graph_value`

- **In plain words:** Gives the nimber of a green drawing that may have loops and cycles. Use it when the picture is not a tree.
- **Call:** `result = ricemath.cgt.green_graph_value(edges)` or `[result, err] = ricemath.cgt.green_graph_value(edges)`
- **Inputs:** `edges`: a list of pairs of vertex labels, from 0 to 256. Label 0 is the ground. There are at most 256 edges. In MATLAB and Octave:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `edges` | real array with two columns | none | At most 256 rows of two vertex indices in 0..256; vertex 0 is ground. | 0..256 |

- **Result:** the nimber of the drawing. An empty list gives 0. MATLAB and Octave return a native integer array, or a struct (`num`, `exp`) for a fraction.
- **Errors:** there are more than 256 edges or a label is above 256 (`InvalidInput` for `edges`). It fails with `NoValue` on overflow. With one output, MATLAB raises the error `ricemath:cgt:invalid_input` or `ricemath:cgt:no_value`. With two outputs, `err` holds the details. Correct the input that the message names.
- **Example:** this function has no row in the exact results table yet, so this page shows no printed result for it.
- **Method:** It finds the bridges of the drawing, fuses the other parts, and uses the colon principle.

### `green_tree_value`

- **In plain words:** Gives the nimber of a green tree. Both players may cut any edge of a green tree. Use it to find who wins.
- **Call:** `result = ricemath.cgt.green_tree_value(parent)` or `[result, err] = ricemath.cgt.green_tree_value(parent)`
- **Inputs:** `parent`: a list with one entry for each edge. Vertex 0 is the ground. Entry `i - 1` is the parent of vertex `i`, and it must be below `i`. There are at most 256 edges. In MATLAB and Octave:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `parent` | real vector of whole numbers | none | Parent vertex indices, row by row, at most 256 edges; entry i-1 is in 0..i-1. | 0..i-1 |

- **Result:** the nimber of the tree. An empty list gives 0. MATLAB and Octave return a native integer array, or a struct (`num`, `exp`) for a fraction.
- **Errors:** a parent index is not below its vertex, or there are more than 256 edges (`InvalidInput` for `parent`). It fails with `NoValue` when a value does not fit. With one output, MATLAB raises the error `ricemath:cgt:invalid_input` or `ricemath:cgt:no_value`. With two outputs, `err` holds the details. Correct the input that the message names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example green_tree_value 0 -->

  ```matlab
  result = ricemath.cgt.green_tree_value([0])
  ```

  ```text
  exact result: 1
  ```
- **Method:** It uses the colon principle: the value of a vertex is the nim sum of the values of its children, each plus 1.

### `hex_grundy`

- **In plain words:** Gives the Grundy value of each heap size in a hexadecimal game. These games also allow a heap to split in three.
- **Call:** `result = ricemath.cgt.hex_grundy(code, out_len)` or `[result, err] = ricemath.cgt.hex_grundy(code, out_len)`
- **Inputs:** `code`: text that starts with `d0.`, where `d0` is one of `0`, `4`, `8` or `c`. Then come 1 to 32 lowercase hexadecimal digits. The last digit is not 0, except that a single `0` is allowed when `d0` is not `0`. `out`: a list to fill. It can be empty. In MATLAB and Octave:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `code` | char row vector | none | Text d0. followed by 1..32 lowercase hex digits; d0 is 0, 4, 8 or c; ending nonzero, or a single 0 when d0 is nonzero. | 1..32 |
  | `out_len` | real whole number (double, uint64 or int64) | none | Number of heap sizes, whole number in 0..16777216. | 0..16777216 |

- **Result:** nothing, but `out` is filled. MATLAB and Octave return a native integer array, or a struct (`num`, `exp`) for a fraction.
- **Errors:** the code is not valid (`InvalidInput` for `code`), or a value reaches 8192 (`NoValue`). With one output, MATLAB raises the error `ricemath:cgt:invalid_input` or `ricemath:cgt:no_value`. With two outputs, `err` holds the details. Correct the input that the message names.
- **Example:** this function has no row in the exact results table yet, so this page shows no printed result for it.
- **Method:** It computes each value as the mex of the values of the positions that the code allows.

### `is_wythoff_p_position`

- **In plain words:** Tells you if the player to move loses at Wythoff's game. Use it to check a position.
- **Call:** `result = ricemath.cgt.is_wythoff_p_position(a, b)` or `[result, err] = ricemath.cgt.is_wythoff_p_position(a, b)`
- **Inputs:** `a` and `b`: the two heap sizes in tokens, each from 0 to 2^64 - 1. The order does not matter. In MATLAB and Octave:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `a` | real whole number (double, uint64 or int64) | tokens | Token count, whole number in 0..2^53-1. | 0..2^53-1 |
  | `b` | real whole number (double, uint64 or int64) | tokens | Token count, whole number in 0..2^53-1. | 0..2^53-1 |

- **Result:** true when the player to move loses. The position (0, 0) gives true. MATLAB and Octave return a native integer array, or a struct (`num`, `exp`) for a fraction.
- **Errors:** it never fails. With one output, MATLAB raises the error `ricemath:cgt:invalid_input` or `ricemath:cgt:no_value`. With two outputs, `err` holds the details. Correct the input that the message names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example is_wythoff_p_position 0;0 -->

  ```matlab
  result = ricemath.cgt.is_wythoff_p_position(0, 0)
  ```

  ```text
  exact result: true
  ```
- **Method:** It checks if the pair is one of the pairs from `wythoff_pair`.

### `lasker_nim_grundy`

- **In plain words:** Gives the Grundy value of one heap in Lasker's nim. In this game, a move takes tokens from a heap or splits a heap in two.
- **Call:** `result = ricemath.cgt.lasker_nim_grundy(n)` or `[result, err] = ricemath.cgt.lasker_nim_grundy(n)`
- **Inputs:** `n`: the heap size in tokens, from 0 to 2^64 - 1. In MATLAB and Octave:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `n` | real whole number (double, uint64 or int64) | tokens | Token count, whole number in 0..2^53-1 (exact worksheet input). | 0..2^53-1 |

- **Result:** the Grundy value. For the size 2^64 - 1 the true value does not fit, and the result is 2^64 - 1. MATLAB and Octave return a native integer array, or a struct (`num`, `exp`) for a fraction.
- **Errors:** it never fails. With one output, MATLAB raises the error `ricemath:cgt:invalid_input` or `ricemath:cgt:no_value`. With two outputs, `err` holds the details. Correct the input that the message names.
- **Example:** this function has no row in the exact results table yet, so this page shows no printed result for it.
- **Method:** It uses the size modulo 4: the value is `n` for 1 and 2, `n + 1` for 3, and `n - 1` for 0.

### `lasker_nim_is_p_position`

- **In plain words:** Tells you if the player to move loses at Lasker's nim. Use it to check a whole position.
- **Call:** `result = ricemath.cgt.lasker_nim_is_p_position(heaps)` or `[result, err] = ricemath.cgt.lasker_nim_is_p_position(heaps)`
- **Inputs:** `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. The list can have any length. In MATLAB and Octave:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `heaps` | real vector of whole numbers | tokens | Token counts, row by row, whole numbers in 0..2^53-1; empty allowed. | 0..2^53-1 |

- **Result:** true when the player to move loses. An empty list gives true. MATLAB and Octave return a native integer array, or a struct (`num`, `exp`) for a fraction.
- **Errors:** it never fails. With one output, MATLAB raises the error `ricemath:cgt:invalid_input` or `ricemath:cgt:no_value`. With two outputs, `err` holds the details. Correct the input that the message names.
- **Example:** this function has no row in the exact results table yet, so this page shows no printed result for it.
- **Method:** It checks that the nim sum of the Grundy values of the heaps is 0.

### `misere_nim_is_p_position`

- **In plain words:** Tells you if the player to move loses at nim when the last token loses. Use it for the misere rule.
- **Call:** `result = ricemath.cgt.misere_nim_is_p_position(heaps)` or `[result, err] = ricemath.cgt.misere_nim_is_p_position(heaps)`
- **Inputs:** `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. The list can have any length. In MATLAB and Octave:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `heaps` | real vector of whole numbers | tokens | Token counts, row by row, whole numbers in 0..2^53-1; empty allowed. | 0..2^53-1 |

- **Result:** true when the player to move loses, and false if not. An empty list gives false. MATLAB and Octave return a native integer array, or a struct (`num`, `exp`) for a fraction.
- **Errors:** it never fails. With one output, MATLAB raises the error `ricemath:cgt:invalid_input` or `ricemath:cgt:no_value`. With two outputs, `err` holds the details. Correct the input that the message names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example misere_nim_is_p_position 1 -->

  ```matlab
  result = ricemath.cgt.misere_nim_is_p_position([1])
  ```

  ```text
  exact result: true
  ```
- **Method:** It uses Bouton's rule: when all heaps hold at most 1 token, an odd count of 1-heaps loses; if not, a nim sum of 0 loses.

### `moore_nim_is_p_position`

- **In plain words:** Tells you if the player to move loses at Moore's nim. In this game, a move can take tokens from up to `k` heaps at once.
- **Call:** `result = ricemath.cgt.moore_nim_is_p_position(heaps, k)` or `[result, err] = ricemath.cgt.moore_nim_is_p_position(heaps, k)`
- **Inputs:** `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. `k`: how many heaps one move may touch, from 1 to 2^32 - 1. In MATLAB and Octave:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `heaps` | real vector of whole numbers | tokens | Token counts, row by row, whole numbers in 0..2^53-1; empty allowed. | 0..2^53-1 |
  | `k` | real whole number (double, uint64 or int64) | none | Maximum heaps changed per move, whole number in 1..2^32-1. | 1..2^32-1 |

- **Result:** true when the player to move loses. An empty list gives true. MATLAB and Octave return a native integer array, or a struct (`num`, `exp`) for a fraction.
- **Errors:** `k` is 0. The error is `InvalidInput` for `k`. With one output, MATLAB raises the error `ricemath:cgt:invalid_input` or `ricemath:cgt:no_value`. With two outputs, `err` holds the details. Correct the input that the message names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example moore_nim_is_p_position 0;1 -->

  ```matlab
  result = ricemath.cgt.moore_nim_is_p_position([0], 1)
  ```

  ```text
  exact result: true
  ```
- **Method:** It counts the 1-bits in each bit place over all heaps and checks that each count divides by `k + 1`.

### `nim_discrete_log`

- **In plain words:** Finds the exponent that turns one nimber into another. Use it when you know `base` and the target `a`, and you want the power.
- **Call:** `result = ricemath.cgt.nim_discrete_log(base, a)` or `[result, err] = ricemath.cgt.nim_discrete_log(base, a)`
- **Inputs:** `base`: a nimber from 1 to 2^64 - 1. `a`: a nimber from 1 to 2^64 - 1. Neither has a unit. In MATLAB and Octave:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `base` | real whole number (double, uint64 or int64) | none | Dimensionless nimber, whole number in 1..2^53-1 (exact worksheet input). | 1..2^53-1 |
  | `a` | real whole number (double, uint64 or int64) | none | Dimensionless nimber, whole number in 1..2^53-1 (exact worksheet input). | 1..2^53-1 |

- **Result:** the smallest exponent `e`, 0 or more, with `base` to the power `e` equal to `a`. MATLAB and Octave return a native integer array, or a struct (`num`, `exp`) for a fraction.
- **Errors:** `base` or `a` is 0 (`InvalidInput`), or `a` is not a power of `base` (`NoValue`). With one output, MATLAB raises the error `ricemath:cgt:invalid_input` or `ricemath:cgt:no_value`. With two outputs, `err` holds the details. Correct the input that the message names.
- **Example:** this function has no row in the exact results table yet, so this page shows no printed result for it.
- **Method:** It solves the problem in each small prime part of the group order and joins the parts.

### `nim_inverse`

- **In plain words:** Finds the nimber that gives 1 when you multiply it with `a`. Use it to divide in nimber arithmetic.
- **Call:** `result = ricemath.cgt.nim_inverse(a)` or `[result, err] = ricemath.cgt.nim_inverse(a)`
- **Inputs:** `a`: a nimber from 1 to 2^64 - 1. It has no unit. In MATLAB and Octave:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `a` | real whole number (double, uint64 or int64) | none | Dimensionless nimber, whole number in 1..2^53-1 (exact worksheet input). | 1..2^53-1 |

- **Result:** the nimber `x` with `a` times `x` equal to 1. MATLAB and Octave return a native integer array, or a struct (`num`, `exp`) for a fraction.
- **Errors:** `a` is 0. The error is `InvalidInput` for `a`. With one output, MATLAB raises the error `ricemath:cgt:invalid_input` or `ricemath:cgt:no_value`. With two outputs, `err` holds the details. Correct the input that the message names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example nim_inverse 1 -->

  ```matlab
  result = ricemath.cgt.nim_inverse(1)
  ```

  ```text
  exact result: 1
  ```
- **Method:** It raises `a` to the power 2^64 - 2.

### `nim_inverse_128`

- **In plain words:** Finds the inverse of a large nimber. Use it to divide when 64 bits are not enough.
- **Call:** `result = ricemath.cgt.nim_inverse_128(a_lo, a_hi)` or `[result, err] = ricemath.cgt.nim_inverse_128(a_lo, a_hi)`
- **Inputs:** `a`: a nimber from 1 to 2^128 - 1. It has no unit. In MATLAB and Octave:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `a_lo` | real whole number (double, uint64 or int64) | none | The low 64 bits of `a`, whole number in 0..2^64-1 (a 128-bit nimber). | 0..2^64-1 |
  | `a_hi` | real whole number (double, uint64 or int64) | none | The high 64 bits of `a`, whole number in 0..2^64-1 (a 128-bit nimber). | 0..2^64-1 |

- **Result:** the nimber that gives 1 when you multiply it with `a`. MATLAB and Octave return a native integer array, or a struct (`num`, `exp`) for a fraction.
- **Errors:** `a` is 0. The error is `InvalidInput` for `a`. With one output, MATLAB raises the error `ricemath:cgt:invalid_input` or `ricemath:cgt:no_value`. With two outputs, `err` holds the details. Correct the input that the message names.
- **Example:** this function has no row in the exact results table yet, so this page shows no printed result for it.
- **Method:** It raises `a` to the power 2^128 - 2.

### `nim_is_primitive`

- **In plain words:** Tells you if a nimber makes all other non-zero nimbers when you take its powers. Use it to find a good base for `nim_discrete_log`.
- **Call:** `result = ricemath.cgt.nim_is_primitive(a)` or `[result, err] = ricemath.cgt.nim_is_primitive(a)`
- **Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit. In MATLAB and Octave:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `a` | real whole number (double, uint64 or int64) | none | Dimensionless nimber, whole number in 0..2^53-1 (exact worksheet input). | 0..2^53-1 |

- **Result:** true or false. The number 0 gives false. MATLAB and Octave return a native integer array, or a struct (`num`, `exp`) for a fraction.
- **Errors:** it never fails. With one output, MATLAB raises the error `ricemath:cgt:invalid_input` or `ricemath:cgt:no_value`. With two outputs, `err` holds the details. Correct the input that the message names.
- **Example:** this function has no row in the exact results table yet, so this page shows no printed result for it.
- **Method:** It checks that the order of `a` is 2^64 - 1.

### `nim_order`

- **In plain words:** Tells you how many times you must multiply a nimber by itself to get 1. Use it to learn how large the cycle of a nimber is.
- **Call:** `result = ricemath.cgt.nim_order(a)` or `[result, err] = ricemath.cgt.nim_order(a)`
- **Inputs:** `a`: a nimber from 1 to 2^64 - 1. It has no unit. In MATLAB and Octave:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `a` | real whole number (double, uint64 or int64) | none | Dimensionless nimber, whole number in 1..2^53-1 (exact worksheet input). | 1..2^53-1 |

- **Result:** the smallest exponent `e` above 0 with `a` to the power `e` equal to 1. MATLAB and Octave return a native integer array, or a struct (`num`, `exp`) for a fraction.
- **Errors:** `a` is 0. The error is `InvalidInput` for `a`. With one output, MATLAB raises the error `ricemath:cgt:invalid_input` or `ricemath:cgt:no_value`. With two outputs, `err` holds the details. Correct the input that the message names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example nim_order 1 -->

  ```matlab
  result = ricemath.cgt.nim_order(1)
  ```

  ```text
  exact result: 1
  ```
- **Method:** It starts from 2^64 - 1 and removes each prime factor that is not needed.

### `nim_power`

- **In plain words:** Multiplies a nimber by itself `e` times under the nimber rules. Use it for repeated nimber products.
- **Call:** `result = ricemath.cgt.nim_power(a, e)` or `[result, err] = ricemath.cgt.nim_power(a, e)`
- **Inputs:** `a`: a nimber from 0 to 2^64 - 1. `e`: the exponent, a whole number from 0 to 2^64 - 1. Neither has a unit. In MATLAB and Octave:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `a` | real whole number (double, uint64 or int64) | none | Dimensionless nimber, whole number in 0..2^53-1 (exact worksheet input). | 0..2^53-1 |
  | `e` | real whole number (double, uint64 or int64) | none | Dimensionless exponent, whole number in 0..2^53-1 (exact worksheet input). | 0..2^53-1 |

- **Result:** the nim power. An exponent of 0 gives 1, also when `a` is 0. MATLAB and Octave return a native integer array, or a struct (`num`, `exp`) for a fraction.
- **Errors:** it never fails. With one output, MATLAB raises the error `ricemath:cgt:invalid_input` or `ricemath:cgt:no_value`. With two outputs, `err` holds the details. Correct the input that the message names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example nim_power 0;0 -->

  ```matlab
  result = ricemath.cgt.nim_power(0, 0)
  ```

  ```text
  exact result: 1
  ```
- **Method:** It squares and multiplies along the bits of the exponent.

### `nim_power_128`

- **In plain words:** Raises a large nimber to a power. Use it when 64 bits are not enough.
- **Call:** `result = ricemath.cgt.nim_power_128(a_lo, a_hi, e_lo, e_hi)` or `[result, err] = ricemath.cgt.nim_power_128(a_lo, a_hi, e_lo, e_hi)`
- **Inputs:** `a`: a nimber from 0 to 2^128 - 1. `e`: the exponent, from 0 to 2^128 - 1. Neither has a unit. In MATLAB and Octave:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `a_lo` | real whole number (double, uint64 or int64) | none | The low 64 bits of `a`, whole number in 0..2^64-1 (a 128-bit nimber). | 0..2^64-1 |
  | `a_hi` | real whole number (double, uint64 or int64) | none | The high 64 bits of `a`, whole number in 0..2^64-1 (a 128-bit nimber). | 0..2^64-1 |
  | `e_lo` | real whole number (double, uint64 or int64) | none | The low 64 bits of `e`, whole number in 0..2^64-1 (a 128-bit nimber). | 0..2^64-1 |
  | `e_hi` | real whole number (double, uint64 or int64) | none | The high 64 bits of `e`, whole number in 0..2^64-1 (a 128-bit nimber). | 0..2^64-1 |

- **Result:** the nim power. An exponent of 0 gives 1. MATLAB and Octave return a native integer array, or a struct (`num`, `exp`) for a fraction.
- **Errors:** it never fails. With one output, MATLAB raises the error `ricemath:cgt:invalid_input` or `ricemath:cgt:no_value`. With two outputs, `err` holds the details. Correct the input that the message names.
- **Example:** this function has no row in the exact results table yet, so this page shows no printed result for it.
- **Method:** It squares and multiplies along the bits of the exponent.

### `nim_product`

- **In plain words:** Multiplies two nimbers by the nimber rules. Use it when you work with Grundy values and need the nimber product of two values.
- **Call:** `result = ricemath.cgt.nim_product(a, b)` or `[result, err] = ricemath.cgt.nim_product(a, b)`
- **Inputs:** `a` and `b`: nimbers, whole numbers from 0 to 2^64 - 1. They have no unit. In MATLAB and Octave:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `a` | real whole number (double, uint64 or int64) | none | Nimber, whole number in 0..2^53-1 (exact worksheet input). | 0..2^53-1 |
  | `b` | real whole number (double, uint64 or int64) | none | Nimber, whole number in 0..2^53-1 (exact worksheet input). | 0..2^53-1 |

- **Result:** the nim product, a whole number from 0 to 2^64 - 1. MATLAB and Octave return a native integer array, or a struct (`num`, `exp`) for a fraction.
- **Errors:** it never fails. With one output, MATLAB raises the error `ricemath:cgt:invalid_input` or `ricemath:cgt:no_value`. With two outputs, `err` holds the details. Correct the input that the message names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example nim_product 3;5 -->

  ```matlab
  result = ricemath.cgt.nim_product(3, 5)
  ```

  ```text
  exact result: 15
  ```
- **Method:** It splits each number in two halves and multiplies the halves with the nimber rules.

### `nim_product_128`

- **In plain words:** Multiplies two large nimbers by the nimber rules. Use it when 64 bits are not enough.
- **Call:** `result = ricemath.cgt.nim_product_128(a_lo, a_hi, b_lo, b_hi)` or `[result, err] = ricemath.cgt.nim_product_128(a_lo, a_hi, b_lo, b_hi)`
- **Inputs:** `a` and `b`: nimbers from 0 to 2^128 - 1. They have no unit. In MATLAB and Octave:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `a_lo` | real whole number (double, uint64 or int64) | none | The low 64 bits of `a`, whole number in 0..2^64-1 (a 128-bit nimber). | 0..2^64-1 |
  | `a_hi` | real whole number (double, uint64 or int64) | none | The high 64 bits of `a`, whole number in 0..2^64-1 (a 128-bit nimber). | 0..2^64-1 |
  | `b_lo` | real whole number (double, uint64 or int64) | none | The low 64 bits of `b`, whole number in 0..2^64-1 (a 128-bit nimber). | 0..2^64-1 |
  | `b_hi` | real whole number (double, uint64 or int64) | none | The high 64 bits of `b`, whole number in 0..2^64-1 (a 128-bit nimber). | 0..2^64-1 |

- **Result:** the nim product, a whole number from 0 to 2^128 - 1. MATLAB and Octave return a native integer array, or a struct (`num`, `exp`) for a fraction.
- **Errors:** it never fails. With one output, MATLAB raises the error `ricemath:cgt:invalid_input` or `ricemath:cgt:no_value`. With two outputs, `err` holds the details. Correct the input that the message names.
- **Example:** this function has no row in the exact results table yet, so this page shows no printed result for it.
- **Method:** It splits each number in two 64-bit halves and uses the nimber rules on the halves.

### `nim_sqrt`

- **In plain words:** Finds the square root of a nimber. Every nimber has exactly one square root, so you can always ask.
- **Call:** `result = ricemath.cgt.nim_sqrt(a)` or `[result, err] = ricemath.cgt.nim_sqrt(a)`
- **Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit. In MATLAB and Octave:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `a` | real whole number (double, uint64 or int64) | none | Dimensionless nimber, whole number in 0..2^53-1 (exact worksheet input). | 0..2^53-1 |

- **Result:** the nimber whose nim square is `a`. MATLAB and Octave return a native integer array, or a struct (`num`, `exp`) for a fraction.
- **Errors:** it never fails. With one output, MATLAB raises the error `ricemath:cgt:invalid_input` or `ricemath:cgt:no_value`. With two outputs, `err` holds the details. Correct the input that the message names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example nim_sqrt 1 -->

  ```matlab
  result = ricemath.cgt.nim_sqrt(1)
  ```

  ```text
  exact result: 1
  ```
- **Method:** It raises `a` to the power 2^63, which undoes squaring.

### `nim_square`

- **In plain words:** Gives the nim product of a nimber with itself. Use it when you need `a` times `a` under the nimber rules.
- **Call:** `result = ricemath.cgt.nim_square(a)` or `[result, err] = ricemath.cgt.nim_square(a)`
- **Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit. In MATLAB and Octave:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `a` | real whole number (double, uint64 or int64) | none | Dimensionless nimber, whole number in 0..2^53-1 (exact worksheet input). | 0..2^53-1 |

- **Result:** the nim square, a whole number from 0 to 2^64 - 1. MATLAB and Octave return a native integer array, or a struct (`num`, `exp`) for a fraction.
- **Errors:** it never fails. With one output, MATLAB raises the error `ricemath:cgt:invalid_input` or `ricemath:cgt:no_value`. With two outputs, `err` holds the details. Correct the input that the message names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example nim_square 1 -->

  ```matlab
  result = ricemath.cgt.nim_square(1)
  ```

  ```text
  exact result: 1
  ```
- **Method:** It calls the nim product with the same number twice.

### `nim_square_128`

- **In plain words:** Gives the nim square of a large nimber. Use it when 64 bits are not enough.
- **Call:** `result = ricemath.cgt.nim_square_128(a_lo, a_hi)` or `[result, err] = ricemath.cgt.nim_square_128(a_lo, a_hi)`
- **Inputs:** `a`: a nimber from 0 to 2^128 - 1. It has no unit. In MATLAB and Octave:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `a_lo` | real whole number (double, uint64 or int64) | none | The low 64 bits of `a`, whole number in 0..2^64-1 (a 128-bit nimber). | 0..2^64-1 |
  | `a_hi` | real whole number (double, uint64 or int64) | none | The high 64 bits of `a`, whole number in 0..2^64-1 (a 128-bit nimber). | 0..2^64-1 |

- **Result:** the nim square, a whole number from 0 to 2^128 - 1. MATLAB and Octave return a native integer array, or a struct (`num`, `exp`) for a fraction.
- **Errors:** it never fails. With one output, MATLAB raises the error `ricemath:cgt:invalid_input` or `ricemath:cgt:no_value`. With two outputs, `err` holds the details. Correct the input that the message names.
- **Example:** this function has no row in the exact results table yet, so this page shows no printed result for it.
- **Method:** It takes the nim product of the number with itself.

### `nim_trace`

- **In plain words:** Reduces a nimber to a single bit, 0 or 1. Use it when you study the structure of the nimber field.
- **Call:** `result = ricemath.cgt.nim_trace(a)` or `[result, err] = ricemath.cgt.nim_trace(a)`
- **Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit. In MATLAB and Octave:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `a` | real whole number (double, uint64 or int64) | none | Dimensionless nimber, whole number in 0..2^53-1 (exact worksheet input). | 0..2^53-1 |

- **Result:** 0 or 1, as a whole number. MATLAB and Octave return a native integer array, or a struct (`num`, `exp`) for a fraction.
- **Errors:** it never fails. With one output, MATLAB raises the error `ricemath:cgt:invalid_input` or `ricemath:cgt:no_value`. With two outputs, `err` holds the details. Correct the input that the message names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example nim_trace 0 -->

  ```matlab
  result = ricemath.cgt.nim_trace(0)
  ```

  ```text
  exact result: 0
  ```
- **Method:** It adds (XOR) the 64 powers `a`, `a` squared, `a` to the power 4, and so on.

### `nim_winning_move`

- **In plain words:** Tells you which heap to reduce, and to what size, so that you win at nim. Use it when it is your turn and the last token wins.
- **Call:** `result = ricemath.cgt.nim_winning_move(heaps)` or `[result, err] = ricemath.cgt.nim_winning_move(heaps)`
- **Inputs:** `heaps`: a list of heap sizes in tokens. Each size is from 0 to 2^64 - 1. The list can have any length. In MATLAB and Octave:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `heaps` | real vector of whole numbers | tokens | Token counts, row by row, whole numbers in 0..2^53-1; empty allowed. | 0..2^53-1 |

- **Result:** the heap index (from 0) and the new size of that heap, or nothing when you are already in a losing position. The result is not the number of tokens to take. MATLAB and Octave return a native integer array, or a struct (`num`, `exp`) for a fraction.
- **Errors:** it never fails. With one output, MATLAB raises the error `ricemath:cgt:invalid_input` or `ricemath:cgt:no_value`. With two outputs, `err` holds the details. Correct the input that the message names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example nim_winning_move 6 -->

  ```matlab
  result = ricemath.cgt.nim_winning_move([6])
  ```

  ```text
  exact result: 0;0
  ```
- **Method:** It computes the nim sum and finds the first heap that can be reduced to cancel it.

### `octal_grundy`

- **In plain words:** Gives the Grundy value of each heap size in an octal game. Use it when a rule code such as `0.77` describes the game.
- **Call:** `result = ricemath.cgt.octal_grundy(code, out_len)` or `[result, err] = ricemath.cgt.octal_grundy(code, out_len)`
- **Inputs:** `code`: text that starts with `0.`, then 1 to 32 digits from 0 to 7. The last digit is not 0. `out`: a list to fill. Entry `n` gets the value for a heap of `n` tokens. It can be empty. In MATLAB and Octave:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `code` | char row vector | none | Text 0. followed by 1..32 octal digits, ending nonzero. | 1..32 |
  | `out_len` | real whole number (double, uint64 or int64) | none | Number of heap sizes, whole number in 0..16777216. | 0..16777216 |

- **Result:** nothing, but `out` is filled. MATLAB and Octave return a native integer array, or a struct (`num`, `exp`) for a fraction.
- **Errors:** the code has no `0.` start, has a wrong number of digits, has a wrong digit, or ends in 0 (`InvalidInput` for `code`). It fails with `NoValue` when a value reaches 8192. With one output, MATLAB raises the error `ricemath:cgt:invalid_input` or `ricemath:cgt:no_value`. With two outputs, `err` holds the details. Correct the input that the message names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example octal_grundy 0.3;24 -->

  ```matlab
  result = ricemath.cgt.octal_grundy('0.3', 24)
  ```

  ```text
  exact result: 0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1
  ```
- **Method:** It computes each value as the mex of the values of the positions that the code allows.

### `octal_period`

- **In plain words:** Fills in the Grundy values and tells you when they start to repeat, if the list is long enough to prove it. Use it to find the repeat of an octal game.
- **Call:** `result = ricemath.cgt.octal_period(code, out_len)` or `[result, err] = ricemath.cgt.octal_period(code, out_len)`
- **Inputs:** `code`: the same text as for `octal_grundy`. `out`: a list to fill. A longer list gives more proof. In MATLAB and Octave:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `code` | char row vector | none | Text 0. followed by 1..32 octal digits, ending nonzero. | 1..32 |
  | `out_len` | real whole number (double, uint64 or int64) | none | Number of heap sizes, whole number in 0..16777216. | 0..16777216 |

- **Result:** the start and the length of the repeat, or nothing when the list is too short to prove a repeat. Nothing does not prove that no repeat exists. MATLAB and Octave return a struct with the fields of the result.
- **Errors:** the code is not valid (`InvalidInput` for `code`), or a value reaches 8192 (`NoValue`). With one output, MATLAB raises the error `ricemath:cgt:invalid_input` or `ricemath:cgt:no_value`. With two outputs, `err` holds the details. Correct the input that the message names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example octal_period 0.3;400 -->

  ```matlab
  result = ricemath.cgt.octal_period('0.3', 400)
  ```

  ```text
  exact result: 0;2
  ```
- **Method:** It fills the list and looks for the smallest repeat that the octal periodicity theorem proves.

### `sign_expansion`

- **In plain words:** Writes a surreal number as a path of up and down steps from 0. Use it to see the number as a list of signs.
- **Call:** `result = ricemath.cgt.sign_expansion(x, out_len)` or `[result, err] = ricemath.cgt.sign_expansion(x, out_len)`
- **Inputs:** `x`: a dyadic rational. `out`: a list of signs to fill. It needs at least `birthday(x)` places. In MATLAB and Octave:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `x` | struct with fields `num` and `exp` | none | Two cells: signed whole numerator within 2^53-1 in magnitude, exponent 0..62; value numerator/2^exponent. | 0..62 |
  | `out_len` | real whole number (double, uint64 or int64) | none | Sign capacity, whole number in 0..16777216, at least the birthday. | 0..16777216 |

- **Result:** the count of signs written. The signs are +1 or -1. MATLAB and Octave return a native integer array, or a struct (`num`, `exp`) for a fraction.
- **Errors:** `out` is too short (`InvalidInput` for `out`). Nothing is written then. With one output, MATLAB raises the error `ricemath:cgt:invalid_input` or `ricemath:cgt:no_value`. With two outputs, `err` holds the details. Correct the input that the message names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example sign_expansion -9;9 -->

  ```matlab
  result = ricemath.cgt.sign_expansion(struct('num', -9, 'exp', 0), 9)
  ```

  ```text
  exact result: 9;---------
  ```
- **Method:** It walks from 0 to `x` in the tree of surreal numbers and records each step.

### `simplest_between`

- **In plain words:** Finds the simplest surreal number between two bounds. Use it when you know an open range and want the number that is made first.
- **Call:** `result = ricemath.cgt.simplest_between(has_lo, lo, has_hi, hi)` or `[result, err] = ricemath.cgt.simplest_between(has_lo, lo, has_hi, hi)`
- **Inputs:** `lo` and `hi`: dyadic rationals, or nothing for no bound. If both exist, `lo` is below `hi`. In MATLAB and Octave:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `has_lo` | double scalar (0 or 1) | none | 1 when `lo` is given, 0 when there is no bound. | see meaning |
  | `lo` | struct with fields `num` and `exp` | none | Two cells: signed whole numerator within 2^53-1 in magnitude, exponent 0..62; empty means no bound. | 0..62 |
  | `has_hi` | double scalar (0 or 1) | none | 1 when `hi` is given, 0 when there is no bound. | see meaning |
  | `hi` | struct with fields `num` and `exp` | none | Two cells in the same units and range as lo; empty means no bound; otherwise hi must exceed lo. | see meaning |

- **Result:** the number with the smallest birthday that lies strictly between the bounds. With no bounds, the result is 0. MATLAB and Octave return a native integer array, or a struct (`num`, `exp`) for a fraction.
- **Errors:** both bounds exist and `lo` is not below `hi` (`InvalidInput` for `hi`). It fails with `NoValue` when the answer does not fit a dyadic rational. With one output, MATLAB raises the error `ricemath:cgt:invalid_input` or `ricemath:cgt:no_value`. With two outputs, `err` holds the details. Correct the input that the message names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example simplest_between 0;1 -->

  ```matlab
  result = ricemath.cgt.simplest_between(1, struct('num', 0, 'exp', 0), 1, struct('num', 1, 'exp', 0))
  ```

  ```text
  exact result: 1/2
  ```
- **Method:** It searches the integers and then the halves, quarters and so on, until a number lies in the range.

### `staircase_nim_winning_move`

- **In plain words:** Tells you which move wins at staircase nim. In this game, coins sit on steps, and a move takes coins from a step to the step below.
- **Call:** `result = ricemath.cgt.staircase_nim_winning_move(coins)` or `[result, err] = ricemath.cgt.staircase_nim_winning_move(coins)`
- **Inputs:** `coins`: a list of coin counts, each from 0 to 2^64 - 1. Entry `i` is on step `i + 1`. The list can have any length. In MATLAB and Octave:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `coins` | real vector of whole numbers | tokens | Token counts, row by row, whole numbers in 0..2^53-1; empty allowed. | 0..2^53-1 |

- **Result:** the index of the step and the number of coins to move, or nothing when you are in a losing position. MATLAB and Octave return a native integer array, or a struct (`num`, `exp`) for a fraction.
- **Errors:** it never fails. With one output, MATLAB raises the error `ricemath:cgt:invalid_input` or `ricemath:cgt:no_value`. With two outputs, `err` holds the details. Correct the input that the message names.
- **Example:** this function has no row in the exact results table yet, so this page shows no printed result for it.
- **Method:** It computes the nim sum of the coin counts on the odd steps and ignores the even steps.

### `subtraction_grundy`

- **In plain words:** Gives the Grundy value of each heap size in a game where a move removes a number of tokens from a fixed list. Use it to find which heap sizes lose.
- **Call:** `result = ricemath.cgt.subtraction_grundy(set, out_len)` or `[result, err] = ricemath.cgt.subtraction_grundy(set, out_len)`
- **Inputs:** `set`: the allowed numbers of tokens to remove. The list is not empty, its numbers rise in strict order, and each is from 1 to 64. `out`: a list to fill. Entry `n` gets the value for a heap of `n` tokens. It can be empty. In MATLAB and Octave:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `set` | real vector of whole numbers | tokens | Removable token counts, row by row, nonempty, strictly increasing integers in 1..64. | 1..64 |
  | `out_len` | real whole number (double, uint64 or int64) | none | Number of heap sizes, whole number in 0..16777216. | 0..16777216 |

- **Result:** nothing, but `out` is filled. Each value is at most the length of `set`. MATLAB and Octave return a native integer array, or a struct (`num`, `exp`) for a fraction.
- **Errors:** `set` is empty, not in strict order, has a repeat, or has a number outside 1 to 64 (`InvalidInput` for `set`). It also fails with `NoValue` when a value does not fit. With one output, MATLAB raises the error `ricemath:cgt:invalid_input` or `ricemath:cgt:no_value`. With two outputs, `err` holds the details. Correct the input that the message names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example subtraction_grundy 1;60 -->

  ```matlab
  result = ricemath.cgt.subtraction_grundy([1], 60)
  ```

  ```text
  exact result: 0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1
  ```
- **Method:** It computes each value as the mex of the values of the heaps that one move reaches.

### `subtraction_period`

- **In plain words:** Tells you when the Grundy values of a subtraction game start to repeat and how long the repeating part is. Use it to describe all heap sizes at once.
- **Call:** `result = ricemath.cgt.subtraction_period(set)` or `[result, err] = ricemath.cgt.subtraction_period(set)`
- **Inputs:** `set`: the allowed numbers of tokens to remove. The list is not empty, its numbers rise in strict order, and each is from 1 to 64. In MATLAB and Octave:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `set` | real vector of whole numbers | tokens | Removable token counts, row by row, nonempty, strictly increasing integers in 1..64. | 1..64 |

- **Result:** two whole numbers: where the repeat starts and the length of the repeat, both counted in heap sizes. MATLAB and Octave return a native integer array, or a struct (`num`, `exp`) for a fraction.
- **Errors:** `set` is not valid (`InvalidInput` for `set`). It fails with `NoValue` when the search takes more than 2^24 steps. With one output, MATLAB raises the error `ricemath:cgt:invalid_input` or `ricemath:cgt:no_value`. With two outputs, `err` holds the details. Correct the input that the message names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example subtraction_period 1 -->

  ```matlab
  result = ricemath.cgt.subtraction_period([1])
  ```

  ```text
  exact result: 0;2
  ```
- **Method:** It follows the sequence in a window of fixed width until a window repeats.

### `thermograph_of_number`

- **In plain words:** Builds the thermograph of a surreal number. Use it as a base to build the thermograph of a game.
- **Call:** `result = ricemath.cgt.thermograph_of_number(x)` or `[result, err] = ricemath.cgt.thermograph_of_number(x)`
- **Inputs:** `x`: a dyadic rational. In MATLAB and Octave:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `x` | struct with fields `num` and `exp` | none | Two cells: signed whole numerator within 2^53-1 in magnitude, exponent 0..62; value numerator/2^exponent. | 0..62 |

- **Result:** a `Thermograph`. A whole number has temperature -1. Another number `m / 2^k` has temperature -1 / 2^k. MATLAB and Octave return a struct with the fields of the result.
- **Errors:** a coordinate does not fit a dyadic rational, or a wall needs more than 32 points (`NoValue`). With one output, MATLAB raises the error `ricemath:cgt:invalid_input` or `ricemath:cgt:no_value`. With two outputs, `err` holds the details. Correct the input that the message names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example thermograph_of_number 0 -->

  ```matlab
  result = ricemath.cgt.thermograph_of_number(struct('num', 0, 'exp', 0))
  ```

  ```text
  exact result: 0;-1;-1:0;-1:0
  ```
- **Method:** It builds two vertical walls at the value of the number.

### `version`

- **In plain words:** 
- **Call:** `result = ricemath.cgt.version()` or `[result, err] = ricemath.cgt.version()`
- **Inputs:**  In MATLAB and Octave:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |

- **Result:**  MATLAB and Octave return a native integer array, or a struct (`num`, `exp`) for a fraction.
- **Errors:**  With one output, MATLAB raises the error `ricemath:cgt:invalid_input` or `ricemath:cgt:no_value`. With two outputs, `err` holds the details. Correct the input that the message names.
- **Example:** this function has no row in the exact results table yet, so this page shows no printed result for it.
- **Method:** 

### `wythoff_pair`

- **In plain words:** Gives the `k`-th losing position of Wythoff's game. Use it to list all losing positions in order.
- **Call:** `result = ricemath.cgt.wythoff_pair(k)` or `[result, err] = ricemath.cgt.wythoff_pair(k)`
- **Inputs:** `k`: the index of the pair, from 0 to 2^64 - 1. It has no unit. In MATLAB and Octave:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `k` | real whole number (double, uint64 or int64) | none | Pair index, whole number in 0..2^53-1. | 0..2^53-1 |

- **Result:** two heap sizes in tokens, the smaller first. The index 0 gives (0, 0). MATLAB and Octave return a struct with the fields of the result.
- **Errors:** the larger heap does not fit in 64 bits (`NoValue`). With one output, MATLAB raises the error `ricemath:cgt:invalid_input` or `ricemath:cgt:no_value`. With two outputs, `err` holds the details. Correct the input that the message names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example wythoff_pair 0 -->

  ```matlab
  result = ricemath.cgt.wythoff_pair(0)
  ```

  ```text
  exact result: 0;0
  ```
- **Method:** The smaller heap is `k` times the golden ratio, rounded down. The larger heap is the smaller one plus `k`.

### `wythoff_winning_move`

- **In plain words:** Tells you what heap sizes to leave so that you win at Wythoff's game. A move takes tokens from one heap, or the same number from both.
- **Call:** `result = ricemath.cgt.wythoff_winning_move(a, b)` or `[result, err] = ricemath.cgt.wythoff_winning_move(a, b)`
- **Inputs:** `a` and `b`: the two heap sizes in tokens, each from 0 to 2^64 - 1. In MATLAB and Octave:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `a` | real whole number (double, uint64 or int64) | tokens | Token count, whole number in 0..2^53-1. | 0..2^53-1 |
  | `b` | real whole number (double, uint64 or int64) | tokens | Token count, whole number in 0..2^53-1. | 0..2^53-1 |

- **Result:** the new heap sizes, in the same order as the input. The result is nothing when the position is already losing. MATLAB and Octave return a struct with the fields of the result.
- **Errors:** it never fails. With one output, MATLAB raises the error `ricemath:cgt:invalid_input` or `ricemath:cgt:no_value`. With two outputs, `err` holds the details. Correct the input that the message names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example wythoff_winning_move 0;4 -->

  ```matlab
  result = ricemath.cgt.wythoff_winning_move(0, 4)
  ```

  ```text
  exact result: 0;0
  ```
- **Method:** It finds a losing position that one move can reach, and it keeps the most tokens.

## Errors

An error has a kind. With one output, MATLAB and Octave raise an error with the identifier `ricemath:cgt:<kind>`:

- `ricemath:cgt:invalid_input`: an input is wrong. The message names the input: `invalid input a: the nimber 0 has no inverse`.
- `ricemath:cgt:no_value`: the input is valid, but the exact result does not fit the result type. The message starts with `no value:`.

Catch it with `try` and `catch fault`, and read `fault.identifier` and `fault.message`.

With two outputs, the call does not raise an error. The second output `err` is empty on success. After an error, `result` is empty and `err` is a struct with the fields `status`, `kind_name`, `message`, `field`, `reason` and `set`. No partial result is returned.

## Number types

- Inputs are real, full (not sparse) numbers. A whole number is exact up to 2^53. Other numeric classes are converted to `double`.
- For a larger whole number, give a `uint64` or `int64` array.
- Results are native integer arrays. A fraction `num / 2^exp` is a struct with the fields `num` and `exp`.
- A list is a real vector. A 128-bit nimber is two 64-bit halves, `_lo` and `_hi`.
- Single precision: there is no single-precision interface. MATLAB and Octave convert it to `double`.
- A text code, such as an octal code, is a char row vector.

## Accuracy

Every result is exact integer arithmetic. The binding replays every exact result of the library that it covers and compares each result with the exact value. The largest error is 0. `thermograph` is not bound and is not compared.

## Release notes

- Unreleased: this binding calls the C library. The C header has 36 functions (all except `thermograph`). It is not in a package registry.
- 0.1.1 (2026-12-08) and 0.1.0 (2026-12-07): releases of the Rust crate only. This binding has no release.

See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-cgt/blob/main/CHANGELOG.md).

## Help

Report a problem on the [issues page](https://github.com/ricemath/ricemath-cgt/issues).

## Technical notes

- `matlab/generated/+ricemath/+cgt/*.m` are generated from the C header by `tools/matlab/gen_mex.py`. The gate checks that they match.
- Each wrapper calls `matlab/src/ricemath_cgt_call.m`. It converts and broadcasts the inputs, then calls the MEX gateway `matlab/src/mex_core.c`.
- The Octave tests are in `matlab/tests/`. `test_replay.m` compares each wrapper with the native results. `test_docs.m` checks the examples of this page.
- The package `matlab/pkg/` stages an Octave package. It is not published.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
