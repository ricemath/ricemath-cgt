# ricemath-cgt, for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-cgt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cgt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cgt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cgt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cgt/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cgt/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cgt/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-cgt/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-cgt/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cgt/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-cgt/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#vb)

This library does exact calculations for combinatorial games: nimber arithmetic, winning moves in nim and Wythoff's game, Grundy values, surreal numbers, thermographs of numbers and Hackenbush. The Fortran module `ricemath_cgt` calls the C library of this project. The source is in the [fortran folder](https://github.com/ricemath/ricemath-cgt/tree/main/fortran).

## Install

You need gfortran, the Fortran package manager fpm and Rust (cargo).

1. Get the source and build the C library:

```sh
git clone https://github.com/ricemath/ricemath-cgt
cd ricemath-cgt
cargo build --release -p ricemath-cgt-capi
```

2. Tell the linker and the program where the library is, then run the tests and the example:

```sh
export LD_LIBRARY_PATH="$PWD/target/release"
cd fortran
fpm test --link-flag "-L$LD_LIBRARY_PATH"
fpm run --example demo --link-flag "-L$LD_LIBRARY_PATH"
```

To use the module in your own fpm project, add this to your `fpm.toml`. Use the path of your copy. Give the same `--link-flag` when you build.

```toml
[dependencies]
ricemath_cgt = { path = "../ricemath-cgt/fortran" }
```

These commands are for Linux.

## Example

```fortran
program demo
  use, intrinsic :: iso_c_binding
  use ricemath_cgt
  implicit none
  integer(c_int64_t) :: product, inverse, heaps(3)
  type(rm_cgt_nim_move) :: move
  type(rm_cgt_error_detail) :: detail
  integer(c_int32_t) :: status

  status = rm_cgt_nim_product(5_c_int64_t, 6_c_int64_t, product, detail)
  if (status /= RM_CGT_OK) error stop cgt_error_message(status, detail)
  print "(a, a)", "nim product of 5 and 6: ", cgt_unsigned_text(product)

  heaps = [3, 4, 5]
  status = rm_cgt_nim_winning_move(heaps, size(heaps, kind=c_size_t), move, detail)
  if (status /= RM_CGT_OK) error stop cgt_error_message(status, detail)
  if (move%found == 1) then
    print "(a, i0, a, a)", "winning move: heap ", move%heap, " to size ", &
        cgt_unsigned_text(move%size)
  end if

  status = rm_cgt_nim_inverse(0_c_int64_t, inverse, detail)
  if (status /= RM_CGT_OK) print "(a)", cgt_error_message(status, detail)
end program demo
```

Its output:

<!-- expected output of fortran/example/demo.f90 -->
```text
nim product of 5 and 6: 8
winning move: heap 0 to size 1
invalid_input: a: the nimber 0 has no inverse
```

## Numbers, lists and text

- Fortran has no unsigned numbers. A whole number from 0 to 2^64 - 1 is an `integer(c_int64_t)` with the same bits, so 2^64 - 1 is `-1`. A number from 0 to 2^32 - 1 is an `integer(c_int32_t)` in the same way.
- `cgt_unsigned_text(v)` writes such a number as text. `cgt_unsigned(text, wide, ok)` reads text into `wide%lo` and `wide%hi`.
- A 128-bit number has two halves, `lo` and `hi`.
- A list is an array and its length, of kind `c_size_t`. Heap and list indices in results start at 0.
- A rule code is text that ends with `c_null_char`, such as `"0.77" // c_null_char`.
- A dyadic rational is the type `rm_cgt_dyadic`: the value is `num / 2^exp`.
- A yes or no result is 1 or 0.

## How to read an error

Each function returns a status. `RM_CGT_OK` (0) means that the call worked. Any other status means that it did not. The program does not stop.

- `cgt_error_kind(status)` gives the kind: `RM_CGT_INVALID_INPUT`, `RM_CGT_NO_VALUE` (the result does not fit), `RM_CGT_NULL_POINTER`, `RM_CGT_PANIC` or `RM_CGT_UNKNOWN_ERROR`.
- `detail` is the last argument, and you can leave it out. Give a `type(rm_cgt_error_detail)` to learn which input is wrong and why.
- `cgt_error_message(status, detail)` gives one line, such as `invalid_input: a: the nimber 0 has no inverse`.

Do not use a result when the status is not `RM_CGT_OK`.

`cgt_version()` gives the version of the library, and `cgt_error_kind_name(status)` gives the name of the kind.

