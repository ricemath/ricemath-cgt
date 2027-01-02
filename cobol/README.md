# ricemath-cgt, for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-cgt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cgt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cgt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cgt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cgt/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cgt/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cgt/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cgt/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cgt/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cgt/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cgt/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cgt/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cgt/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cgt/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cgt/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cgt/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cgt/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-cgt/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-cgt/blob/main/blood/README.md)

This library does exact calculations for combinatorial games: nimber arithmetic, winning moves in nim and Wythoff's game, Grundy values, surreal numbers, thermographs of numbers and Hackenbush. Your COBOL program calls the C library of this project with `CALL`. The source is in the [cobol folder](https://github.com/ricemath/ricemath-cgt/tree/main/cobol).

## Install

You need GnuCOBOL 3 or later (`cobc`) and Rust (cargo). These commands are for Linux.

1. Get the source and build the C library:

```sh
git clone https://github.com/ricemath/ricemath-cgt
cd ricemath-cgt
cargo build --release -p ricemath-cgt-capi
```

2. Compile your program with the copybooks in `cobol/copy` and link the library:

```sh
cobc -x -free -I cobol/copy -o demo cobol/example/demo.cob \
    target/release/libricemath_cgt_capi.a -ldl -lpthread -lm
./demo
```

The copybooks are `RMCGTST` (status codes, constants and the error detail), `RMCGTDET` and `RMCGTTYP` (the structs), and `RMCGTVER` (the version text pointer). Use `COPY RMCGTST.` in `WORKING-STORAGE`.

## Example

```cobol
       >>SOURCE FORMAT FREE
IDENTIFICATION DIVISION.
PROGRAM-ID. DEMO.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMCGTST.
COPY RMCGTDET.
COPY RMCGTTYP.
01 WS-STATUS     BINARY-LONG.
01 WS-A          BINARY-DOUBLE UNSIGNED VALUE 5.
01 WS-B          BINARY-DOUBLE UNSIGNED VALUE 6.
01 WS-OUT        BINARY-DOUBLE UNSIGNED.
01 WS-ZERO       BINARY-DOUBLE UNSIGNED VALUE 0.
01 WS-SHOW       PIC Z(19)9.
PROCEDURE DIVISION.
MAIN-PARA.
    CALL STATIC "rm_cgt_nim_product" USING BY VALUE WS-A WS-B
         BY REFERENCE WS-OUT RM-CGT-ERROR-DETAIL
         RETURNING WS-STATUS
    IF WS-STATUS NOT = RM-CGT-OK
        DISPLAY "error " WS-STATUS
        STOP RUN RETURNING 1
    END-IF
    MOVE WS-OUT TO WS-SHOW
    DISPLAY "nim product of 5 and 6: " FUNCTION TRIM(WS-SHOW)
    STOP RUN.
```

The full example, `cobol/example/demo.cob`, also finds a winning move and shows an error. Its output:

<!-- expected output of cobol/example/demo.cob -->
```text
nim product of 5 and 6: 8
winning move: heap 0 to size 1
status 257: a: the nimber 0 has no inverse
```

## Numbers, lists and text

- A whole number from 0 to 2^64 - 1 is `BINARY-DOUBLE UNSIGNED`. A number from 0 to 2^32 - 1 is `BINARY-LONG UNSIGNED`. A status is `BINARY-LONG`.
- A C `double` is `COMP-2`. A C `float` is `COMP-1`. The header has no function that takes one.
- Pass a number BY VALUE when the C function takes it by value, as in the example. Pass a result, a list or a struct BY REFERENCE.
- A list is a table of `BINARY-DOUBLE UNSIGNED` and its length, as `BINARY-DOUBLE UNSIGNED` BY VALUE. Heap and list indices in results start at 0.
- A rule code is text that ends with `X"00"`, such as `"0.77" & X"00"`.
- A dyadic rational is `RM-CGT-DYADIC`: the value is `RM-DY-NUM / 2^RM-DY-EXP`.
- A 128-bit number is `RM-CGT-U128`, with two halves, `RM-U128-LO` and `RM-U128-HI`.
- A yes or no result is 1 or 0.
- Use `CALL STATIC`. The library is linked into your program.
- No function of this library takes a callback, so no function is left out for that reason. Every function in the list below can be called from COBOL.

## How to read an error

Each calculation returns a status. `RM-CGT-OK` (0) means that the call worked. Any other status means that it did not. The program does not stop.

