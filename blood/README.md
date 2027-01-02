# ricemath-cgt, for Blood

**Languages:** [Rust](https://github.com/ricemath/ricemath-cgt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cgt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cgt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cgt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cgt/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cgt/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cgt/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cgt/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cgt/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cgt/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cgt/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cgt/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cgt/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cgt/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cgt/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cgt/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cgt/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-cgt/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-cgt/blob/main/blood/README.md)

**Blood itself is pre-alpha, changes often and is not for production use. This package is tested with Blood 0.0.25 only.**

This library does exact calculations for combinatorial games: nimber arithmetic, winning moves in nim and Wythoff's game, Grundy values, surreal numbers, thermographs of numbers and Hackenbush. It is written in Blood only: it calls no C library and no Rust library. The source is in the [blood folder](https://github.com/ricemath/ricemath-cgt/tree/main/blood/cgt).

## Install

You need Blood 0.0.25. Blood has no package registry. Add the package from the Git repository with `blood pkg add`, in the folder of your own package:

```sh
blood pkg add github:ricemath/ricemath-cgt@COMMIT --path blood/cgt
```

Replace `COMMIT` with the full 40-character commit hash, or with a tag that the repository has. `--path blood/cgt` picks the folder of the package. The package name is `ricemath_cgt`. Then run `blood pkg lock`. Your `package.blood` then has a `Dep` for `ricemath_cgt`, and your code calls `ricemath_cgt.nim_product(5, 6)`. Read `blood guide packages` for the details of the commands.

## Example

This program is `blood/example/example.blood`. It is one more member of the Blood workspace of the library.

<!-- code of blood/example/example.blood -->
```blood
namespace example

fn line(text: str) needs { std.sys.Stdio } fails { std.sys.IoError } {
    std.sys.Stdio.write_out(std.bytes.of_str("${text}\n"))?
}

pub fn main() fails { std.sys.IoError } {
    provide { std.sys.Host } {
        let product = ricemath_cgt.nim_product(5, 6)
        line("nim product of 5 and 6: ${product}")?
        let heaps: Vec<u64> = Vec.new()
        heaps.push(3)
        heaps.push(4)
        heaps.push(5)
        match ricemath_cgt.nim_winning_move(heaps) {
            .Some(m) => line("winning move: heap ${m.0} to size ${m.1}")?,
            .None => line("no winning move")?,
        }
        match try ricemath_cgt.nim_inverse(0) {
            .Ok(v) => line("inverse: ${v}")?,
            .Err(e) => line("error: ${ricemath_cgt.Error.display(e)}")?,
        }
    }
}
```

Its output:

<!-- expected output of blood/example/example.blood -->
```text
nim product of 5 and 6: 8
winning move: heap 0 to size 1
error: invalid input a: the nimber 0 has no inverse
```

## Numbers, lists and text

- A whole number from 0 to 2^64 - 1 is `u64`. A number from 0 to 2^32 - 1 is `u32`.
- A list of heap sizes is `[u64]`. A result that is a list is a `Vec`.
- A function that can fail says `fails { Error }` in its signature. A result that may be absent is an `Option`.
- A dyadic rational is `Dyadic`, made with `Dyadic.new` or `dyadic`: the value is `num / 2^exp`. `dyadic_text` shows it as text.
- Heap and list indices in results start at 0.

## How to read an error

A function that can fail has `fails { Error }` in its signature. Call it with `try` (to get a `Result`) or with `?` (to pass the error on). The program does not stop. `Error` has two kinds:

- `InvalidInput`: an input is wrong. It holds the `name` of the input and the `reason`.
- `NoValue`: the input is valid, but the exact result does not fit the result type. It holds the `reason`.

`ricemath_cgt.Error.display(e)` gives the text of an error, for example `invalid input a: the nimber 0 has no inverse`. Do not use a result when the call failed.

## Functions

The name of each function is the name below, in the package `ricemath_cgt`. Each entry gives the Blood signature, the inputs in order, and the result. Numbers have no unit unless the text says tokens or coins. A function with "It fails when: it never fails" never fails.

## Nimber arithmetic

### nim_product

Blood: `pub fn nim_product(a: u64, b: u64) -> u64`

**In plain words:** Multiplies two nimbers by the nimber rules. Use it when you work with Grundy values and need the nimber product of two values.

**Inputs:** `a` and `b`: nimbers, whole numbers from 0 to 2^64 - 1. They have no unit.

**Result:** the nim product, a whole number from 0 to 2^64 - 1.

**It fails when:** it never fails.

### nim_square

Blood: `pub fn nim_square(a: u64) -> u64`

**In plain words:** Gives the nim product of a nimber with itself. Use it when you need `a` times `a` under the nimber rules.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** the nim square, a whole number from 0 to 2^64 - 1.

**It fails when:** it never fails.

### nim_power

Blood: `pub fn nim_power(a: u64, e: u64) -> u64`

**In plain words:** Multiplies a nimber by itself `e` times under the nimber rules. Use it for repeated nimber products.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. `e`: the exponent, a whole number from 0 to 2^64 - 1. Neither has a unit.

**Result:** the nim power. An exponent of 0 gives 1, also when `a` is 0.

**It fails when:** it never fails.

### nim_inverse

Blood: `pub fn nim_inverse(a: u64) -> u64 fails { Error }`

**In plain words:** Finds the nimber that gives 1 when you multiply it with `a`. Use it to divide in nimber arithmetic.

**Inputs:** `a`: a nimber from 1 to 2^64 - 1. It has no unit.

**Result:** the nimber `x` with `a` times `x` equal to 1.

**It fails when:** `a` is 0. The error is `InvalidInput` for `a`.


## Nimber fields

### nim_sqrt

Blood: `pub fn nim_sqrt(a: u64) -> u64`

**In plain words:** Finds the square root of a nimber. Every nimber has exactly one square root, so you can always ask.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** the nimber whose nim square is `a`.

**It fails when:** it never fails.

### nim_trace

Blood: `pub fn nim_trace(a: u64) -> u64`

**In plain words:** Reduces a nimber to a single bit, 0 or 1. Use it when you study the structure of the nimber field.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** 0 or 1, as a whole number.

**It fails when:** it never fails.

### nim_order

Blood: `pub fn nim_order(a: u64) -> u64 fails { Error }`

**In plain words:** Tells you how many times you must multiply a nimber by itself to get 1. Use it to learn how large the cycle of a nimber is.

**Inputs:** `a`: a nimber from 1 to 2^64 - 1. It has no unit.

**Result:** the smallest exponent `e` above 0 with `a` to the power `e` equal to 1.

**It fails when:** `a` is 0. The error is `InvalidInput` for `a`.

### nim_discrete_log

Blood: `pub fn nim_discrete_log(base: u64, a: u64) -> u64 fails { Error }`

**In plain words:** Finds the exponent that turns one nimber into another. Use it when you know `base` and the target `a`, and you want the power.

**Inputs:** `base`: a nimber from 1 to 2^64 - 1. `a`: a nimber from 1 to 2^64 - 1. Neither has a unit.

**Result:** the smallest exponent `e`, 0 or more, with `base` to the power `e` equal to `a`.

**It fails when:** `base` or `a` is 0 (`InvalidInput`), or `a` is not a power of `base` (`NoValue`).

### nim_is_primitive

Blood: `pub fn nim_is_primitive(a: u64) -> bool`

**In plain words:** Tells you if a nimber makes all other non-zero nimbers when you take its powers. Use it to find a good base for `nim_discrete_log`.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** true or false. The number 0 gives false.

**It fails when:** it never fails.

### nim_product_128

Blood: `pub fn nim_product_128(a: (u64, u64), b: (u64, u64)) -> (u64, u64)`

**In plain words:** Multiplies two large nimbers by the nimber rules. Use it when 64 bits are not enough.

**Inputs:** `a` and `b`: nimbers from 0 to 2^128 - 1. They have no unit.

**Result:** the nim product, a whole number from 0 to 2^128 - 1.

**It fails when:** it never fails.

### nim_square_128

Blood: `pub fn nim_square_128(a: (u64, u64)) -> (u64, u64)`

**In plain words:** Gives the nim square of a large nimber. Use it when 64 bits are not enough.

**Inputs:** `a`: a nimber from 0 to 2^128 - 1. It has no unit.

**Result:** the nim square, a whole number from 0 to 2^128 - 1.

**It fails when:** it never fails.

### nim_power_128

Blood: `pub fn nim_power_128(a: (u64, u64), e: (u64, u64)) -> (u64, u64)`

**In plain words:** Raises a large nimber to a power. Use it when 64 bits are not enough.

**Inputs:** `a`: a nimber from 0 to 2^128 - 1. `e`: the exponent, from 0 to 2^128 - 1. Neither has a unit.

**Result:** the nim power. An exponent of 0 gives 1.

**It fails when:** it never fails.

### nim_inverse_128

Blood: `pub fn nim_inverse_128(a: (u64, u64)) -> (u64, u64) fails { Error }`

**In plain words:** Finds the inverse of a large nimber. Use it to divide when 64 bits are not enough.

**Inputs:** `a`: a nimber from 1 to 2^128 - 1. It has no unit.

**Result:** the nimber that gives 1 when you multiply it with `a`.

**It fails when:** `a` is 0. The error is `InvalidInput` for `a`.


## Nim positions

### nim_winning_move

Blood: `pub fn nim_winning_move(heaps: [u64]) -> Option<(u64, u64)>`

**In plain words:** Tells you which heap to reduce, and to what size, so that you win at nim. Use it when it is your turn and the last token wins.

**Inputs:** `heaps`: a list of heap sizes in tokens. Each size is from 0 to 2^64 - 1. The list can have any length.

**Result:** the heap index (from 0) and the new size of that heap, or nothing when you are already in a losing position. The result is not the number of tokens to take.

**It fails when:** it never fails.

### misere_nim_is_p_position

Blood: `pub fn misere_nim_is_p_position(heaps: [u64]) -> bool`

**In plain words:** Tells you if the player to move loses at nim when the last token loses. Use it for the misere rule.

**Inputs:** `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. The list can have any length.

**Result:** true when the player to move loses, and false if not. An empty list gives false.

**It fails when:** it never fails.

### moore_nim_is_p_position

Blood: `pub fn moore_nim_is_p_position(heaps: [u64], k: u32) -> bool fails { Error }`

**In plain words:** Tells you if the player to move loses at Moore's nim. In this game, a move can take tokens from up to `k` heaps at once.

**Inputs:** `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. `k`: how many heaps one move may touch, from 1 to 2^32 - 1.

**Result:** true when the player to move loses. An empty list gives true.

**It fails when:** `k` is 0. The error is `InvalidInput` for `k`.

### staircase_nim_winning_move

Blood: `pub fn staircase_nim_winning_move(coins: [u64]) -> Option<(u64, u64)>`

**In plain words:** Tells you which move wins at staircase nim. In this game, coins sit on steps, and a move takes coins from a step to the step below.

**Inputs:** `coins`: a list of coin counts, each from 0 to 2^64 - 1. Entry `i` is on step `i + 1`. The list can have any length.

**Result:** the index of the step and the number of coins to move, or nothing when you are in a losing position.

**It fails when:** it never fails.

### lasker_nim_grundy

Blood: `pub fn lasker_nim_grundy(n: u64) -> u64`

**In plain words:** Gives the Grundy value of one heap in Lasker's nim. In this game, a move takes tokens from a heap or splits a heap in two.

**Inputs:** `n`: the heap size in tokens, from 0 to 2^64 - 1.

**Result:** the Grundy value. For the size 2^64 - 1 the true value does not fit, and the result is 2^64 - 1.

**It fails when:** it never fails.

### lasker_nim_is_p_position

Blood: `pub fn lasker_nim_is_p_position(heaps: [u64]) -> bool`

**In plain words:** Tells you if the player to move loses at Lasker's nim. Use it to check a whole position.

**Inputs:** `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. The list can have any length.

**Result:** true when the player to move loses. An empty list gives true.

**It fails when:** it never fails.


## Subtraction and octal games

### subtraction_grundy

Blood: `pub fn subtraction_grundy(set: [u32], mut out: [u32]) -> () fails { Error }`

**In plain words:** Gives the Grundy value of each heap size in a game where a move removes a number of tokens from a fixed list. Use it to find which heap sizes lose.

**Inputs:** `set`: the allowed numbers of tokens to remove. The list is not empty, its numbers rise in strict order, and each is from 1 to 64. `out`: a list to fill. Entry `n` gets the value for a heap of `n` tokens. It can be empty.

**Result:** nothing, but `out` is filled. Each value is at most the length of `set`.

**It fails when:** `set` is empty, not in strict order, has a repeat, or has a number outside 1 to 64 (`InvalidInput` for `set`). It also fails with `NoValue` when a value does not fit.

### subtraction_period

Blood: `pub fn subtraction_period(set: [u32]) -> (u64, u64) fails { Error }`

**In plain words:** Tells you when the Grundy values of a subtraction game start to repeat and how long the repeating part is. Use it to describe all heap sizes at once.

**Inputs:** `set`: the allowed numbers of tokens to remove. The list is not empty, its numbers rise in strict order, and each is from 1 to 64.

**Result:** two whole numbers: where the repeat starts and the length of the repeat, both counted in heap sizes.

**It fails when:** `set` is not valid (`InvalidInput` for `set`). It fails with `NoValue` when the search takes more than 2^24 steps.

### octal_grundy

Blood: `pub fn octal_grundy(code: str, mut out: [u32]) -> () fails { Error }`

**In plain words:** Gives the Grundy value of each heap size in an octal game. Use it when a rule code such as `0.77` describes the game.

**Inputs:** `code`: text that starts with `0.`, then 1 to 32 digits from 0 to 7. The last digit is not 0. `out`: a list to fill. Entry `n` gets the value for a heap of `n` tokens. It can be empty.

**Result:** nothing, but `out` is filled.

**It fails when:** the code has no `0.` start, has a wrong number of digits, has a wrong digit, or ends in 0 (`InvalidInput` for `code`). It fails with `NoValue` when a value reaches 8192.

### octal_period

Blood: `pub fn octal_period(code: str, mut out: [u32]) -> Option<(u64, u64)> fails { Error }`

**In plain words:** Fills in the Grundy values and tells you when they start to repeat, if the list is long enough to prove it. Use it to find the repeat of an octal game.

**Inputs:** `code`: the same text as for `octal_grundy`. `out`: a list to fill. A longer list gives more proof.

**Result:** the start and the length of the repeat, or nothing when the list is too short to prove a repeat. Nothing does not prove that no repeat exists.

**It fails when:** the code is not valid (`InvalidInput` for `code`), or a value reaches 8192 (`NoValue`).

### hex_grundy

Blood: `pub fn hex_grundy(code: str, mut out: [u32]) -> () fails { Error }`

**In plain words:** Gives the Grundy value of each heap size in a hexadecimal game. These games also allow a heap to split in three.

**Inputs:** `code`: text that starts with `d0.`, where `d0` is one of `0`, `4`, `8` or `c`. Then come 1 to 32 lowercase hexadecimal digits. The last digit is not 0, except that a single `0` is allowed when `d0` is not `0`. `out`: a list to fill. It can be empty.

**Result:** nothing, but `out` is filled.

**It fails when:** the code is not valid (`InvalidInput` for `code`), or a value reaches 8192 (`NoValue`).


## Surreal numbers

### birthday

Blood: `pub fn birthday(x: Dyadic) -> u64`

**In plain words:** Tells you on which day a surreal number is made. A small number is made early. Use it to size the list for `sign_expansion`.

**Inputs:** `x`: a dyadic rational `m / 2^k`, with `m` a 64-bit signed whole number and `k` from 0 to 62.

**Result:** the birthday, a whole number of days. Zero has birthday 0.

**It fails when:** it never fails.

### simplest_between

Blood: `pub fn simplest_between(lo: Option<Dyadic>, hi: Option<Dyadic>) -> Dyadic fails { Error }`

**In plain words:** Finds the simplest surreal number between two bounds. Use it when you know an open range and want the number that is made first.

**Inputs:** `lo` and `hi`: dyadic rationals, or nothing for no bound. If both exist, `lo` is below `hi`.

**Result:** the number with the smallest birthday that lies strictly between the bounds. With no bounds, the result is 0.

**It fails when:** both bounds exist and `lo` is not below `hi` (`InvalidInput` for `hi`). It fails with `NoValue` when the answer does not fit a dyadic rational.

### sign_expansion

Blood: `pub fn sign_expansion(x: Dyadic, mut out: [i8]) -> u64 fails { Error }`

**In plain words:** Writes a surreal number as a path of up and down steps from 0. Use it to see the number as a list of signs.

**Inputs:** `x`: a dyadic rational. `out`: a list of signs to fill. It needs at least `birthday(x)` places.

**Result:** the count of signs written. The signs are +1 or -1.

**It fails when:** `out` is too short (`InvalidInput` for `out`). Nothing is written then.

### from_sign_expansion

Blood: `pub fn from_sign_expansion(signs: [i8]) -> Dyadic fails { Error }`

**In plain words:** Turns a path of up and down steps back into a surreal number. Use it to read a list of signs.

**Inputs:** `signs`: a list of +1 and -1 values. It can have any length. An empty list means 0.

**Result:** the dyadic rational at the end of the path.

**It fails when:** an entry is not +1 or -1 (`InvalidInput` for `signs`). It fails with `NoValue` when the result does not fit a dyadic rational.

### canonical_options

Blood: `pub fn canonical_options(x: Dyadic) -> (Option<Dyadic>, Option<Dyadic>)`

**In plain words:** Gives the left and right options that build a surreal number in its simplest form. Use it to see which two numbers make `x`.

**Inputs:** `x`: a dyadic rational.

**Result:** a pair. Each side is a number or nothing. Zero has no options. A whole number has only the option toward zero.

**It fails when:** it never fails.


## Hackenbush

### blue_red_string_value

Blood: `pub fn blue_red_string_value(blue: [bool]) -> Dyadic fails { Error }`

**In plain words:** Gives the value of a stalk of blue and red edges. Blue edges help the left player. Red edges help the right player.

**Inputs:** `blue`: a list of true or false values, from the ground up. True is a blue edge. False is a red edge. The list can be empty.

**Result:** the exact value, a dyadic rational. An empty list gives 0.

**It fails when:** the value does not fit a dyadic rational (`NoValue`).

### green_tree_value

Blood: `pub fn green_tree_value(parent: [u32]) -> u64 fails { Error }`

**In plain words:** Gives the nimber of a green tree. Both players may cut any edge of a green tree. Use it to find who wins.

**Inputs:** `parent`: a list with one entry for each edge. Vertex 0 is the ground. Entry `i - 1` is the parent of vertex `i`, and it must be below `i`. There are at most 256 edges.

**Result:** the nimber of the tree. An empty list gives 0.

**It fails when:** a parent index is not below its vertex, or there are more than 256 edges (`InvalidInput` for `parent`). It fails with `NoValue` when a value does not fit.

### green_graph_value

Blood: `pub fn green_graph_value(edges: [(u32, u32)]) -> u64 fails { Error }`

**In plain words:** Gives the nimber of a green drawing that may have loops and cycles. Use it when the picture is not a tree.

**Inputs:** `edges`: a list of pairs of vertex labels, from 0 to 256. Label 0 is the ground. There are at most 256 edges.

**Result:** the nimber of the drawing. An empty list gives 0.

**It fails when:** there are more than 256 edges or a label is above 256 (`InvalidInput` for `edges`). It fails with `NoValue` on overflow.


## Wythoff's game

### wythoff_pair

Blood: `pub fn wythoff_pair(k: u64) -> (u64, u64) fails { Error }`

**In plain words:** Gives the `k`-th losing position of Wythoff's game. Use it to list all losing positions in order.

**Inputs:** `k`: the index of the pair, from 0 to 2^64 - 1. It has no unit.

**Result:** two heap sizes in tokens, the smaller first. The index 0 gives (0, 0).

**It fails when:** the larger heap does not fit in 64 bits (`NoValue`).

### is_wythoff_p_position

Blood: `pub fn is_wythoff_p_position(a: u64, b: u64) -> bool`

**In plain words:** Tells you if the player to move loses at Wythoff's game. Use it to check a position.

**Inputs:** `a` and `b`: the two heap sizes in tokens, each from 0 to 2^64 - 1. The order does not matter.

**Result:** true when the player to move loses. The position (0, 0) gives true.

**It fails when:** it never fails.

### wythoff_winning_move

Blood: `pub fn wythoff_winning_move(a: u64, b: u64) -> Option<(u64, u64)>`

**In plain words:** Tells you what heap sizes to leave so that you win at Wythoff's game. A move takes tokens from one heap, or the same number from both.

**Inputs:** `a` and `b`: the two heap sizes in tokens, each from 0 to 2^64 - 1.

**Result:** the new heap sizes, in the same order as the input. The result is nothing when the position is already losing.

**It fails when:** it never fails.


## Thermographs

### thermograph_of_number

Blood: `pub fn thermograph_of_number(x: Dyadic) -> Thermograph fails { Error }`

**In plain words:** Builds the thermograph of a surreal number. Use it as a base to build the thermograph of a game.

**Inputs:** `x`: a dyadic rational.

**Result:** a `Thermograph`. A whole number has temperature -1. Another number `m / 2^k` has temperature -1 / 2^k.

**It fails when:** a coordinate does not fit a dyadic rational, or a wall needs more than 32 points (`NoValue`).

### thermograph

Blood: `pub fn thermograph(left: [Thermograph], right: [Thermograph]) -> Thermograph fails { Error }`

**In plain words:** Builds the thermograph of a game from the thermographs of its left and right options. Use it to find the mean value and the temperature of a game.

**Inputs:** `left` and `right`: lists of thermographs. Neither list is empty.

**Result:** a `Thermograph` with a mast and a temperature.

**It fails when:** a list is empty (`InvalidInput` for `left`, then `right`). It fails with `NoValue` when the game hides a number (for example `{-5 | 5}`), a wall needs more than 32 points, or a value does not fit.

### Thermograph.mast

Blood: `pub fn mast(g: Thermograph) -> Dyadic`

**In plain words:** Gives the mean value of a game. Use it to see how much a game is worth on average.

**Inputs:** a `Thermograph`.

**Result:** the value of the mast, a dyadic rational. It is not a temperature.

**It fails when:** it never fails.

### Thermograph.temperature

Blood: `pub fn temperature(g: Thermograph) -> Dyadic`

**In plain words:** Gives the temperature of a game. This is the point where the two walls meet.

**Inputs:** a `Thermograph`.

**Result:** the temperature, a dyadic rational. It can be negative.

**It fails when:** it never fails.

### Thermograph.left_wall

Blood: `pub fn left_wall(g: Thermograph) -> Vec<(Dyadic, Dyadic)>`

**In plain words:** Gives the points of the left wall. Use it to draw the thermograph.

**Inputs:** a `Thermograph`.

**Result:** a list of pairs (temperature, value). There are at most 32 pairs.

**It fails when:** it never fails.

### Thermograph.right_wall

Blood: `pub fn right_wall(g: Thermograph) -> Vec<(Dyadic, Dyadic)>`

**In plain words:** Gives the points of the right wall. Use it to draw the thermograph.

**Inputs:** a `Thermograph`.

**Result:** a list of pairs (temperature, value). There are at most 32 pairs.

**It fails when:** it never fails.


## Exact fractions

### Dyadic::new

Blood: `pub fn Dyadic.new(num: i64, exp: u32) -> Dyadic fails { Error }`

**In plain words:** Makes an exact fraction `m / 2^k`. Use it to give a number to the surreal and thermograph functions.

**Inputs:** `num`: the top of the fraction, a 64-bit signed whole number. `exp`: the power of 2 below the line, from 0 to 62.

**Result:** the fraction in lowest terms.

**It fails when:** the power is still above 62 after the fraction is reduced (`InvalidInput` for `exp`).

### Dyadic::from_int

Blood: `pub fn Dyadic.from_int(n: i64) -> Dyadic`

**In plain words:** Makes an exact fraction from a whole number. Use it when you have an integer and a function wants a fraction.

**Inputs:** `n`: a 64-bit signed whole number.

**Result:** the fraction `n / 1`.

**It fails when:** it never fails.

Not in this language: the number forms with the endings `_ratio`, `_i64`, `_u` and `_propagate`. They need the shared number types as a Blood package. Every other public function of the Rust library is in this package.

## Release notes

- 0.1.2: first Blood package, with a user page and an example that the gate builds and runs.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
