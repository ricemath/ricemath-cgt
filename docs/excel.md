# ricemath-cgt, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-cgt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cgt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cgt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cgt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cgt/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-cgt/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cgt/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-cgt/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#vb)

`ricemath-cgt` is a library of exact answers for two-player games with no luck. In these games, two players take turns, and the player who cannot move loses. Think of a pile of coins: each player takes some coins in turn, and the one who takes the last coin wins. The library tells you who wins, which move to play, and what value a position has. It never rounds a result. When the library cannot give an exact answer, it says so and does not guess. Game designers, puzzle makers, students and researchers use it. For example, take three piles of 3, 4 and 5 coins. Call `nim_winning_move` with the list `[3, 4, 5]`. It tells you to reduce the first pile to 1 coin, and then the other player is in a losing position.

In Excel, you type a formula such as `=CGT.NIM_PRODUCT(A1, B1)` in a cell. Every name starts with `CGT.`.

## Install

This add-in is in this repository only. It is in no package registry. There are two routes. Both give the same function names, `CGT.<NAME>`. Load only one route in an Excel session.

- **Office add-in (this page):** it runs in Excel on the web, Mac and Windows. It needs a local web server and a built WebAssembly file. Build it and upload it with **Insert > Add-ins > Upload My Add-in**. The steps are in the Technical notes below, under "Build and sideload".
- **XLL:** it runs in 64-bit desktop Excel for Windows only. It needs no web server. Choose it when you use Windows desktop Excel and large sheets. See [the XLL page](https://github.com/ricemath/ricemath-cgt/blob/main/docs/excel-xll.md) for the install steps.

After you load a route, test it with `=CGT.NIM_PRODUCT(2,3)`.

## Quick start

A formula that gets a result:

```text
=CGT.NIM_PRODUCT(12345,6789)
```

```text
8226
```

A formula that shows an error. The inverse of the nimber 0 does not exist:

```text
=CGT.NIM_INVERSE(0)
```

```text
#NUM!
```

Point at the cell to read the message: `a: the nimber 0 has no inverse`.

## Functions

Each function has its own section. A range is read row by row. A fraction is two cells: a whole numerator and an exponent, for `numerator / 2^exponent`. Whole numbers must be exact in double precision, up to 2^53-1.

Not in this language: none

- [`CGT.BLUE_RED_STRING_VALUE`](#cgtblue_red_string_value)
- [`CGT.GREEN_TREE_VALUE`](#cgtgreen_tree_value)
- [`CGT.GREEN_GRAPH_VALUE`](#cgtgreen_graph_value)
- [`CGT.NIM_PRODUCT`](#cgtnim_product)
- [`CGT.NIM_SQUARE`](#cgtnim_square)
- [`CGT.NIM_POWER`](#cgtnim_power)
- [`CGT.NIM_INVERSE`](#cgtnim_inverse)
- [`CGT.NIM_SQRT`](#cgtnim_sqrt)
- [`CGT.NIM_TRACE`](#cgtnim_trace)
- [`CGT.NIM_ORDER`](#cgtnim_order)
- [`CGT.NIM_DISCRETE_LOG`](#cgtnim_discrete_log)
- [`CGT.NIM_IS_PRIMITIVE`](#cgtnim_is_primitive)
- [`CGT.NIM_PRODUCT_128`](#cgtnim_product_128)
- [`CGT.NIM_SQUARE_128`](#cgtnim_square_128)
- [`CGT.NIM_POWER_128`](#cgtnim_power_128)
- [`CGT.NIM_INVERSE_128`](#cgtnim_inverse_128)
- [`CGT.LASKER_NIM_GRUNDY`](#cgtlasker_nim_grundy)
- [`CGT.NIM_WINNING_MOVE`](#cgtnim_winning_move)
- [`CGT.MISERE_NIM_IS_P_POSITION`](#cgtmisere_nim_is_p_position)
- [`CGT.MOORE_NIM_IS_P_POSITION`](#cgtmoore_nim_is_p_position)
- [`CGT.STAIRCASE_NIM_WINNING_MOVE`](#cgtstaircase_nim_winning_move)
- [`CGT.LASKER_NIM_IS_P_POSITION`](#cgtlasker_nim_is_p_position)
- [`CGT.OCTAL_GRUNDY`](#cgtoctal_grundy)
- [`CGT.OCTAL_PERIOD`](#cgtoctal_period)
- [`CGT.HEX_GRUNDY`](#cgthex_grundy)
- [`CGT.SUBTRACTION_GRUNDY`](#cgtsubtraction_grundy)
- [`CGT.SUBTRACTION_PERIOD`](#cgtsubtraction_period)
- [`CGT.BIRTHDAY`](#cgtbirthday)
- [`CGT.SIMPLEST_BETWEEN`](#cgtsimplest_between)
- [`CGT.SIGN_EXPANSION`](#cgtsign_expansion)
- [`CGT.FROM_SIGN_EXPANSION`](#cgtfrom_sign_expansion)
- [`CGT.CANONICAL_OPTIONS`](#cgtcanonical_options)
- [`CGT.THERMOGRAPH_OF_NUMBER`](#cgtthermograph_of_number)
- [`CGT.THERMOGRAPH`](#cgtthermograph)
- [`CGT.WYTHOFF_PAIR`](#cgtwythoff_pair)
- [`CGT.IS_WYTHOFF_P_POSITION`](#cgtis_wythoff_p_position)
- [`CGT.WYTHOFF_WINNING_MOVE`](#cgtwythoff_winning_move)

### `CGT.BLUE_RED_STRING_VALUE`

- **In plain words:** Gives the value of a stalk of blue and red edges. Blue edges help the left player. Red edges help the right player.
- **Call:** type `=CGT.BLUE_RED_STRING_VALUE(blue)` in a cell.
- **Inputs:** `blue`: a list of true or false values, from the ground up. True is a blue edge. False is a red edge. The list can be empty. In the cell:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `blue` | range | none | Edge flags, row by row: 1 blue, 0 red; empty gives zero. | see meaning |

- **Result:** the exact value, a dyadic rational. An empty list gives 0. Excel shows a matrix that spills into empty cells.
- **Errors:** the value does not fit a dyadic rational (`NoValue`). Excel shows `#NUM!` for an invalid input or a result that is not available. It shows `#VALUE!` for another failure. Point at the cell to read the message, then correct the input that it names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example blue_red_string_value B -->

  ```text
  =CGT.BLUE_RED_STRING_VALUE({B})
  ```

  ```text
  exact result: 1
  ```
- **Method:** It uses Berlekamp's rule: the first run of one colour counts whole, and each later edge counts half as much as the one before.

### `CGT.GREEN_TREE_VALUE`

- **In plain words:** Gives the nimber of a green tree. Both players may cut any edge of a green tree. Use it to find who wins.
- **Call:** type `=CGT.GREEN_TREE_VALUE(parent)` in a cell.
- **Inputs:** `parent`: a list with one entry for each edge. Vertex 0 is the ground. Entry `i - 1` is the parent of vertex `i`, and it must be below `i`. There are at most 256 edges. In the cell:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `parent` | range | none | Parent vertex indices, row by row, at most 256 edges; entry i-1 is in 0..i-1. | 0..i-1 |

- **Result:** the nimber of the tree. An empty list gives 0. Excel shows one cell.
- **Errors:** a parent index is not below its vertex, or there are more than 256 edges (`InvalidInput` for `parent`). It fails with `NoValue` when a value does not fit. Excel shows `#NUM!` for an invalid input or a result that is not available. It shows `#VALUE!` for another failure. Point at the cell to read the message, then correct the input that it names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example green_tree_value 0 -->

  ```text
  =CGT.GREEN_TREE_VALUE({0})
  ```

  ```text
  exact result: 1
  ```
- **Method:** It uses the colon principle: the value of a vertex is the nim sum of the values of its children, each plus 1.

### `CGT.GREEN_GRAPH_VALUE`

- **In plain words:** Gives the nimber of a green drawing that may have loops and cycles. Use it when the picture is not a tree.
- **Call:** type `=CGT.GREEN_GRAPH_VALUE(edges)` in a cell.
- **Inputs:** `edges`: a list of pairs of vertex labels, from 0 to 256. Label 0 is the ground. There are at most 256 edges. In the cell:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `edges` | range | none | At most 256 rows of two vertex indices in 0..256; vertex 0 is ground. | 0..256 |

- **Result:** the nimber of the drawing. An empty list gives 0. Excel shows one cell.
- **Errors:** there are more than 256 edges or a label is above 256 (`InvalidInput` for `edges`). It fails with `NoValue` on overflow. Excel shows `#NUM!` for an invalid input or a result that is not available. It shows `#VALUE!` for another failure. Point at the cell to read the message, then correct the input that it names.
- **Example:** this function has no row in the exact results table yet, so this page shows no printed result for it.
- **Method:** It finds the bridges of the drawing, fuses the other parts, and uses the colon principle.

### `CGT.NIM_PRODUCT`

- **In plain words:** Multiplies two nimbers by the nimber rules. Use it when you work with Grundy values and need the nimber product of two values.
- **Call:** type `=CGT.NIM_PRODUCT(a, b)` in a cell.
- **Inputs:** `a` and `b`: nimbers, whole numbers from 0 to 2^64 - 1. They have no unit. In the cell:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `a` | number | none | Nimber, whole number in 0..2^53-1 (exact worksheet input). | 0..2^53-1 |
  | `b` | number | none | Nimber, whole number in 0..2^53-1 (exact worksheet input). | 0..2^53-1 |

- **Result:** the nim product, a whole number from 0 to 2^64 - 1. Excel shows one cell.
- **Errors:** it never fails. Excel shows `#NUM!` for an invalid input or a result that is not available. It shows `#VALUE!` for another failure. Point at the cell to read the message, then correct the input that it names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example nim_product 3;5 -->

  ```text
  =CGT.NIM_PRODUCT(3,5)
  ```

  ```text
  exact result: 15
  ```
- **Method:** It splits each number in two halves and multiplies the halves with the nimber rules.

### `CGT.NIM_SQUARE`

- **In plain words:** Gives the nim product of a nimber with itself. Use it when you need `a` times `a` under the nimber rules.
- **Call:** type `=CGT.NIM_SQUARE(a)` in a cell.
- **Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit. In the cell:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `a` | number | none | Dimensionless nimber, whole number in 0..2^53-1 (exact worksheet input). | 0..2^53-1 |

- **Result:** the nim square, a whole number from 0 to 2^64 - 1. Excel shows one cell.
- **Errors:** it never fails. Excel shows `#NUM!` for an invalid input or a result that is not available. It shows `#VALUE!` for another failure. Point at the cell to read the message, then correct the input that it names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example nim_square 1 -->

  ```text
  =CGT.NIM_SQUARE(1)
  ```

  ```text
  exact result: 1
  ```
- **Method:** It calls the nim product with the same number twice.

### `CGT.NIM_POWER`

- **In plain words:** Multiplies a nimber by itself `e` times under the nimber rules. Use it for repeated nimber products.
- **Call:** type `=CGT.NIM_POWER(a, e)` in a cell.
- **Inputs:** `a`: a nimber from 0 to 2^64 - 1. `e`: the exponent, a whole number from 0 to 2^64 - 1. Neither has a unit. In the cell:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `a` | number | none | Dimensionless nimber, whole number in 0..2^53-1 (exact worksheet input). | 0..2^53-1 |
  | `e` | number | none | Dimensionless exponent, whole number in 0..2^53-1 (exact worksheet input). | 0..2^53-1 |

- **Result:** the nim power. An exponent of 0 gives 1, also when `a` is 0. Excel shows one cell.
- **Errors:** it never fails. Excel shows `#NUM!` for an invalid input or a result that is not available. It shows `#VALUE!` for another failure. Point at the cell to read the message, then correct the input that it names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example nim_power 0;0 -->

  ```text
  =CGT.NIM_POWER(0,0)
  ```

  ```text
  exact result: 1
  ```
- **Method:** It squares and multiplies along the bits of the exponent.

### `CGT.NIM_INVERSE`

- **In plain words:** Finds the nimber that gives 1 when you multiply it with `a`. Use it to divide in nimber arithmetic.
- **Call:** type `=CGT.NIM_INVERSE(a)` in a cell.
- **Inputs:** `a`: a nimber from 1 to 2^64 - 1. It has no unit. In the cell:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `a` | number | none | Dimensionless nimber, whole number in 1..2^53-1 (exact worksheet input). | 1..2^53-1 |

- **Result:** the nimber `x` with `a` times `x` equal to 1. Excel shows one cell.
- **Errors:** `a` is 0. The error is `InvalidInput` for `a`. Excel shows `#NUM!` for an invalid input or a result that is not available. It shows `#VALUE!` for another failure. Point at the cell to read the message, then correct the input that it names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example nim_inverse 1 -->

  ```text
  =CGT.NIM_INVERSE(1)
  ```

  ```text
  exact result: 1
  ```
- **Method:** It raises `a` to the power 2^64 - 2.

### `CGT.NIM_SQRT`

- **In plain words:** Finds the square root of a nimber. Every nimber has exactly one square root, so you can always ask.
- **Call:** type `=CGT.NIM_SQRT(a)` in a cell.
- **Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit. In the cell:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `a` | number | none | Dimensionless nimber, whole number in 0..2^53-1 (exact worksheet input). | 0..2^53-1 |

- **Result:** the nimber whose nim square is `a`. Excel shows one cell.
- **Errors:** it never fails. Excel shows `#NUM!` for an invalid input or a result that is not available. It shows `#VALUE!` for another failure. Point at the cell to read the message, then correct the input that it names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example nim_sqrt 1 -->

  ```text
  =CGT.NIM_SQRT(1)
  ```

  ```text
  exact result: 1
  ```
- **Method:** It raises `a` to the power 2^63, which undoes squaring.

### `CGT.NIM_TRACE`

- **In plain words:** Reduces a nimber to a single bit, 0 or 1. Use it when you study the structure of the nimber field.
- **Call:** type `=CGT.NIM_TRACE(a)` in a cell.
- **Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit. In the cell:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `a` | number | none | Dimensionless nimber, whole number in 0..2^53-1 (exact worksheet input). | 0..2^53-1 |

- **Result:** 0 or 1, as a whole number. Excel shows one cell.
- **Errors:** it never fails. Excel shows `#NUM!` for an invalid input or a result that is not available. It shows `#VALUE!` for another failure. Point at the cell to read the message, then correct the input that it names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example nim_trace 0 -->

  ```text
  =CGT.NIM_TRACE(0)
  ```

  ```text
  exact result: 0
  ```
- **Method:** It adds (XOR) the 64 powers `a`, `a` squared, `a` to the power 4, and so on.

### `CGT.NIM_ORDER`

- **In plain words:** Tells you how many times you must multiply a nimber by itself to get 1. Use it to learn how large the cycle of a nimber is.
- **Call:** type `=CGT.NIM_ORDER(a)` in a cell.
- **Inputs:** `a`: a nimber from 1 to 2^64 - 1. It has no unit. In the cell:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `a` | number | none | Dimensionless nimber, whole number in 1..2^53-1 (exact worksheet input). | 1..2^53-1 |

- **Result:** the smallest exponent `e` above 0 with `a` to the power `e` equal to 1. Excel shows one cell.
- **Errors:** `a` is 0. The error is `InvalidInput` for `a`. Excel shows `#NUM!` for an invalid input or a result that is not available. It shows `#VALUE!` for another failure. Point at the cell to read the message, then correct the input that it names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example nim_order 1 -->

  ```text
  =CGT.NIM_ORDER(1)
  ```

  ```text
  exact result: 1
  ```
- **Method:** It starts from 2^64 - 1 and removes each prime factor that is not needed.

### `CGT.NIM_DISCRETE_LOG`

- **In plain words:** Finds the exponent that turns one nimber into another. Use it when you know `base` and the target `a`, and you want the power.
- **Call:** type `=CGT.NIM_DISCRETE_LOG(base, a)` in a cell.
- **Inputs:** `base`: a nimber from 1 to 2^64 - 1. `a`: a nimber from 1 to 2^64 - 1. Neither has a unit. In the cell:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `base` | number | none | Dimensionless nimber, whole number in 1..2^53-1 (exact worksheet input). | 1..2^53-1 |
  | `a` | number | none | Dimensionless nimber, whole number in 1..2^53-1 (exact worksheet input). | 1..2^53-1 |

- **Result:** the smallest exponent `e`, 0 or more, with `base` to the power `e` equal to `a`. Excel shows one cell.
- **Errors:** `base` or `a` is 0 (`InvalidInput`), or `a` is not a power of `base` (`NoValue`). Excel shows `#NUM!` for an invalid input or a result that is not available. It shows `#VALUE!` for another failure. Point at the cell to read the message, then correct the input that it names.
- **Example:** this function has no row in the exact results table yet, so this page shows no printed result for it.
- **Method:** It solves the problem in each small prime part of the group order and joins the parts.

### `CGT.NIM_IS_PRIMITIVE`

- **In plain words:** Tells you if a nimber makes all other non-zero nimbers when you take its powers. Use it to find a good base for `nim_discrete_log`.
- **Call:** type `=CGT.NIM_IS_PRIMITIVE(a)` in a cell.
- **Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit. In the cell:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `a` | number | none | Dimensionless nimber, whole number in 0..2^53-1 (exact worksheet input). | 0..2^53-1 |

- **Result:** true or false. The number 0 gives false. Excel shows one cell.
- **Errors:** it never fails. Excel shows `#NUM!` for an invalid input or a result that is not available. It shows `#VALUE!` for another failure. Point at the cell to read the message, then correct the input that it names.
- **Example:** this function has no row in the exact results table yet, so this page shows no printed result for it.
- **Method:** It checks that the order of `a` is 2^64 - 1.

### `CGT.NIM_PRODUCT_128`

- **In plain words:** Multiplies two large nimbers by the nimber rules. Use it when 64 bits are not enough.
- **Call:** type `=CGT.NIM_PRODUCT_128(a, b)` in a cell.
- **Inputs:** `a` and `b`: nimbers from 0 to 2^128 - 1. They have no unit. In the cell:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `a` | number | none | Dimensionless nimber, whole number in 0..2^53-1 (exact worksheet input). | 0..2^53-1 |
  | `b` | number | none | Dimensionless nimber, whole number in 0..2^53-1 (exact worksheet input). | 0..2^53-1 |

- **Result:** the nim product, a whole number from 0 to 2^128 - 1. Excel shows one cell.
- **Errors:** it never fails. Excel shows `#NUM!` for an invalid input or a result that is not available. It shows `#VALUE!` for another failure. Point at the cell to read the message, then correct the input that it names.
- **Example:** this function has no row in the exact results table yet, so this page shows no printed result for it.
- **Method:** It splits each number in two 64-bit halves and uses the nimber rules on the halves.

### `CGT.NIM_SQUARE_128`

- **In plain words:** Gives the nim square of a large nimber. Use it when 64 bits are not enough.
- **Call:** type `=CGT.NIM_SQUARE_128(a)` in a cell.
- **Inputs:** `a`: a nimber from 0 to 2^128 - 1. It has no unit. In the cell:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `a` | number | none | Dimensionless nimber, whole number in 0..2^53-1 (exact worksheet input). | 0..2^53-1 |

- **Result:** the nim square, a whole number from 0 to 2^128 - 1. Excel shows one cell.
- **Errors:** it never fails. Excel shows `#NUM!` for an invalid input or a result that is not available. It shows `#VALUE!` for another failure. Point at the cell to read the message, then correct the input that it names.
- **Example:** this function has no row in the exact results table yet, so this page shows no printed result for it.
- **Method:** It takes the nim product of the number with itself.

### `CGT.NIM_POWER_128`

- **In plain words:** Raises a large nimber to a power. Use it when 64 bits are not enough.
- **Call:** type `=CGT.NIM_POWER_128(a, e)` in a cell.
- **Inputs:** `a`: a nimber from 0 to 2^128 - 1. `e`: the exponent, from 0 to 2^128 - 1. Neither has a unit. In the cell:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `a` | number | none | Dimensionless nimber, whole number in 0..2^53-1 (exact worksheet input). | 0..2^53-1 |
  | `e` | number | none | Dimensionless exponent, whole number in 0..2^53-1 (exact worksheet input). | 0..2^53-1 |

- **Result:** the nim power. An exponent of 0 gives 1. Excel shows one cell.
- **Errors:** it never fails. Excel shows `#NUM!` for an invalid input or a result that is not available. It shows `#VALUE!` for another failure. Point at the cell to read the message, then correct the input that it names.
- **Example:** this function has no row in the exact results table yet, so this page shows no printed result for it.
- **Method:** It squares and multiplies along the bits of the exponent.

### `CGT.NIM_INVERSE_128`

- **In plain words:** Finds the inverse of a large nimber. Use it to divide when 64 bits are not enough.
- **Call:** type `=CGT.NIM_INVERSE_128(a)` in a cell.
- **Inputs:** `a`: a nimber from 1 to 2^128 - 1. It has no unit. In the cell:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `a` | number | none | Dimensionless nimber, whole number in 1..2^53-1 (exact worksheet input). | 1..2^53-1 |

- **Result:** the nimber that gives 1 when you multiply it with `a`. Excel shows one cell.
- **Errors:** `a` is 0. The error is `InvalidInput` for `a`. Excel shows `#NUM!` for an invalid input or a result that is not available. It shows `#VALUE!` for another failure. Point at the cell to read the message, then correct the input that it names.
- **Example:** this function has no row in the exact results table yet, so this page shows no printed result for it.
- **Method:** It raises `a` to the power 2^128 - 2.

### `CGT.LASKER_NIM_GRUNDY`

- **In plain words:** Gives the Grundy value of one heap in Lasker's nim. In this game, a move takes tokens from a heap or splits a heap in two.
- **Call:** type `=CGT.LASKER_NIM_GRUNDY(n)` in a cell.
- **Inputs:** `n`: the heap size in tokens, from 0 to 2^64 - 1. In the cell:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `n` | number | tokens | Token count, whole number in 0..2^53-1 (exact worksheet input). | 0..2^53-1 |

- **Result:** the Grundy value. For the size 2^64 - 1 the true value does not fit, and the result is 2^64 - 1. Excel shows one cell.
- **Errors:** it never fails. Excel shows `#NUM!` for an invalid input or a result that is not available. It shows `#VALUE!` for another failure. Point at the cell to read the message, then correct the input that it names.
- **Example:** this function has no row in the exact results table yet, so this page shows no printed result for it.
- **Method:** It uses the size modulo 4: the value is `n` for 1 and 2, `n + 1` for 3, and `n - 1` for 0.

### `CGT.NIM_WINNING_MOVE`

- **In plain words:** Tells you which heap to reduce, and to what size, so that you win at nim. Use it when it is your turn and the last token wins.
- **Call:** type `=CGT.NIM_WINNING_MOVE(heaps)` in a cell.
- **Inputs:** `heaps`: a list of heap sizes in tokens. Each size is from 0 to 2^64 - 1. The list can have any length. In the cell:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `heaps` | range | tokens | Token counts, row by row, whole numbers in 0..2^53-1; empty allowed. | 0..2^53-1 |

- **Result:** the heap index (from 0) and the new size of that heap, or nothing when you are already in a losing position. The result is not the number of tokens to take. Excel shows a matrix that spills into empty cells.
- **Errors:** it never fails. Excel shows `#NUM!` for an invalid input or a result that is not available. It shows `#VALUE!` for another failure. Point at the cell to read the message, then correct the input that it names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example nim_winning_move 6 -->

  ```text
  =CGT.NIM_WINNING_MOVE({6})
  ```

  ```text
  exact result: 0;0
  ```
- **Method:** It computes the nim sum and finds the first heap that can be reduced to cancel it.

### `CGT.MISERE_NIM_IS_P_POSITION`

- **In plain words:** Tells you if the player to move loses at nim when the last token loses. Use it for the misere rule.
- **Call:** type `=CGT.MISERE_NIM_IS_P_POSITION(heaps)` in a cell.
- **Inputs:** `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. The list can have any length. In the cell:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `heaps` | range | tokens | Token counts, row by row, whole numbers in 0..2^53-1; empty allowed. | 0..2^53-1 |

- **Result:** true when the player to move loses, and false if not. An empty list gives false. Excel shows one cell.
- **Errors:** it never fails. Excel shows `#NUM!` for an invalid input or a result that is not available. It shows `#VALUE!` for another failure. Point at the cell to read the message, then correct the input that it names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example misere_nim_is_p_position 1 -->

  ```text
  =CGT.MISERE_NIM_IS_P_POSITION({1})
  ```

  ```text
  exact result: true
  ```
- **Method:** It uses Bouton's rule: when all heaps hold at most 1 token, an odd count of 1-heaps loses; if not, a nim sum of 0 loses.

### `CGT.MOORE_NIM_IS_P_POSITION`

- **In plain words:** Tells you if the player to move loses at Moore's nim. In this game, a move can take tokens from up to `k` heaps at once.
- **Call:** type `=CGT.MOORE_NIM_IS_P_POSITION(heaps, k)` in a cell.
- **Inputs:** `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. `k`: how many heaps one move may touch, from 1 to 2^32 - 1. In the cell:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `heaps` | range | tokens | Token counts, row by row, whole numbers in 0..2^53-1; empty allowed. | 0..2^53-1 |
  | `k` | number | none | Maximum heaps changed per move, whole number in 1..2^32-1. | 1..2^32-1 |

- **Result:** true when the player to move loses. An empty list gives true. Excel shows one cell.
- **Errors:** `k` is 0. The error is `InvalidInput` for `k`. Excel shows `#NUM!` for an invalid input or a result that is not available. It shows `#VALUE!` for another failure. Point at the cell to read the message, then correct the input that it names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example moore_nim_is_p_position 0;1 -->

  ```text
  =CGT.MOORE_NIM_IS_P_POSITION({0},1)
  ```

  ```text
  exact result: true
  ```
- **Method:** It counts the 1-bits in each bit place over all heaps and checks that each count divides by `k + 1`.

### `CGT.STAIRCASE_NIM_WINNING_MOVE`

- **In plain words:** Tells you which move wins at staircase nim. In this game, coins sit on steps, and a move takes coins from a step to the step below.
- **Call:** type `=CGT.STAIRCASE_NIM_WINNING_MOVE(coins)` in a cell.
- **Inputs:** `coins`: a list of coin counts, each from 0 to 2^64 - 1. Entry `i` is on step `i + 1`. The list can have any length. In the cell:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `coins` | range | tokens | Token counts, row by row, whole numbers in 0..2^53-1; empty allowed. | 0..2^53-1 |

- **Result:** the index of the step and the number of coins to move, or nothing when you are in a losing position. Excel shows a matrix that spills into empty cells.
- **Errors:** it never fails. Excel shows `#NUM!` for an invalid input or a result that is not available. It shows `#VALUE!` for another failure. Point at the cell to read the message, then correct the input that it names.
- **Example:** this function has no row in the exact results table yet, so this page shows no printed result for it.
- **Method:** It computes the nim sum of the coin counts on the odd steps and ignores the even steps.

### `CGT.LASKER_NIM_IS_P_POSITION`

- **In plain words:** Tells you if the player to move loses at Lasker's nim. Use it to check a whole position.
- **Call:** type `=CGT.LASKER_NIM_IS_P_POSITION(heaps)` in a cell.
- **Inputs:** `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. The list can have any length. In the cell:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `heaps` | range | tokens | Token counts, row by row, whole numbers in 0..2^53-1; empty allowed. | 0..2^53-1 |

- **Result:** true when the player to move loses. An empty list gives true. Excel shows one cell.
- **Errors:** it never fails. Excel shows `#NUM!` for an invalid input or a result that is not available. It shows `#VALUE!` for another failure. Point at the cell to read the message, then correct the input that it names.
- **Example:** this function has no row in the exact results table yet, so this page shows no printed result for it.
- **Method:** It checks that the nim sum of the Grundy values of the heaps is 0.

### `CGT.OCTAL_GRUNDY`

- **In plain words:** Gives the Grundy value of each heap size in an octal game. Use it when a rule code such as `0.77` describes the game.
- **Call:** type `=CGT.OCTAL_GRUNDY(code, out)` in a cell.
- **Inputs:** `code`: text that starts with `0.`, then 1 to 32 digits from 0 to 7. The last digit is not 0. `out`: a list to fill. Entry `n` gets the value for a heap of `n` tokens. It can be empty. In the cell:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `code` | string | none | Text 0. followed by 1..32 octal digits, ending nonzero. | 1..32 |
  | `out` | number | none | Number of heap sizes, whole number in 0..16777216. | 0..16777216 |

- **Result:** nothing, but `out` is filled. Excel shows a matrix that spills into empty cells.
- **Errors:** the code has no `0.` start, has a wrong number of digits, has a wrong digit, or ends in 0 (`InvalidInput` for `code`). It fails with `NoValue` when a value reaches 8192. Excel shows `#NUM!` for an invalid input or a result that is not available. It shows `#VALUE!` for another failure. Point at the cell to read the message, then correct the input that it names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example octal_grundy 0.3;24 -->

  ```text
  =CGT.OCTAL_GRUNDY("0.3",24)
  ```

  ```text
  exact result: 0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1
  ```
- **Method:** It computes each value as the mex of the values of the positions that the code allows.

### `CGT.OCTAL_PERIOD`

- **In plain words:** Fills in the Grundy values and tells you when they start to repeat, if the list is long enough to prove it. Use it to find the repeat of an octal game.
- **Call:** type `=CGT.OCTAL_PERIOD(code, out)` in a cell.
- **Inputs:** `code`: the same text as for `octal_grundy`. `out`: a list to fill. A longer list gives more proof. In the cell:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `code` | string | none | Text 0. followed by 1..32 octal digits, ending nonzero. | 1..32 |
  | `out` | number | none | Number of heap sizes, whole number in 0..16777216. | 0..16777216 |

- **Result:** the start and the length of the repeat, or nothing when the list is too short to prove a repeat. Nothing does not prove that no repeat exists. Excel shows a matrix that spills into empty cells.
- **Errors:** the code is not valid (`InvalidInput` for `code`), or a value reaches 8192 (`NoValue`). Excel shows `#NUM!` for an invalid input or a result that is not available. It shows `#VALUE!` for another failure. Point at the cell to read the message, then correct the input that it names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example octal_period 0.3;400 -->

  ```text
  =CGT.OCTAL_PERIOD("0.3",400)
  ```

  ```text
  exact result: 0;2
  ```
- **Method:** It fills the list and looks for the smallest repeat that the octal periodicity theorem proves.

### `CGT.HEX_GRUNDY`

- **In plain words:** Gives the Grundy value of each heap size in a hexadecimal game. These games also allow a heap to split in three.
- **Call:** type `=CGT.HEX_GRUNDY(code, out)` in a cell.
- **Inputs:** `code`: text that starts with `d0.`, where `d0` is one of `0`, `4`, `8` or `c`. Then come 1 to 32 lowercase hexadecimal digits. The last digit is not 0, except that a single `0` is allowed when `d0` is not `0`. `out`: a list to fill. It can be empty. In the cell:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `code` | string | none | Text d0. followed by 1..32 lowercase hex digits; d0 is 0, 4, 8 or c; ending nonzero, or a single 0 when d0 is nonzero. | 1..32 |
  | `out` | number | none | Number of heap sizes, whole number in 0..16777216. | 0..16777216 |

- **Result:** nothing, but `out` is filled. Excel shows a matrix that spills into empty cells.
- **Errors:** the code is not valid (`InvalidInput` for `code`), or a value reaches 8192 (`NoValue`). Excel shows `#NUM!` for an invalid input or a result that is not available. It shows `#VALUE!` for another failure. Point at the cell to read the message, then correct the input that it names.
- **Example:** this function has no row in the exact results table yet, so this page shows no printed result for it.
- **Method:** It computes each value as the mex of the values of the positions that the code allows.

### `CGT.SUBTRACTION_GRUNDY`

- **In plain words:** Gives the Grundy value of each heap size in a game where a move removes a number of tokens from a fixed list. Use it to find which heap sizes lose.
- **Call:** type `=CGT.SUBTRACTION_GRUNDY(set, out)` in a cell.
- **Inputs:** `set`: the allowed numbers of tokens to remove. The list is not empty, its numbers rise in strict order, and each is from 1 to 64. `out`: a list to fill. Entry `n` gets the value for a heap of `n` tokens. It can be empty. In the cell:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `set` | range | tokens | Removable token counts, row by row, nonempty, strictly increasing integers in 1..64. | 1..64 |
  | `out` | number | none | Number of heap sizes, whole number in 0..16777216. | 0..16777216 |

- **Result:** nothing, but `out` is filled. Each value is at most the length of `set`. Excel shows a matrix that spills into empty cells.
- **Errors:** `set` is empty, not in strict order, has a repeat, or has a number outside 1 to 64 (`InvalidInput` for `set`). It also fails with `NoValue` when a value does not fit. Excel shows `#NUM!` for an invalid input or a result that is not available. It shows `#VALUE!` for another failure. Point at the cell to read the message, then correct the input that it names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example subtraction_grundy 1;60 -->

  ```text
  =CGT.SUBTRACTION_GRUNDY({1},60)
  ```

  ```text
  exact result: 0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1
  ```
- **Method:** It computes each value as the mex of the values of the heaps that one move reaches.

### `CGT.SUBTRACTION_PERIOD`

- **In plain words:** Tells you when the Grundy values of a subtraction game start to repeat and how long the repeating part is. Use it to describe all heap sizes at once.
- **Call:** type `=CGT.SUBTRACTION_PERIOD(set)` in a cell.
- **Inputs:** `set`: the allowed numbers of tokens to remove. The list is not empty, its numbers rise in strict order, and each is from 1 to 64. In the cell:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `set` | range | tokens | Removable token counts, row by row, nonempty, strictly increasing integers in 1..64. | 1..64 |

- **Result:** two whole numbers: where the repeat starts and the length of the repeat, both counted in heap sizes. Excel shows a matrix that spills into empty cells.
- **Errors:** `set` is not valid (`InvalidInput` for `set`). It fails with `NoValue` when the search takes more than 2^24 steps. Excel shows `#NUM!` for an invalid input or a result that is not available. It shows `#VALUE!` for another failure. Point at the cell to read the message, then correct the input that it names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example subtraction_period 1 -->

  ```text
  =CGT.SUBTRACTION_PERIOD({1})
  ```

  ```text
  exact result: 0;2
  ```
- **Method:** It follows the sequence in a window of fixed width until a window repeats.

### `CGT.BIRTHDAY`

- **In plain words:** Tells you on which day a surreal number is made. A small number is made early. Use it to size the list for `sign_expansion`.
- **Call:** type `=CGT.BIRTHDAY(x)` in a cell.
- **Inputs:** `x`: a dyadic rational `m / 2^k`, with `m` a 64-bit signed whole number and `k` from 0 to 62. In the cell:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `x` | range | none | Two cells: signed whole numerator in -(2^53-1)..2^53-1, exponent in 0..62; value numerator/2^exponent. | -(2^53-1)..2^53-1 |

- **Result:** the birthday, a whole number of days. Zero has birthday 0. Excel shows one cell.
- **Errors:** it never fails. Excel shows `#NUM!` for an invalid input or a result that is not available. It shows `#VALUE!` for another failure. Point at the cell to read the message, then correct the input that it names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example birthday -9 -->

  ```text
  =CGT.BIRTHDAY({-9,0})
  ```

  ```text
  exact result: 9
  ```
- **Method:** An integer has its absolute value as birthday; any other number has the floor of its absolute value, plus 1, plus `k`.

### `CGT.SIMPLEST_BETWEEN`

- **In plain words:** Finds the simplest surreal number between two bounds. Use it when you know an open range and want the number that is made first.
- **Call:** type `=CGT.SIMPLEST_BETWEEN(lo, hi)` in a cell.
- **Inputs:** `lo` and `hi`: dyadic rationals, or nothing for no bound. If both exist, `lo` is below `hi`. In the cell:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `lo` | range | none | Two cells: signed whole numerator within 2^53-1 in magnitude, exponent 0..62; empty means no bound. | 0..62 |
  | `hi` | range | none | Two cells in the same units and range as lo; empty means no bound; otherwise hi must exceed lo. | see meaning |

- **Result:** the number with the smallest birthday that lies strictly between the bounds. With no bounds, the result is 0. Excel shows a matrix that spills into empty cells.
- **Errors:** both bounds exist and `lo` is not below `hi` (`InvalidInput` for `hi`). It fails with `NoValue` when the answer does not fit a dyadic rational. Excel shows `#NUM!` for an invalid input or a result that is not available. It shows `#VALUE!` for another failure. Point at the cell to read the message, then correct the input that it names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example simplest_between 0;1 -->

  ```text
  =CGT.SIMPLEST_BETWEEN({0,0},{1,0})
  ```

  ```text
  exact result: 1/2
  ```
- **Method:** It searches the integers and then the halves, quarters and so on, until a number lies in the range.

### `CGT.SIGN_EXPANSION`

- **In plain words:** Writes a surreal number as a path of up and down steps from 0. Use it to see the number as a list of signs.
- **Call:** type `=CGT.SIGN_EXPANSION(x, out)` in a cell.
- **Inputs:** `x`: a dyadic rational. `out`: a list of signs to fill. It needs at least `birthday(x)` places. In the cell:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `x` | range | none | Two cells: signed whole numerator within 2^53-1 in magnitude, exponent 0..62; value numerator/2^exponent. | 0..62 |
  | `out` | number | none | Sign capacity, whole number in 0..16777216, at least the birthday. | 0..16777216 |

- **Result:** the count of signs written. The signs are +1 or -1. Excel shows a matrix that spills into empty cells.
- **Errors:** `out` is too short (`InvalidInput` for `out`). Nothing is written then. Excel shows `#NUM!` for an invalid input or a result that is not available. It shows `#VALUE!` for another failure. Point at the cell to read the message, then correct the input that it names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example sign_expansion -9;9 -->

  ```text
  =CGT.SIGN_EXPANSION({-9,0},9)
  ```

  ```text
  exact result: 9;---------
  ```
- **Method:** It walks from 0 to `x` in the tree of surreal numbers and records each step.

### `CGT.FROM_SIGN_EXPANSION`

- **In plain words:** Turns a path of up and down steps back into a surreal number. Use it to read a list of signs.
- **Call:** type `=CGT.FROM_SIGN_EXPANSION(signs)` in a cell.
- **Inputs:** `signs`: a list of +1 and -1 values. It can have any length. An empty list means 0. In the cell:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `signs` | range | none | Dimensionless signs -1 or +1, row by row; empty gives zero. | see meaning |

- **Result:** the dyadic rational at the end of the path. Excel shows a matrix that spills into empty cells.
- **Errors:** an entry is not +1 or -1 (`InvalidInput` for `signs`). It fails with `NoValue` when the result does not fit a dyadic rational. Excel shows `#NUM!` for an invalid input or a result that is not available. It shows `#VALUE!` for another failure. Point at the cell to read the message, then correct the input that it names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example from_sign_expansion - -->

  ```text
  =CGT.FROM_SIGN_EXPANSION({-})
  ```

  ```text
  exact result: -1
  ```
- **Method:** It walks from 0 in the tree of surreal numbers and follows each sign.

### `CGT.CANONICAL_OPTIONS`

- **In plain words:** Gives the left and right options that build a surreal number in its simplest form. Use it to see which two numbers make `x`.
- **Call:** type `=CGT.CANONICAL_OPTIONS(x)` in a cell.
- **Inputs:** `x`: a dyadic rational. In the cell:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `x` | range | none | Two cells: signed whole numerator within 2^53-1 in magnitude, exponent 0..62; value numerator/2^exponent. | 0..62 |

- **Result:** a pair. Each side is a number or nothing. Zero has no options. A whole number has only the option toward zero. Excel shows a matrix that spills into empty cells.
- **Errors:** it never fails. Excel shows `#NUM!` for an invalid input or a result that is not available. It shows `#VALUE!` for another failure. Point at the cell to read the message, then correct the input that it names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example canonical_options -9 -->

  ```text
  =CGT.CANONICAL_OPTIONS({-9,0})
  ```

  ```text
  exact result: none;-8
  ```
- **Method:** For `m / 2^k` with `k` at least 1, the options are `x` minus `1 / 2^k` and `x` plus `1 / 2^k`.

### `CGT.THERMOGRAPH_OF_NUMBER`

- **In plain words:** Builds the thermograph of a surreal number. Use it as a base to build the thermograph of a game.
- **Call:** type `=CGT.THERMOGRAPH_OF_NUMBER(x)` in a cell.
- **Inputs:** `x`: a dyadic rational. In the cell:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `x` | range | none | Two cells: signed whole numerator within 2^53-1 in magnitude, exponent 0..62; value numerator/2^exponent. | 0..62 |

- **Result:** a `Thermograph`. A whole number has temperature -1. Another number `m / 2^k` has temperature -1 / 2^k. Excel shows a matrix that spills into empty cells.
- **Errors:** a coordinate does not fit a dyadic rational, or a wall needs more than 32 points (`NoValue`). Excel shows `#NUM!` for an invalid input or a result that is not available. It shows `#VALUE!` for another failure. Point at the cell to read the message, then correct the input that it names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example thermograph_of_number 0 -->

  ```text
  =CGT.THERMOGRAPH_OF_NUMBER({0,0})
  ```

  ```text
  exact result: 0;-1;-1:0;-1:0
  ```
- **Method:** It builds two vertical walls at the value of the number.

### `CGT.THERMOGRAPH`

- **In plain words:** Builds the thermograph of a game from the thermographs of its left and right options. Use it to find the mean value and the temperature of a game.
- **Call:** type `=CGT.THERMOGRAPH(left, right)` in a cell.
- **Inputs:** `left` and `right`: lists of thermographs. Neither list is empty. In the cell:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `left` | range | none | Nonempty rows of signed whole numerators within 2^53-1 in magnitude and exponents 0..62; game values numerator/2^exponent. | 0..62 |
  | `right` | range | none | Nonempty rows in the same units and range as left; scaffolds must meet for temperature at least -1. | see meaning |

- **Result:** a `Thermograph` with a mast and a temperature. Excel shows a matrix that spills into empty cells.
- **Errors:** a list is empty (`InvalidInput` for `left`, then `right`). It fails with `NoValue` when the game hides a number (for example `{-5 | 5}`), a wall needs more than 32 points, or a value does not fit. Excel shows `#NUM!` for an invalid input or a result that is not available. It shows `#VALUE!` for another failure. Point at the cell to read the message, then correct the input that it names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example thermograph {1|1} -->

  ```text
  =CGT.THERMOGRAPH({1|1})
  ```

  ```text
  exact result: 1;0;-1:2,0:1;-1:0,0:1
  ```
- **Method:** It takes the best left walls and the best right walls of the options and follows them until they meet.

### `CGT.WYTHOFF_PAIR`

- **In plain words:** Gives the `k`-th losing position of Wythoff's game. Use it to list all losing positions in order.
- **Call:** type `=CGT.WYTHOFF_PAIR(k)` in a cell.
- **Inputs:** `k`: the index of the pair, from 0 to 2^64 - 1. It has no unit. In the cell:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `k` | number | none | Pair index, whole number in 0..2^53-1. | 0..2^53-1 |

- **Result:** two heap sizes in tokens, the smaller first. The index 0 gives (0, 0). Excel shows a matrix that spills into empty cells.
- **Errors:** the larger heap does not fit in 64 bits (`NoValue`). Excel shows `#NUM!` for an invalid input or a result that is not available. It shows `#VALUE!` for another failure. Point at the cell to read the message, then correct the input that it names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example wythoff_pair 0 -->

  ```text
  =CGT.WYTHOFF_PAIR(0)
  ```

  ```text
  exact result: 0;0
  ```
- **Method:** The smaller heap is `k` times the golden ratio, rounded down. The larger heap is the smaller one plus `k`.

### `CGT.IS_WYTHOFF_P_POSITION`

- **In plain words:** Tells you if the player to move loses at Wythoff's game. Use it to check a position.
- **Call:** type `=CGT.IS_WYTHOFF_P_POSITION(a, b)` in a cell.
- **Inputs:** `a` and `b`: the two heap sizes in tokens, each from 0 to 2^64 - 1. The order does not matter. In the cell:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `a` | number | tokens | Token count, whole number in 0..2^53-1. | 0..2^53-1 |
  | `b` | number | tokens | Token count, whole number in 0..2^53-1. | 0..2^53-1 |

- **Result:** true when the player to move loses. The position (0, 0) gives true. Excel shows one cell.
- **Errors:** it never fails. Excel shows `#NUM!` for an invalid input or a result that is not available. It shows `#VALUE!` for another failure. Point at the cell to read the message, then correct the input that it names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example is_wythoff_p_position 0;0 -->

  ```text
  =CGT.IS_WYTHOFF_P_POSITION(0,0)
  ```

  ```text
  exact result: true
  ```
- **Method:** It checks if the pair is one of the pairs from `wythoff_pair`.

### `CGT.WYTHOFF_WINNING_MOVE`

- **In plain words:** Tells you what heap sizes to leave so that you win at Wythoff's game. A move takes tokens from one heap, or the same number from both.
- **Call:** type `=CGT.WYTHOFF_WINNING_MOVE(a, b)` in a cell.
- **Inputs:** `a` and `b`: the two heap sizes in tokens, each from 0 to 2^64 - 1. In the cell:

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `a` | number | tokens | Token count, whole number in 0..2^53-1. | 0..2^53-1 |
  | `b` | number | tokens | Token count, whole number in 0..2^53-1. | 0..2^53-1 |

- **Result:** the new heap sizes, in the same order as the input. The result is nothing when the position is already losing. Excel shows a matrix that spills into empty cells.
- **Errors:** it never fails. Excel shows `#NUM!` for an invalid input or a result that is not available. It shows `#VALUE!` for another failure. Point at the cell to read the message, then correct the input that it names.
- **Example:** The result is shown in the exact notation: `;` between fields, `,` between list values, `n/d` for a fraction, `none` when there is no move.

  <!-- example wythoff_winning_move 0;4 -->

  ```text
  =CGT.WYTHOFF_WINNING_MOVE(0,4)
  ```

  ```text
  exact result: 0;0
  ```
- **Method:** It finds a losing position that one move can reach, and it keeps the most tokens.

## Errors

| Condition | Excel cell | Hover message |
| --------- | ---------- | ------------- |
| Invalid argument or exact result unavailable (`InvalidInput`, `NoValue`) | `#NUM!` | `field: reason` |
| Other wasm ABI status, including bad call or panic status | `#VALUE!` | `field: reason` |

The input name comes from the library error, or from the function input label when that name is empty. Point at the error cell to read the message. Never treat an unavailable exact result as zero. Fix the input and try again.

## Number types

- Inputs are double-precision cell values. A whole number must be exact: 0 up to 2^53-1, unless a function gives a smaller or signed range.
- Large integer results are decimal digit text, not rounded numbers. That text is not accepted as an input.
- A fraction is two cells: numerator and exponent in 0..62.
- A boolean shows as `TRUE` or `FALSE`.
- A matrix result spills into the cells next to the formula. These cells must be empty.
- Single precision: there is no single-precision interface. Excel gives double precision.

## Accuracy

Every result is exact integer arithmetic. The add-in replays every exact result of the library through the same code that Excel calls, and compares each result with the exact value. The largest error is 0.

## Release notes

- Unreleased: the Office add-in has 37 functions. The XLL has the same names. Neither is in a package registry.
- 0.1.1 (2026-12-08) and 0.1.0 (2026-12-07): releases of the Rust crate only. The Excel route has no release.

See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-cgt/blob/main/CHANGELOG.md).

## Help

Report a problem on the [issues page](https://github.com/ricemath/ricemath-cgt/issues).

## Technical notes

The XLL has its own page, with its install and technical text: [excel-xll.md](https://github.com/ricemath/ricemath-cgt/blob/main/docs/excel-xll.md). The Office.js add-in is built from `excel/` and the WebAssembly module.

### How it works

`excel/src/functions.html` loads Office.js and the compiled `register.js` ES module.
The manifest selects this shared runtime page with a long lifetime. After
`Office.onReady`, registration fetches the wasm module beside that page, calls
`load` and `setEngine`, installs the Office error factory, and associates every ID.
TypeScript validates worksheet inputs, calls the local wasm wrapper, and turns
exact results into cells; no mathematical algorithm is duplicated.

`excel/tools/addin.mjs functions-json` generates `excel/generated/functions.json`
from the function JSDoc. Metadata supplies names, descriptions, parameter types
and matrix shapes. `functions-json --check` rejects drift. The Rust bits are built
from `wasm/`, using `capi/` and the exact core `src/`. The build rewrites TypeScript
relative imports to JavaScript, copies the shared page, metadata and manifest, and
includes the wasm file when built. The wrapper has no runtime npm dependency.

### Build and sideload

These are **owner steps**, run from the repository root. The gate does not install
a Rust target, start an HTTPS server, sideload into Excel, or run online validation.
Use Node 22 with TypeScript stripping support (22.6 or later), Rust, and the host
JavaScript tools below. Install the target if needed:

```sh
rustup target add wasm32-unknown-unknown
nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-cgt-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_cgt_wasm.wasm target/wasm/ricemath_cgt_wasm.wasm
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
node excel/tools/addin.mjs build target/excel/dist
```

Serve `target/excel/dist` as the web root over HTTPS on `localhost:3000`, with a
certificate trusted by the Excel host. Keep the directory layout: the page is
`/excel/src/functions.html`, metadata is `/excel/generated/functions.json`, and
the wasm module is `/excel/src/ricemath_cgt_wasm.wasm`. Manifest URLs are local
sideload placeholders, not published service URLs. The source manifest checker
currently requires this localhost origin.

In an Excel host supporting CustomFunctionsRuntime and SharedRuntime 1.1, use
**Insert > Add-ins > Upload My Add-in**, choose `target/excel/dist/manifest.xml`,
then enter `=CGT.NIM_PRODUCT(2,3)`. Menu availability depends on host and tenant policy.
The online `office-addin-manifest validate target/excel/dist/manifest.xml` is a separate
owner check; the gate performs only local manifest checks.

### Lint and tests

Install development tools outside the repository as an owner step:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

The gate uses that prefix, or `RICEMATH_JS_TOOLS` when set. It never runs `npm install`.
Run `tools/gate.sh` from the root; success ends with `GATE GREEN`. Its Excel steps are:

1. Check generated `functions.json` against the JSDoc.
2. Run `tsc --strict --noEmit` for source and Node tests (when Node types exist).
3. Run typescript-eslint strict checks and `prettier --check excel`; check exception syntax even without eslint.
4. Check manifest XML, version, namespace, resources and local URLs.
5. Run every `excel/tests/*.test.ts` under Node over the built wasm module, with native fixture results.
6. Build the add-in into `target/excel/dist`.

Missing optional tools or the wasm target produce explicit `SKIPPED:` lines.
TypeScript is erasable; runtime tests use `--experimental-strip-types`.
A lint exception has exactly this form, with the actual rule and reason:
`// eslint-disable-next-line <rule> -- <reason>`.
Do not weaken lint configuration. The example receives separate strict type and
lint checks during this documentation change; the gate checks its formatting.

`docs.test.ts` runs the example with `RICEMATH_CGT_WASM`, compares every output
line with the block below, checks that the source block matches the file, and
checks all generated IDs appear in this document. A changed output line produces
a diagnostic with its document line number. Other Excel tests cover registration,
fixture equality, validation, manifest failures and build assets.
No Excel instance or network connection is needed for these Node tests.

### Example

Run after building the wasm module:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_cgt_wasm.wasm
```

Array constants use comma-separated columns; worksheet locales can use different
separators. Spilled rows appear as cells separated by two spaces. Numbers use
12 significant digits; digit-text results retain all digits. The `#NUM!` row is
an actual invalid inverse. The last row calls an unknown wasm ABI name to demonstrate
`#VALUE!`; it is a diagnostic, not an Excel formula or registered custom function.
Messages follow the cell codes.

<!-- expected output of excel/examples/example.ts -->

```text
Formula / diagnostic                       | Result
=CGT.NIM_PRODUCT(12345,6789)               | 8226
=CGT.BLUE_RED_STRING_VALUE({1,0,1})        | 3  2
=CGT.SUBTRACTION_PERIOD({1,3})             | 0  2
=CGT.BIRTHDAY({3,1})                       | 3
=CGT.WYTHOFF_PAIR(10)                      | 16  26
=CGT.NIM_INVERSE(0)                        | #NUM!: a: the nimber 0 has no inverse
ABI diagnostic (unknown function)          | #VALUE!: example: unknown function name: unknown
```

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/cgt.js";
import { call, setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

type Cell = number | string | boolean;
function format(value: Cell | Cell[][]): string {
  if (Array.isArray(value))
    return value.map((row): string => row.map(format).join("  ")).join("; ");
  if (typeof value === "boolean") return value ? "TRUE" : "FALSE";
  return typeof value === "number" ? String(Number(value.toPrecision(12))) : value;
}
function print(formula: string, compute: () => Cell | Cell[][]): void {
  let result: string;
  try {
    result = format(compute());
  } catch (error) {
    if (!(error instanceof Error)) throw error;
    result = error.message;
  }
  console.log(`${formula.padEnd(42)} | ${result}`);
}
const path = process.argv[2];
if (!path)
  throw new Error("Usage: node --experimental-strip-types excel/examples/example.ts <module.wasm>");
const module = await load(await readFile(path));
setEngine(module);
console.log(`${"Formula / diagnostic".padEnd(42)} | Result`);
print("=CGT.NIM_PRODUCT(12345,6789)", (): Cell => functions.nim_product(12345, 6789));
print("=CGT.BLUE_RED_STRING_VALUE({1,0,1})", (): Cell[][] =>
  functions.blue_red_string_value([[1, 0, 1]]),
);
print("=CGT.SUBTRACTION_PERIOD({1,3})", (): Cell[][] => functions.subtraction_period([[1, 3]]));
print("=CGT.BIRTHDAY({3,1})", (): Cell => functions.birthday([[3, 1]]));
print("=CGT.WYTHOFF_PAIR(10)", (): Cell[][] => functions.wythoff_pair(10));
print("=CGT.NIM_INVERSE(0)", (): Cell => functions.nim_inverse(0));
// Exercise the ABI error mapping without changing the worksheet functions.
print("ABI diagnostic (unknown function)", (): Cell[][] =>
  call((): Cell[][] => [Array.from(module.f64.call("unknown", []))], "example"),
);
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