- The status is a code, such as 257. To get the kind, call `rm_cgt_error_kind` with the status BY VALUE. The kinds are `RM-CGT-INVALID-INPUT` (1), `RM-CGT-NO-VALUE` (2, the result does not fit), `RM-CGT-NULL-POINTER` (3), `RM-CGT-PANIC` (4) and `RM-CGT-UNKNOWN-ERROR` (5).
- The last argument of each function is `RM-CGT-ERROR-DETAIL`. After an error, `RM-DET-FIELD` names the input that is wrong and `RM-DET-REASON` says why. Both are text that ends with low-values, so use `INSPECT ... REPLACING ALL LOW-VALUE BY SPACE` before you show them.

Do not use a result when the status is not `RM-CGT-OK`.

## Functions

### version

**In plain words:** Gives the version of the linked library as text. Use it to check which library your program uses.

Use `COPY RMCGTVER.` in `WORKING-STORAGE`, then
`CALL STATIC "rm_cgt_version" RETURNING RM-CGT-VERSION-PTR`.
This call takes no arguments and returns a pointer, with no status or error detail.
Set the address of a text field in `LINKAGE SECTION` to `RM-CGT-VERSION-PTR`
and read its characters up to `X"00"`. The library owns the text; do not change or free it.
The complete call and text check are in `cobol/test/version.cob`.

The name of each function is `rm_cgt_` and the name below. Each call has the inputs in the order given, then the result, then `RM-CGT-ERROR-DETAIL`. Numbers have no unit unless the text says tokens or coins. A function with no "It fails when" line never fails.

## Nimber arithmetic
### nim_product
**In plain words:** Multiplies two nimbers by the nimber rules. Use it when you work with Grundy values and need the nimber product of two values.
- `CALL STATIC "rm_cgt_nim_product" USING BY VALUE a b BY REFERENCE out detail` **Inputs:** `a` and `b`: nimbers, whole numbers from 0 to 2^64 - 1. They have no unit.
- **Result:** the nim product, a whole number from 0 to 2^64 - 1.
### nim_square
**In plain words:** Gives the nim product of a nimber with itself. Use it when you need `a` times `a` under the nimber rules.
- `rm_cgt_nim_square` **Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.
- **Result:** the nim square, a whole number from 0 to 2^64 - 1.
### nim_power
**In plain words:** Multiplies a nimber by itself `e` times under the nimber rules. Use it for repeated nimber products.
- `rm_cgt_nim_power` **Inputs:** `a`: a nimber from 0 to 2^64 - 1. `e`: the exponent, a whole number from 0 to 2^64 - 1. Neither has a unit.
- **Result:** the nim power. An exponent of 0 gives 1, also when `a` is 0.
### nim_inverse
**In plain words:** Finds the nimber that gives 1 when you multiply it with `a`. Use it to divide in nimber arithmetic.
- `rm_cgt_nim_inverse` **Inputs:** `a`: a nimber from 1 to 2^64 - 1. It has no unit.
- **Result:** the nimber `x` with `a` times `x` equal to 1.
- **It fails when:** `a` is 0. The error is `InvalidInput` for `a`.