## Functions

The name of each function in Fortran is `rm_cgt_` and the name in the header below. Numbers have no unit unless the text says tokens or coins.

## Nimber arithmetic

### nim_product

`status = rm_cgt_nim_product(a, b, out, detail)`

**In plain words:** Multiplies two nimbers by the nimber rules. Use it when you work with Grundy values and need the nimber product of two values.

**Inputs:** `a` and `b`: nimbers, whole numbers from 0 to 2^64 - 1. They have no unit.

**Result:** the nim product, a whole number from 0 to 2^64 - 1.

**It fails when:** it never fails.

### nim_square

`status = rm_cgt_nim_square(a, out, detail)`

**In plain words:** Gives the nim product of a nimber with itself. Use it when you need `a` times `a` under the nimber rules.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** the nim square, a whole number from 0 to 2^64 - 1.

**It fails when:** it never fails.

### nim_power

`status = rm_cgt_nim_power(a, e, out, detail)`

**In plain words:** Multiplies a nimber by itself `e` times under the nimber rules. Use it for repeated nimber products.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. `e`: the exponent, a whole number from 0 to 2^64 - 1. Neither has a unit.

**Result:** the nim power. An exponent of 0 gives 1, also when `a` is 0.

**It fails when:** it never fails.

### nim_inverse

`status = rm_cgt_nim_inverse(a, out, detail)`

**In plain words:** Finds the nimber that gives 1 when you multiply it with `a`. Use it to divide in nimber arithmetic.

**Inputs:** `a`: a nimber from 1 to 2^64 - 1. It has no unit.

**Result:** the nimber `x` with `a` times `x` equal to 1.

**It fails when:** `a` is 0. The error is `InvalidInput` for `a`.

## Nimber fields

### nim_sqrt

`status = rm_cgt_nim_sqrt(a, out, detail)`

**In plain words:** Finds the square root of a nimber. Every nimber has exactly one square root, so you can always ask.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** the nimber whose nim square is `a`.

**It fails when:** it never fails.

### nim_trace

`status = rm_cgt_nim_trace(a, out, detail)`

**In plain words:** Reduces a nimber to a single bit, 0 or 1. Use it when you study the structure of the nimber field.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** 0 or 1, as a whole number.

**It fails when:** it never fails.

### nim_order

`status = rm_cgt_nim_order(a, out, detail)`

**In plain words:** Tells you how many times you must multiply a nimber by itself to get 1. Use it to learn how large the cycle of a nimber is.

**Inputs:** `a`: a nimber from 1 to 2^64 - 1. It has no unit.

**Result:** the smallest exponent `e` above 0 with `a` to the power `e` equal to 1.

**It fails when:** `a` is 0. The error is `InvalidInput` for `a`.

### nim_discrete_log

`status = rm_cgt_nim_discrete_log(base, a, out, detail)`

**In plain words:** Finds the exponent that turns one nimber into another. Use it when you know `base` and the target `a`, and you want the power.

**Inputs:** `base`: a nimber from 1 to 2^64 - 1. `a`: a nimber from 1 to 2^64 - 1. Neither has a unit.

**Result:** the smallest exponent `e`, 0 or more, with `base` to the power `e` equal to `a`.

**It fails when:** `base` or `a` is 0 (`InvalidInput`), or `a` is not a power of `base` (`NoValue`).

### nim_is_primitive

`status = rm_cgt_nim_is_primitive(a, out, detail)`

**In plain words:** Tells you if a nimber makes all other non-zero nimbers when you take its powers. Use it to find a good base for `nim_discrete_log`.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** true or false. The number 0 gives false.

**It fails when:** it never fails.

### nim_product_128

`status = rm_cgt_nim_product_128(a_lo, a_hi, b_lo, b_hi, out, detail)`

**In plain words:** Multiplies two large nimbers by the nimber rules. Use it when 64 bits are not enough.

**Inputs:** `a` and `b`: nimbers from 0 to 2^128 - 1. They have no unit.

**Result:** the nim product, a whole number from 0 to 2^128 - 1.

**It fails when:** it never fails.

### nim_square_128

`status = rm_cgt_nim_square_128(a_lo, a_hi, out, detail)`

**In plain words:** Gives the nim square of a large nimber. Use it when 64 bits are not enough.

**Inputs:** `a`: a nimber from 0 to 2^128 - 1. It has no unit.

