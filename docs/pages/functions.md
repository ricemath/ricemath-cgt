# ricemath-cgt

**Languages:** [Rust](https://github.com/ricemath/ricemath-cgt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cgt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cgt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cgt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cgt/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-cgt/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cgt/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-cgt/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#vb)

## In plain words

`ricemath-cgt` is a library of exact answers for two-player games with no luck. In these games, two players take turns, and the player who cannot move loses. Think of a pile of coins: each player takes some coins in turn, and the one who takes the last coin wins. The library tells you who wins, which move to play, and what value a position has. It never rounds a result. When the library cannot give an exact answer, it says so and does not guess. Game designers, puzzle makers, students and researchers use it. For example, take three piles of 3, 4 and 5 coins. Call `nim_winning_move` with the list `[3, 4, 5]`. It tells you to reduce the first pile to 1 coin, and then the other player is in a losing position.

## Words to know

- **Game position:** the state of a game at one moment, for example the piles of coins on the table.
- **Heap:** a pile of tokens (coins or stones). Players take tokens from heaps.
- **Normal play:** the player who makes the last move wins.
- **Misere play:** the player who makes the last move loses.
- **P-position:** a position where the player who must move loses, if the other player plays well. P means "previous player wins".
- **Nim:** a game with heaps. A move takes any number of tokens from one heap.
- **Nim sum:** the XOR of the heap sizes. XOR is a bit operation: each bit of the result is 1 when exactly one of the two bits is 1.
- **Nimber:** a whole number that is used as the value of a game position. Nimbers have their own addition (XOR) and their own multiplication.
- **Nim product:** the product of two nimbers under the nimber rules. It is not the usual product.
- **Grundy value:** the nimber that stands for a position. A position with Grundy value 0 is a P-position.
- **Mex:** the smallest whole number (0, 1, 2, ...) that is not in a given list.
- **Subtraction game:** a one-heap game where a move removes a number of tokens from a fixed list.
- **Octal game:** a game with heaps, where a code of octal digits (digits 0 to 7) says which moves are allowed.
- **Period:** the length of a pattern that repeats forever in a list of values.
- **Wythoff's game:** a game with two heaps. A move takes tokens from one heap, or the same number from both heaps.
- **Hackenbush:** a game where players cut edges of a drawing and remove everything that is no longer joined to the ground.
- **Surreal number:** a number that is made from the games of two players. This library uses the finite ones, which are fractions with a power of 2 below the fraction line.
- **Dyadic rational:** a fraction `m / 2^k`, for example 3/8. The library stores such fractions exactly.
- **Birthday:** the day on which a surreal number is made. The number 0 is made on day 0.
- **Sign expansion:** the path of up (+1) and down (-1) steps that leads from 0 to a surreal number.
- **Thermograph:** a picture of how a game changes when the players must move. It has a left wall and a right wall.
- **Mast:** the value of a game where the walls are vertical lines. It is the mean value of the game.
- **Temperature:** the point where the left wall and the right wall meet.

## Exact numbers and errors

Every function gives an exact result. Some functions return an `Error`. There are two kinds:

- `InvalidInput`: an input is wrong. The error names the input.
- `NoValue`: the input is valid, but the exact result does not fit the result type.

## Nimber arithmetic

### nim_product

**In plain words:** Multiplies two nimbers by the nimber rules. Use it when you work with Grundy values and need the nimber product of two values.

**Inputs:** `a` and `b`: nimbers, whole numbers from 0 to 2^64 - 1. They have no unit.

**Result:** the nim product, a whole number from 0 to 2^64 - 1.

**It fails when:** it never fails.

**Method:** It splits each number in two halves and multiplies the halves with the nimber rules.

### nim_square

**In plain words:** Gives the nim product of a nimber with itself. Use it when you need `a` times `a` under the nimber rules.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** the nim square, a whole number from 0 to 2^64 - 1.

**It fails when:** it never fails.

**Method:** It calls the nim product with the same number twice.

### nim_power

**In plain words:** Multiplies a nimber by itself `e` times under the nimber rules. Use it for repeated nimber products.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. `e`: the exponent, a whole number from 0 to 2^64 - 1. Neither has a unit.

**Result:** the nim power. An exponent of 0 gives 1, also when `a` is 0.

**It fails when:** it never fails.

**Method:** It squares and multiplies along the bits of the exponent.

### nim_inverse

**In plain words:** Finds the nimber that gives 1 when you multiply it with `a`. Use it to divide in nimber arithmetic.

**Inputs:** `a`: a nimber from 1 to 2^64 - 1. It has no unit.

**Result:** the nimber `x` with `a` times `x` equal to 1.

**It fails when:** `a` is 0. The error is `InvalidInput` for `a`.

**Method:** It raises `a` to the power 2^64 - 2.

## Nimber fields

### nim_sqrt

**In plain words:** Finds the square root of a nimber. Every nimber has exactly one square root, so you can always ask.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** the nimber whose nim square is `a`.

**It fails when:** it never fails.

**Method:** It raises `a` to the power 2^63, which undoes squaring.

### nim_trace

**In plain words:** Reduces a nimber to a single bit, 0 or 1. Use it when you study the structure of the nimber field.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** 0 or 1, as a whole number.

**It fails when:** it never fails.

**Method:** It adds (XOR) the 64 powers `a`, `a` squared, `a` to the power 4, and so on.

### nim_order

**In plain words:** Tells you how many times you must multiply a nimber by itself to get 1. Use it to learn how large the cycle of a nimber is.

**Inputs:** `a`: a nimber from 1 to 2^64 - 1. It has no unit.

**Result:** the smallest exponent `e` above 0 with `a` to the power `e` equal to 1.

**It fails when:** `a` is 0. The error is `InvalidInput` for `a`.

**Method:** It starts from 2^64 - 1 and removes each prime factor that is not needed.

### nim_discrete_log

**In plain words:** Finds the exponent that turns one nimber into another. Use it when you know `base` and the target `a`, and you want the power.

**Inputs:** `base`: a nimber from 1 to 2^64 - 1. `a`: a nimber from 1 to 2^64 - 1. Neither has a unit.

**Result:** the smallest exponent `e`, 0 or more, with `base` to the power `e` equal to `a`.

**It fails when:** `base` or `a` is 0 (`InvalidInput`), or `a` is not a power of `base` (`NoValue`).

**Method:** It solves the problem in each small prime part of the group order and joins the parts.

### nim_is_primitive

**In plain words:** Tells you if a nimber makes all other non-zero nimbers when you take its powers. Use it to find a good base for `nim_discrete_log`.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** true or false. The number 0 gives false.

**It fails when:** it never fails.

**Method:** It checks that the order of `a` is 2^64 - 1.

### nim_product_128

**In plain words:** Multiplies two large nimbers by the nimber rules. Use it when 64 bits are not enough.

**Inputs:** `a` and `b`: nimbers from 0 to 2^128 - 1. They have no unit.

**Result:** the nim product, a whole number from 0 to 2^128 - 1.

**It fails when:** it never fails.

**Method:** It splits each number in two 64-bit halves and uses the nimber rules on the halves.

### nim_square_128

**In plain words:** Gives the nim square of a large nimber. Use it when 64 bits are not enough.

**Inputs:** `a`: a nimber from 0 to 2^128 - 1. It has no unit.

**Result:** the nim square, a whole number from 0 to 2^128 - 1.

**It fails when:** it never fails.

**Method:** It takes the nim product of the number with itself.

### nim_power_128

**In plain words:** Raises a large nimber to a power. Use it when 64 bits are not enough.

**Inputs:** `a`: a nimber from 0 to 2^128 - 1. `e`: the exponent, from 0 to 2^128 - 1. Neither has a unit.

**Result:** the nim power. An exponent of 0 gives 1.

**It fails when:** it never fails.

**Method:** It squares and multiplies along the bits of the exponent.

### nim_inverse_128

**In plain words:** Finds the inverse of a large nimber. Use it to divide when 64 bits are not enough.

**Inputs:** `a`: a nimber from 1 to 2^128 - 1. It has no unit.

**Result:** the nimber that gives 1 when you multiply it with `a`.

**It fails when:** `a` is 0. The error is `InvalidInput` for `a`.

**Method:** It raises `a` to the power 2^128 - 2.

## Nim positions

### nim_winning_move

**In plain words:** Tells you which heap to reduce, and to what size, so that you win at nim. Use it when it is your turn and the last token wins.

**Inputs:** `heaps`: a list of heap sizes in tokens. Each size is from 0 to 2^64 - 1. The list can have any length.

**Result:** the heap index (from 0) and the new size of that heap, or nothing when you are already in a losing position. The result is not the number of tokens to take.

**It fails when:** it never fails.

**Method:** It computes the nim sum and finds the first heap that can be reduced to cancel it.

### misere_nim_is_p_position

**In plain words:** Tells you if the player to move loses at nim when the last token loses. Use it for the misere rule.

**Inputs:** `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. The list can have any length.

**Result:** true when the player to move loses, and false if not. An empty list gives false.

**It fails when:** it never fails.

**Method:** It uses Bouton's rule: when all heaps hold at most 1 token, an odd count of 1-heaps loses; if not, a nim sum of 0 loses.

### moore_nim_is_p_position

**In plain words:** Tells you if the player to move loses at Moore's nim. In this game, a move can take tokens from up to `k` heaps at once.

**Inputs:** `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. `k`: how many heaps one move may touch, from 1 to 2^32 - 1.

**Result:** true when the player to move loses. An empty list gives true.

**It fails when:** `k` is 0. The error is `InvalidInput` for `k`.

**Method:** It counts the 1-bits in each bit place over all heaps and checks that each count divides by `k + 1`.

### staircase_nim_winning_move

**In plain words:** Tells you which move wins at staircase nim. In this game, coins sit on steps, and a move takes coins from a step to the step below.

**Inputs:** `coins`: a list of coin counts, each from 0 to 2^64 - 1. Entry `i` is on step `i + 1`. The list can have any length.

**Result:** the index of the step and the number of coins to move, or nothing when you are in a losing position.

**It fails when:** it never fails.

**Method:** It computes the nim sum of the coin counts on the odd steps and ignores the even steps.

### lasker_nim_grundy

**In plain words:** Gives the Grundy value of one heap in Lasker's nim. In this game, a move takes tokens from a heap or splits a heap in two.

**Inputs:** `n`: the heap size in tokens, from 0 to 2^64 - 1.

**Result:** the Grundy value. For the size 2^64 - 1 the true value does not fit, and the result is 2^64 - 1.

**It fails when:** it never fails.

**Method:** It uses the size modulo 4: the value is `n` for 1 and 2, `n + 1` for 3, and `n - 1` for 0.

### lasker_nim_is_p_position

**In plain words:** Tells you if the player to move loses at Lasker's nim. Use it to check a whole position.

**Inputs:** `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. The list can have any length.

**Result:** true when the player to move loses. An empty list gives true.

**It fails when:** it never fails.

**Method:** It checks that the nim sum of the Grundy values of the heaps is 0.

## Subtraction and octal games

### subtraction_grundy

**In plain words:** Gives the Grundy value of each heap size in a game where a move removes a number of tokens from a fixed list. Use it to find which heap sizes lose.

**Inputs:** `set`: the allowed numbers of tokens to remove. The list is not empty, its numbers rise in strict order, and each is from 1 to 64. `out`: a list to fill. Entry `n` gets the value for a heap of `n` tokens. It can be empty.

**Result:** nothing, but `out` is filled. Each value is at most the length of `set`.

**It fails when:** `set` is empty, not in strict order, has a repeat, or has a number outside 1 to 64 (`InvalidInput` for `set`). It also fails with `NoValue` when a value does not fit.

**Method:** It computes each value as the mex of the values of the heaps that one move reaches.

### subtraction_period

**In plain words:** Tells you when the Grundy values of a subtraction game start to repeat and how long the repeating part is. Use it to describe all heap sizes at once.

**Inputs:** `set`: the allowed numbers of tokens to remove. The list is not empty, its numbers rise in strict order, and each is from 1 to 64.

**Result:** two whole numbers: where the repeat starts and the length of the repeat, both counted in heap sizes.

**It fails when:** `set` is not valid (`InvalidInput` for `set`). It fails with `NoValue` when the search takes more than 2^24 steps.

**Method:** It follows the sequence in a window of fixed width until a window repeats.

### octal_grundy

**In plain words:** Gives the Grundy value of each heap size in an octal game. Use it when a rule code such as `0.77` describes the game.

**Inputs:** `code`: text that starts with `0.`, then 1 to 32 digits from 0 to 7. The last digit is not 0. `out`: a list to fill. Entry `n` gets the value for a heap of `n` tokens. It can be empty.

**Result:** nothing, but `out` is filled.

**It fails when:** the code has no `0.` start, has a wrong number of digits, has a wrong digit, or ends in 0 (`InvalidInput` for `code`). It fails with `NoValue` when a value reaches 8192.

**Method:** It computes each value as the mex of the values of the positions that the code allows.

### octal_period

**In plain words:** Fills in the Grundy values and tells you when they start to repeat, if the list is long enough to prove it. Use it to find the repeat of an octal game.

**Inputs:** `code`: the same text as for `octal_grundy`. `out`: a list to fill. A longer list gives more proof.

**Result:** the start and the length of the repeat, or nothing when the list is too short to prove a repeat. Nothing does not prove that no repeat exists.

**It fails when:** the code is not valid (`InvalidInput` for `code`), or a value reaches 8192 (`NoValue`).

**Method:** It fills the list and looks for the smallest repeat that the octal periodicity theorem proves.

### hex_grundy

**In plain words:** Gives the Grundy value of each heap size in a hexadecimal game. These games also allow a heap to split in three.

**Inputs:** `code`: text that starts with `d0.`, where `d0` is one of `0`, `4`, `8` or `c`. Then come 1 to 32 lowercase hexadecimal digits. The last digit is not 0, except that a single `0` is allowed when `d0` is not `0`. `out`: a list to fill. It can be empty.

**Result:** nothing, but `out` is filled.

**It fails when:** the code is not valid (`InvalidInput` for `code`), or a value reaches 8192 (`NoValue`).

**Method:** It computes each value as the mex of the values of the positions that the code allows.

## Surreal numbers

### birthday

**In plain words:** Tells you on which day a surreal number is made. A small number is made early. Use it to size the list for `sign_expansion`.

**Inputs:** `x`: a dyadic rational `m / 2^k`, with `m` a 64-bit signed whole number and `k` from 0 to 62.

**Result:** the birthday, a whole number of days. Zero has birthday 0.

**It fails when:** it never fails.

**Method:** An integer has its absolute value as birthday; any other number has the floor of its absolute value, plus 1, plus `k`.

### simplest_between

**In plain words:** Finds the simplest surreal number between two bounds. Use it when you know an open range and want the number that is made first.

**Inputs:** `lo` and `hi`: dyadic rationals, or nothing for no bound. If both exist, `lo` is below `hi`.

**Result:** the number with the smallest birthday that lies strictly between the bounds. With no bounds, the result is 0.

**It fails when:** both bounds exist and `lo` is not below `hi` (`InvalidInput` for `hi`). It fails with `NoValue` when the answer does not fit a dyadic rational.

**Method:** It searches the integers and then the halves, quarters and so on, until a number lies in the range.

### sign_expansion

**In plain words:** Writes a surreal number as a path of up and down steps from 0. Use it to see the number as a list of signs.

**Inputs:** `x`: a dyadic rational. `out`: a list of signs to fill. It needs at least `birthday(x)` places.

**Result:** the count of signs written. The signs are +1 or -1.

**It fails when:** `out` is too short (`InvalidInput` for `out`). Nothing is written then.

**Method:** It walks from 0 to `x` in the tree of surreal numbers and records each step.

### from_sign_expansion

**In plain words:** Turns a path of up and down steps back into a surreal number. Use it to read a list of signs.

**Inputs:** `signs`: a list of +1 and -1 values. It can have any length. An empty list means 0.

**Result:** the dyadic rational at the end of the path.

**It fails when:** an entry is not +1 or -1 (`InvalidInput` for `signs`). It fails with `NoValue` when the result does not fit a dyadic rational.

**Method:** It walks from 0 in the tree of surreal numbers and follows each sign.

### canonical_options

**In plain words:** Gives the left and right options that build a surreal number in its simplest form. Use it to see which two numbers make `x`.

**Inputs:** `x`: a dyadic rational.

**Result:** a pair. Each side is a number or nothing. Zero has no options. A whole number has only the option toward zero.

**It fails when:** it never fails.

**Method:** For `m / 2^k` with `k` at least 1, the options are `x` minus `1 / 2^k` and `x` plus `1 / 2^k`.

## Hackenbush

### blue_red_string_value

**In plain words:** Gives the value of a stalk of blue and red edges. Blue edges help the left player. Red edges help the right player.

**Inputs:** `blue`: a list of true or false values, from the ground up. True is a blue edge. False is a red edge. The list can be empty.

**Result:** the exact value, a dyadic rational. An empty list gives 0.

**It fails when:** the value does not fit a dyadic rational (`NoValue`).

**Method:** It uses Berlekamp's rule: the first run of one colour counts whole, and each later edge counts half as much as the one before.

### green_tree_value

**In plain words:** Gives the nimber of a green tree. Both players may cut any edge of a green tree. Use it to find who wins.

**Inputs:** `parent`: a list with one entry for each edge. Vertex 0 is the ground. Entry `i - 1` is the parent of vertex `i`, and it must be below `i`. There are at most 256 edges.

**Result:** the nimber of the tree. An empty list gives 0.

**It fails when:** a parent index is not below its vertex, or there are more than 256 edges (`InvalidInput` for `parent`). It fails with `NoValue` when a value does not fit.

**Method:** It uses the colon principle: the value of a vertex is the nim sum of the values of its children, each plus 1.

### green_graph_value

**In plain words:** Gives the nimber of a green drawing that may have loops and cycles. Use it when the picture is not a tree.

**Inputs:** `edges`: a list of pairs of vertex labels, from 0 to 256. Label 0 is the ground. There are at most 256 edges.

**Result:** the nimber of the drawing. An empty list gives 0.

**It fails when:** there are more than 256 edges or a label is above 256 (`InvalidInput` for `edges`). It fails with `NoValue` on overflow.

**Method:** It finds the bridges of the drawing, fuses the other parts, and uses the colon principle.

## Wythoff's game

### wythoff_pair

**In plain words:** Gives the `k`-th losing position of Wythoff's game. Use it to list all losing positions in order.

**Inputs:** `k`: the index of the pair, from 0 to 2^64 - 1. It has no unit.

**Result:** two heap sizes in tokens, the smaller first. The index 0 gives (0, 0).

**It fails when:** the larger heap does not fit in 64 bits (`NoValue`).

**Method:** The smaller heap is `k` times the golden ratio, rounded down. The larger heap is the smaller one plus `k`.

### is_wythoff_p_position

**In plain words:** Tells you if the player to move loses at Wythoff's game. Use it to check a position.

**Inputs:** `a` and `b`: the two heap sizes in tokens, each from 0 to 2^64 - 1. The order does not matter.

**Result:** true when the player to move loses. The position (0, 0) gives true.

**It fails when:** it never fails.

**Method:** It checks if the pair is one of the pairs from `wythoff_pair`.

### wythoff_winning_move

**In plain words:** Tells you what heap sizes to leave so that you win at Wythoff's game. A move takes tokens from one heap, or the same number from both.

**Inputs:** `a` and `b`: the two heap sizes in tokens, each from 0 to 2^64 - 1.

**Result:** the new heap sizes, in the same order as the input. The result is nothing when the position is already losing.

**It fails when:** it never fails.

**Method:** It finds a losing position that one move can reach, and it keeps the most tokens.

## Thermographs

### thermograph_of_number

**In plain words:** Builds the thermograph of a surreal number. Use it as a base to build the thermograph of a game.

**Inputs:** `x`: a dyadic rational.

**Result:** a `Thermograph`. A whole number has temperature -1. Another number `m / 2^k` has temperature -1 / 2^k.

**It fails when:** a coordinate does not fit a dyadic rational, or a wall needs more than 32 points (`NoValue`).

**Method:** It builds two vertical walls at the value of the number.

### thermograph

**In plain words:** Builds the thermograph of a game from the thermographs of its left and right options. Use it to find the mean value and the temperature of a game.

**Inputs:** `left` and `right`: lists of thermographs. Neither list is empty.

**Result:** a `Thermograph` with a mast and a temperature.

**It fails when:** a list is empty (`InvalidInput` for `left`, then `right`). It fails with `NoValue` when the game hides a number (for example `{-5 | 5}`), a wall needs more than 32 points, or a value does not fit.

**Method:** It takes the best left walls and the best right walls of the options and follows them until they meet.

### Thermograph.mast

**In plain words:** Gives the mean value of a game. Use it to see how much a game is worth on average.

**Inputs:** a `Thermograph`.

**Result:** the value of the mast, a dyadic rational. It is not a temperature.

**It fails when:** it never fails.

**Method:** It reads the value that is stored in the thermograph.

### Thermograph.temperature

**In plain words:** Gives the temperature of a game. This is the point where the two walls meet.

**Inputs:** a `Thermograph`.

**Result:** the temperature, a dyadic rational. It can be negative.

**It fails when:** it never fails.

**Method:** It reads the value that is stored in the thermograph.

### Thermograph.left_wall

**In plain words:** Gives the points of the left wall. Use it to draw the thermograph.

**Inputs:** a `Thermograph`.

**Result:** a list of pairs (temperature, value). There are at most 32 pairs.

**It fails when:** it never fails.

**Method:** It reads the points that are stored in the thermograph.

### Thermograph.right_wall

**In plain words:** Gives the points of the right wall. Use it to draw the thermograph.

**Inputs:** a `Thermograph`.

**Result:** a list of pairs (temperature, value). There are at most 32 pairs.

**It fails when:** it never fails.

**Method:** It reads the points that are stored in the thermograph.

## Exact fractions

### Dyadic::new

**In plain words:** Makes an exact fraction `m / 2^k`. Use it to give a number to the surreal and thermograph functions.

**Inputs:** `num`: the top of the fraction, a 64-bit signed whole number. `exp`: the power of 2 below the line, from 0 to 62.

**Result:** the fraction in lowest terms.

**It fails when:** the power is still above 62 after the fraction is reduced (`InvalidInput` for `exp`).

**Method:** It removes common factors of 2 until the top is odd or the power is 0.

### Dyadic::from_int

**In plain words:** Makes an exact fraction from a whole number. Use it when you have an integer and a function wants a fraction.

**Inputs:** `n`: a 64-bit signed whole number.

**Result:** the fraction `n / 1`.

**It fails when:** it never fails.

**Method:** It stores `n` with the power 0.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