## Nimber fields
### nim_sqrt
**In plain words:** Finds the square root of a nimber. Every nimber has exactly one square root, so you can always ask.
- `rm_cgt_nim_sqrt` **Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.
- **Result:** the nimber whose nim square is `a`.
### nim_trace
**In plain words:** Reduces a nimber to a single bit, 0 or 1. Use it when you study the structure of the nimber field.
- `rm_cgt_nim_trace` **Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.
- **Result:** 0 or 1, as a whole number.
### nim_order
**In plain words:** Tells you how many times you must multiply a nimber by itself to get 1. Use it to learn how large the cycle of a nimber is.
- `rm_cgt_nim_order` **Inputs:** `a`: a nimber from 1 to 2^64 - 1. It has no unit.
- **Result:** the smallest exponent `e` above 0 with `a` to the power `e` equal to 1.
- **It fails when:** `a` is 0. The error is `InvalidInput` for `a`.
### nim_discrete_log
**In plain words:** Finds the exponent that turns one nimber into another. Use it when you know `base` and the target `a`, and you want the power.
- `rm_cgt_nim_discrete_log` **Inputs:** `base`: a nimber from 1 to 2^64 - 1. `a`: a nimber from 1 to 2^64 - 1. Neither has a unit.
- **Result:** the smallest exponent `e`, 0 or more, with `base` to the power `e` equal to `a`.
- **It fails when:** `base` or `a` is 0 (`InvalidInput`), or `a` is not a power of `base` (`NoValue`).
### nim_is_primitive
**In plain words:** Tells you if a nimber makes all other non-zero nimbers when you take its powers. Use it to find a good base for `nim_discrete_log`.
- `rm_cgt_nim_is_primitive` **Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.
- **Result:** true or false. The number 0 gives false.
### nim_product_128
**In plain words:** Multiplies two large nimbers by the nimber rules. Use it when 64 bits are not enough.
- `rm_cgt_nim_product_128` **Inputs:** `a` and `b`: nimbers from 0 to 2^128 - 1, each as a low half and a high half. They have no unit.
- **Result:** the nim product, a whole number from 0 to 2^128 - 1.
### nim_square_128
**In plain words:** Gives the nim square of a large nimber. Use it when 64 bits are not enough.
- `rm_cgt_nim_square_128` **Inputs:** `a`: a nimber from 0 to 2^128 - 1. It has no unit.
- **Result:** the nim square, a whole number from 0 to 2^128 - 1.
### nim_power_128
**In plain words:** Raises a large nimber to a power. Use it when 64 bits are not enough.
- `rm_cgt_nim_power_128` **Inputs:** `a`: a nimber from 0 to 2^128 - 1. `e`: the exponent, from 0 to 2^128 - 1. Neither has a unit.
- **Result:** the nim power. An exponent of 0 gives 1.
### nim_inverse_128
**In plain words:** Finds the inverse of a large nimber. Use it to divide when 64 bits are not enough.
- `rm_cgt_nim_inverse_128` **Inputs:** `a`: a nimber from 1 to 2^128 - 1. It has no unit.
- **Result:** the nimber that gives 1 when you multiply it with `a`.
- **It fails when:** `a` is 0. The error is `InvalidInput` for `a`.