**Result:** the nim square, a whole number from 0 to 2^128 - 1.

**It fails when:** it never fails.

### nim_power_128

`status = rm_cgt_nim_power_128(a_lo, a_hi, e_lo, e_hi, out, detail)`

**In plain words:** Raises a large nimber to a power. Use it when 64 bits are not enough.

**Inputs:** `a`: a nimber from 0 to 2^128 - 1. `e`: the exponent, from 0 to 2^128 - 1. Neither has a unit.

**Result:** the nim power. An exponent of 0 gives 1.

**It fails when:** it never fails.

### nim_inverse_128

`status = rm_cgt_nim_inverse_128(a_lo, a_hi, out, detail)`

**In plain words:** Finds the inverse of a large nimber. Use it to divide when 64 bits are not enough.

**Inputs:** `a`: a nimber from 1 to 2^128 - 1. It has no unit.

**Result:** the nimber that gives 1 when you multiply it with `a`.

**It fails when:** `a` is 0. The error is `InvalidInput` for `a`.

## Nim positions

### nim_winning_move

`status = rm_cgt_nim_winning_move(heaps, heaps_len, out, detail)`

**In plain words:** Tells you which heap to reduce, and to what size, so that you win at nim. Use it when it is your turn and the last token wins.

**Inputs:** `heaps`: a list of heap sizes in tokens. Each size is from 0 to 2^64 - 1. The list can have any length.

**Result:** the heap index (from 0) and the new size of that heap, or nothing when you are already in a losing position. The result is not the number of tokens to take.

**It fails when:** it never fails.

### misere_nim_is_p_position

`status = rm_cgt_misere_nim_is_p_position(heaps, heaps_len, out, detail)`

**In plain words:** Tells you if the player to move loses at nim when the last token loses. Use it for the misere rule.

**Inputs:** `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. The list can have any length.

**Result:** true when the player to move loses, and false if not. An empty list gives false.

**It fails when:** it never fails.

### moore_nim_is_p_position

`status = rm_cgt_moore_nim_is_p_position(heaps, heaps_len, k, out, detail)`

**In plain words:** Tells you if the player to move loses at Moore's nim. In this game, a move can take tokens from up to `k` heaps at once.

**Inputs:** `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. `k`: how many heaps one move may touch, from 1 to 2^32 - 1.

**Result:** true when the player to move loses. An empty list gives true.

**It fails when:** `k` is 0. The error is `InvalidInput` for `k`.

### staircase_nim_winning_move

`status = rm_cgt_staircase_nim_winning_move(coins, coins_len, out, detail)`

**In plain words:** Tells you which move wins at staircase nim. In this game, coins sit on steps, and a move takes coins from a step to the step below.

**Inputs:** `coins`: a list of coin counts, each from 0 to 2^64 - 1. Entry `i` is on step `i + 1`. The list can have any length.

**Result:** the index of the step and the number of coins to move, or nothing when you are in a losing position.

**It fails when:** it never fails.

### lasker_nim_grundy

`status = rm_cgt_lasker_nim_grundy(n, out, detail)`

**In plain words:** Gives the Grundy value of one heap in Lasker's nim. In this game, a move takes tokens from a heap or splits a heap in two.

**Inputs:** `n`: the heap size in tokens, from 0 to 2^64 - 1.

**Result:** the Grundy value. For the size 2^64 - 1 the true value does not fit, and the result is 2^64 - 1.

**It fails when:** it never fails.

### lasker_nim_is_p_position

`status = rm_cgt_lasker_nim_is_p_position(heaps, heaps_len, out, detail)`

**In plain words:** Tells you if the player to move loses at Lasker's nim. Use it to check a whole position.