## Nim positions
### nim_winning_move
**In plain words:** Tells you which heap to reduce, and to what size, so that you win at nim. Use it when it is your turn and the last token wins.
- `rm_cgt_nim_winning_move` **Inputs:** `heaps`: a list of heap sizes in tokens. Each size is from 0 to 2^64 - 1. The list can have any length.
- **Result:** the heap index (from 0) and the new size of that heap in `RM-CGT-NIM-MOVE`, or nothing (`RM-MOVE-FOUND` is 0) when you are already in a losing position. The result is not the number of tokens to take.
### misere_nim_is_p_position
**In plain words:** Tells you if the player to move loses at nim when the last token loses. Use it for the misere rule.
- `rm_cgt_misere_nim_is_p_position` **Inputs:** `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. The list can have any length.
- **Result:** true when the player to move loses, and false if not. An empty list gives false.
### moore_nim_is_p_position
**In plain words:** Tells you if the player to move loses at Moore's nim. In this game, a move can take tokens from up to `k` heaps at once.
- `rm_cgt_moore_nim_is_p_position` **Inputs:** `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. `k`: how many heaps one move may touch, from 1 to 2^32 - 1.
- **Result:** true when the player to move loses. An empty list gives true.
- **It fails when:** `k` is 0. The error is `InvalidInput` for `k`.
### staircase_nim_winning_move
**In plain words:** Tells you which move wins at staircase nim. In this game, coins sit on steps, and a move takes coins from a step to the step below.
- `rm_cgt_staircase_nim_winning_move` **Inputs:** `coins`: a list of coin counts, each from 0 to 2^64 - 1. Entry `i` is on step `i + 1`. The list can have any length.
- **Result:** the index of the step and the number of coins to move, or nothing when you are in a losing position.
### lasker_nim_grundy
**In plain words:** Gives the Grundy value of one heap in Lasker's nim. In this game, a move takes tokens from a heap or splits a heap in two.
- `rm_cgt_lasker_nim_grundy` **Inputs:** `n`: the heap size in tokens, from 0 to 2^64 - 1.
- **Result:** the Grundy value. For the size 2^64 - 1 the true value does not fit, and the result is 2^64 - 1.
### lasker_nim_is_p_position
**In plain words:** Tells you if the player to move loses at Lasker's nim. Use it to check a whole position.
- `rm_cgt_lasker_nim_is_p_position` **Inputs:** `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. The list can have any length.
- **Result:** true when the player to move loses. An empty list gives true.

## Subtraction and octal games
### subtraction_grundy
**In plain words:** Gives the Grundy value of each heap size in a game where a move removes a number of tokens from a fixed list. Use it to find which heap sizes lose.
- `rm_cgt_subtraction_grundy` **Inputs:** `set`: the allowed numbers of tokens to remove. The list is not empty, its numbers rise in strict order, and each is from 1 to 64. `out`: a list to fill. Entry `n` gets the value for a heap of `n` tokens. It can be empty.
- **Result:** nothing, but `out` is filled. Each value is at most the length of `set`.
- **It fails when:** `set` is empty, not in strict order, has a repeat, or has a number outside 1 to 64 (`InvalidInput` for `set`). It also fails with `NoValue` when a value does not fit.
### subtraction_period
**In plain words:** Tells you when the Grundy values of a subtraction game start to repeat and how long the repeating part is. Use it to describe all heap sizes at once.
- `rm_cgt_subtraction_period` **Inputs:** `set`: the allowed numbers of tokens to remove. The list is not empty, its numbers rise in strict order, and each is from 1 to 64.
- **Result:** two whole numbers: where the repeat starts and the length of the repeat, both counted in heap sizes.
- **It fails when:** `set` is not valid (`InvalidInput` for `set`). It fails with `NoValue` when the search takes more than 2^24 steps.
### octal_grundy
**In plain words:** Gives the Grundy value of each heap size in an octal game. Use it when a rule code such as `0.77` describes the game.
- `rm_cgt_octal_grundy` **Inputs:** `code`: text that starts with `0.`, then 1 to 32 digits from 0 to 7. The last digit is not 0. `out`: a list to fill. Entry `n` gets the value for a heap of `n` tokens. It can be empty.
- **Result:** nothing, but `out` is filled.
- **It fails when:** the code has no `0.` start, has a wrong number of digits, has a wrong digit, or ends in 0 (`InvalidInput` for `code`). It fails with `NoValue` when a value reaches 8192.
### octal_period
**In plain words:** Fills in the Grundy values and tells you when they start to repeat, if the list is long enough to prove it. Use it to find the repeat of an octal game.
- `rm_cgt_octal_period` **Inputs:** `code`: the same text as for `octal_grundy`. `out`: a list to fill. A longer list gives more proof.
- **Result:** the start and the length of the repeat, or nothing when the list is too short to prove a repeat. Nothing does not prove that no repeat exists.
- **It fails when:** the code is not valid (`InvalidInput` for `code`), or a value reaches 8192 (`NoValue`).
### hex_grundy
**In plain words:** Gives the Grundy value of each heap size in a hexadecimal game. These games also allow a heap to split in three.
- `rm_cgt_hex_grundy` **Inputs:** `code`: text that starts with `d0.`, where `d0` is one of `0`, `4`, `8` or `c`. Then come 1 to 32 lowercase hexadecimal digits. The last digit is not 0, except that a single `0` is allowed when `d0` is not `0`. `out`: a list to fill. It can be empty.
- **Result:** nothing, but `out` is filled.
- **It fails when:** the code is not valid (`InvalidInput` for `code`), or a value reaches 8192 (`NoValue`).

## Surreal numbers
### birthday
**In plain words:** Tells you on which day a surreal number is made. A small number is made early. Use it to size the list for `sign_expansion`.
- `rm_cgt_birthday` **Inputs:** `x`: a dyadic rational `m / 2^k`, with `m` a 64-bit signed whole number and `k` from 0 to 62.
- **Result:** the birthday, a whole number of days. Zero has birthday 0.
### simplest_between
**In plain words:** Finds the simplest surreal number between two bounds. Use it when you know an open range and want the number that is made first.
- `rm_cgt_simplest_between` **Inputs:** `lo` and `hi`: dyadic rationals, each with a flag that is 0 for no bound. If both exist, `lo` is below `hi`.
- **Result:** the number with the smallest birthday that lies strictly between the bounds. With no bounds, the result is 0.
- **It fails when:** both bounds exist and `lo` is not below `hi` (`InvalidInput` for `hi`). It fails with `NoValue` when the answer does not fit a dyadic rational.
### sign_expansion
**In plain words:** Writes a surreal number as a path of up and down steps from 0. Use it to see the number as a list of signs.
- `rm_cgt_sign_expansion` **Inputs:** `x`: a dyadic rational. `out`: a list of signs to fill. It needs at least `birthday(x)` places.
- **Result:** the count of signs written. The signs are +1 or -1.
- **It fails when:** `out` is too short (`InvalidInput` for `out`). Nothing is written then.
### from_sign_expansion
**In plain words:** Turns a path of up and down steps back into a surreal number. Use it to read a list of signs.
- `rm_cgt_from_sign_expansion` **Inputs:** `signs`: a list of +1 and -1 values. It can have any length. An empty list means 0.
- **Result:** the dyadic rational at the end of the path.
- **It fails when:** an entry is not +1 or -1 (`InvalidInput` for `signs`). It fails with `NoValue` when the result does not fit a dyadic rational.
### canonical_options
**In plain words:** Gives the left and right options that build a surreal number in its simplest form. Use it to see which two numbers make `x`.
- `rm_cgt_canonical_options` **Inputs:** `x`: a dyadic rational.
- **Result:** a pair in `RM-CGT-OPTIONS`. Each side is a number or nothing. Zero has no options. A whole number has only the option toward zero.

## Hackenbush
### blue_red_string_value
**In plain words:** Gives the value of a stalk of blue and red edges. Blue edges help the left player. Red edges help the right player.
- `rm_cgt_blue_red_string_value` **Inputs:** `blue`: a list of true or false values, from the ground up. True is a blue edge. False is a red edge. The list can be empty.
- **Result:** the exact value, a dyadic rational. An empty list gives 0.
- **It fails when:** the value does not fit a dyadic rational (`NoValue`).
### green_tree_value
**In plain words:** Gives the nimber of a green tree. Both players may cut any edge of a green tree. Use it to find who wins.
- `rm_cgt_green_tree_value` **Inputs:** `parent`: a list with one entry for each edge. Vertex 0 is the ground. Entry `i - 1` is the parent of vertex `i`, and it must be below `i`. There are at most 256 edges.
- **Result:** the nimber of the tree. An empty list gives 0.
- **It fails when:** a parent index is not below its vertex, or there are more than 256 edges (`InvalidInput` for `parent`). It fails with `NoValue` when a value does not fit.
### green_graph_value
**In plain words:** Gives the nimber of a green drawing that may have loops and cycles. Use it when the picture is not a tree.
- `rm_cgt_green_graph_value` **Inputs:** `edges`: a list of pairs of vertex labels, from 0 to 256. Label 0 is the ground. There are at most 256 edges.
- **Result:** the nimber of the drawing. An empty list gives 0.
- **It fails when:** there are more than 256 edges or a label is above 256 (`InvalidInput` for `edges`). It fails with `NoValue` on overflow.

## Wythoff's game
### wythoff_pair
**In plain words:** Gives the `k`-th losing position of Wythoff's game. Use it to list all losing positions in order.
- `rm_cgt_wythoff_pair` **Inputs:** `k`: the index of the pair, from 0 to 2^64 - 1. It has no unit.
- **Result:** two heap sizes in tokens, the smaller first, in `RM-CGT-PAIR`. The index 0 gives (0, 0).
- **It fails when:** the larger heap does not fit in 64 bits (`NoValue`).
### is_wythoff_p_position
**In plain words:** Tells you if the player to move loses at Wythoff's game. Use it to check a position.
- `rm_cgt_is_wythoff_p_position` **Inputs:** `a` and `b`: the two heap sizes in tokens, each from 0 to 2^64 - 1. The order does not matter.
- **Result:** true when the player to move loses. The position (0, 0) gives true.
### wythoff_winning_move
**In plain words:** Tells you what heap sizes to leave so that you win at Wythoff's game. A move takes tokens from one heap, or the same number from both.
- `rm_cgt_wythoff_winning_move` **Inputs:** `a` and `b`: the two heap sizes in tokens, each from 0 to 2^64 - 1.
- **Result:** the new heap sizes, in the same order as the input. The result is nothing when the position is already losing.

## Thermographs
### thermograph_of_number
**In plain words:** Builds the thermograph of a surreal number. Use it as a base to build the thermograph of a game.
- `rm_cgt_thermograph_of_number` **Inputs:** `x`: a dyadic rational.
- **Result:** a `RM-CGT-THERMOGRAPH`. A whole number has temperature -1. Another number `m / 2^k` has temperature -1 / 2^k.
- **It fails when:** a coordinate does not fit a dyadic rational, or a wall needs more than 32 points (`NoValue`).
Not in this language: thermograph. The thermograph of a general game is not in the C library. Use `thermograph_of_number` for a number.

## Release notes

- 0.1.1: first COBOL copybooks, example and tests.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