**Inputs:** `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. The list can have any length.

**Result:** true when the player to move loses. An empty list gives true.

**It fails when:** it never fails.

## Subtraction and octal games

### subtraction_grundy

`status = rm_cgt_subtraction_grundy(moves, set_len, out, out_len, detail)`

**In plain words:** Gives the Grundy value of each heap size in a game where a move removes a number of tokens from a fixed list. Use it to find which heap sizes lose.

**Inputs:** `set`: the allowed numbers of tokens to remove. The list is not empty, its numbers rise in strict order, and each is from 1 to 64. `out`: a list to fill. Entry `n` gets the value for a heap of `n` tokens. It can be empty.

**Result:** nothing, but `out` is filled. Each value is at most the length of `set`.

**It fails when:** `set` is empty, not in strict order, has a repeat, or has a number outside 1 to 64 (`InvalidInput` for `set`). It also fails with `NoValue` when a value does not fit.

### subtraction_period

`status = rm_cgt_subtraction_period(moves, set_len, out, detail)`

**In plain words:** Tells you when the Grundy values of a subtraction game start to repeat and how long the repeating part is. Use it to describe all heap sizes at once.

**Inputs:** `set`: the allowed numbers of tokens to remove. The list is not empty, its numbers rise in strict order, and each is from 1 to 64.

**Result:** two whole numbers: where the repeat starts and the length of the repeat, both counted in heap sizes.

**It fails when:** `set` is not valid (`InvalidInput` for `set`). It fails with `NoValue` when the search takes more than 2^24 steps.

### octal_grundy

`status = rm_cgt_octal_grundy(code, out, out_len, detail)`

**In plain words:** Gives the Grundy value of each heap size in an octal game. Use it when a rule code such as `0.77` describes the game.

**Inputs:** `code`: text that starts with `0.`, then 1 to 32 digits from 0 to 7. The last digit is not 0. `out`: a list to fill. Entry `n` gets the value for a heap of `n` tokens. It can be empty.

**Result:** nothing, but `out` is filled.

**It fails when:** the code has no `0.` start, has a wrong number of digits, has a wrong digit, or ends in 0 (`InvalidInput` for `code`). It fails with `NoValue` when a value reaches 8192.

### octal_period

`status = rm_cgt_octal_period(code, out, out_len, period, detail)`

**In plain words:** Fills in the Grundy values and tells you when they start to repeat, if the list is long enough to prove it. Use it to find the repeat of an octal game.

**Inputs:** `code`: the same text as for `octal_grundy`. `out`: a list to fill. A longer list gives more proof.

**Result:** the start and the length of the repeat, or nothing when the list is too short to prove a repeat. Nothing does not prove that no repeat exists.

**It fails when:** the code is not valid (`InvalidInput` for `code`), or a value reaches 8192 (`NoValue`).

### hex_grundy

`status = rm_cgt_hex_grundy(code, out, out_len, detail)`

**In plain words:** Gives the Grundy value of each heap size in a hexadecimal game. These games also allow a heap to split in three.

**Inputs:** `code`: text that starts with `d0.`, where `d0` is one of `0`, `4`, `8` or `c`. Then come 1 to 32 lowercase hexadecimal digits. The last digit is not 0, except that a single `0` is allowed when `d0` is not `0`. `out`: a list to fill. It can be empty.

**Result:** nothing, but `out` is filled.

**It fails when:** the code is not valid (`InvalidInput` for `code`), or a value reaches 8192 (`NoValue`).

## Surreal numbers

### birthday

`status = rm_cgt_birthday(x, out, detail)`

**In plain words:** Tells you on which day a surreal number is made. A small number is made early. Use it to size the list for `sign_expansion`.

**Inputs:** `x`: a dyadic rational `m / 2^k`, with `m` a 64-bit signed whole number and `k` from 0 to 62.

**Result:** the birthday, a whole number of days. Zero has birthday 0.

**It fails when:** it never fails.

### simplest_between

`status = rm_cgt_simplest_between(has_lo, lo, has_hi, hi, out, detail)`

**In plain words:** Finds the simplest surreal number between two bounds. Use it when you know an open range and want the number that is made first.

**Inputs:** `lo` and `hi`: dyadic rationals, or nothing for no bound. If both exist, `lo` is below `hi`.

**Result:** the number with the smallest birthday that lies strictly between the bounds. With no bounds, the result is 0.

**It fails when:** both bounds exist and `lo` is not below `hi` (`InvalidInput` for `hi`). It fails with `NoValue` when the answer does not fit a dyadic rational.

### sign_expansion

`status = rm_cgt_sign_expansion(x, out, out_len, length, detail)`

**In plain words:** Writes a surreal number as a path of up and down steps from 0. Use it to see the number as a list of signs.

**Inputs:** `x`: a dyadic rational. `out`: a list of signs to fill. It needs at least `birthday(x)` places.

**Result:** the count of signs written. The signs are +1 or -1.

**It fails when:** `out` is too short (`InvalidInput` for `out`). Nothing is written then.

### from_sign_expansion

`status = rm_cgt_from_sign_expansion(signs, signs_len, out, detail)`

**In plain words:** Turns a path of up and down steps back into a surreal number. Use it to read a list of signs.

**Inputs:** `signs`: a list of +1 and -1 values. It can have any length. An empty list means 0.

**Result:** the dyadic rational at the end of the path.

**It fails when:** an entry is not +1 or -1 (`InvalidInput` for `signs`). It fails with `NoValue` when the result does not fit a dyadic rational.

### canonical_options

`status = rm_cgt_canonical_options(x, out, detail)`

**In plain words:** Gives the left and right options that build a surreal number in its simplest form. Use it to see which two numbers make `x`.

**Inputs:** `x`: a dyadic rational.

**Result:** a pair. Each side is a number or nothing. Zero has no options. A whole number has only the option toward zero.

**It fails when:** it never fails.

## Hackenbush

### blue_red_string_value

`status = rm_cgt_blue_red_string_value(blue, blue_len, out, detail)`

**In plain words:** Gives the value of a stalk of blue and red edges. Blue edges help the left player. Red edges help the right player.

**Inputs:** `blue`: a list of true or false values, from the ground up. True is a blue edge. False is a red edge. The list can be empty.

**Result:** the exact value, a dyadic rational. An empty list gives 0.

**It fails when:** the value does not fit a dyadic rational (`NoValue`).

### green_tree_value

`status = rm_cgt_green_tree_value(parent, parent_len, out, detail)`

**In plain words:** Gives the nimber of a green tree. Both players may cut any edge of a green tree. Use it to find who wins.

**Inputs:** `parent`: a list with one entry for each edge. Vertex 0 is the ground. Entry `i - 1` is the parent of vertex `i`, and it must be below `i`. There are at most 256 edges.

**Result:** the nimber of the tree. An empty list gives 0.

**It fails when:** a parent index is not below its vertex, or there are more than 256 edges (`InvalidInput` for `parent`). It fails with `NoValue` when a value does not fit.

### green_graph_value

`status = rm_cgt_green_graph_value(edges, edges_len, out, detail)`

**In plain words:** Gives the nimber of a green drawing that may have loops and cycles. Use it when the picture is not a tree.

**Inputs:** `edges`: a list of pairs of vertex labels, from 0 to 256. Label 0 is the ground. There are at most 256 edges.

**Result:** the nimber of the drawing. An empty list gives 0.

**It fails when:** there are more than 256 edges or a label is above 256 (`InvalidInput` for `edges`). It fails with `NoValue` on overflow.

## Wythoff's game

### wythoff_pair

`status = rm_cgt_wythoff_pair(k, out, detail)`

**In plain words:** Gives the `k`-th losing position of Wythoff's game. Use it to list all losing positions in order.

**Inputs:** `k`: the index of the pair, from 0 to 2^64 - 1. It has no unit.

**Result:** two heap sizes in tokens, the smaller first. The index 0 gives (0, 0).

**It fails when:** the larger heap does not fit in 64 bits (`NoValue`).

### is_wythoff_p_position

`status = rm_cgt_is_wythoff_p_position(a, b, out, detail)`

**In plain words:** Tells you if the player to move loses at Wythoff's game. Use it to check a position.

**Inputs:** `a` and `b`: the two heap sizes in tokens, each from 0 to 2^64 - 1. The order does not matter.

**Result:** true when the player to move loses. The position (0, 0) gives true.

**It fails when:** it never fails.

### wythoff_winning_move

`status = rm_cgt_wythoff_winning_move(a, b, out, detail)`

**In plain words:** Tells you what heap sizes to leave so that you win at Wythoff's game. A move takes tokens from one heap, or the same number from both.

**Inputs:** `a` and `b`: the two heap sizes in tokens, each from 0 to 2^64 - 1.

**Result:** the new heap sizes, in the same order as the input. The result is nothing when the position is already losing.

**It fails when:** it never fails.

## Thermographs

### thermograph_of_number

`status = rm_cgt_thermograph_of_number(x, out, detail)`

**In plain words:** Builds the thermograph of a surreal number. Use it as a base to build the thermograph of a game.

**Inputs:** `x`: a dyadic rational.

**Result:** a `Thermograph`. A whole number has temperature -1. Another number `m / 2^k` has temperature -1 / 2^k.

**It fails when:** a coordinate does not fit a dyadic rational, or a wall needs more than 32 points (`NoValue`).

Not in this language: thermograph. The thermograph of a general game is not in the C library. Use `thermograph_of_number` for a number.

## Release notes

- 0.1.1: first Fortran module.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
