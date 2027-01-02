# ricemath-cgt for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-cgt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cgt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cgt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cgt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cgt/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cgt/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cgt/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cgt/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cgt/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cgt/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cgt/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cgt/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cgt/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cgt/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cgt/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cgt/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cgt/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-cgt/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-cgt/blob/main/blood/README.md)

`ricemath-cgt` gives exact answers for two-player games with no luck.
It covers nimbers, heap games, surreal numbers, Hackenbush and Wythoff's game.
Call static methods of `RiceMath\Cgt\Cgt`. The package uses the FFI extension of PHP
and the C library of this project. No other PHP package is needed.

## Install

Use PHP 8.2 or later (tested on PHP 8.2 to 8.5) with the `ffi` extension.
The package is not on Packagist yet. Until then, build it from the source in three steps.

1. Copy the `php/` folder of this repository to your project, for example to `libs/ricemath-cgt/php`.
2. Build the C library in a copy of this repository:

```sh
cargo build --release -p ricemath-cgt-capi
```

   This makes `target/release/libricemath_cgt_capi.so` (`.dylib` on macOS, `ricemath_cgt_capi.dll`
   on Windows). Copy the file to `php/lib/` in your copy, or set `RICEMATH_CGT_LIB` (see below).
3. Add a Composer path repository to the `composer.json` of your project, then run `composer update`:

```json
{
    "repositories": [{"type": "path", "url": "libs/ricemath-cgt/php"}],
    "require": {"ricemath/cgt": "*@dev"}
}
```

Without Composer, load the classes with your own autoloader for the namespace `RiceMath\Cgt` and the folder `php/src/`.

The loader tries these places in order: the file in the environment variable `RICEMATH_CGT_LIB`,
then `php/lib/` (next to `src/`), then the system search of the operating system. A failed place falls
through to the next one. When all fail, the exception `CgtException` (kind `LOAD_FAILED`) names each
place that was tried.

### FFI settings

PHP allows FFI in the command line without a setting. In a web server (PHP-FPM or Apache), the
default value of `ffi.enable` is `preload`: FFI works only in a preloaded script, and it does not
work in a normal request. You have two choices:

- Set `ffi.enable=1` in `php.ini`. This lets every script of that PHP use FFI.
- Keep `ffi.enable=preload`, and load the package in a preload script (`opcache.preload`). The
  preload script calls `FFI::load` or loads the classes; this keeps FFI off for other scripts.

Check the setting with `php -i | grep ffi.enable`.

## Example

Save this complete program as `example.php` in your project:

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\Cgt\Cgt;
use RiceMath\Cgt\CgtException;

$move = Cgt::nimWinningMove([3, 4, 5]);
echo "heap {$move->heap}: {$move->size}\n";
try {
    Cgt::nimInverse(0);
} catch (CgtException $error) {
    echo $error->kind->name, ' ', $error->field, ': ', $error->reason, "\n";
}
```

Run it with:

```sh
RICEMATH_CGT_LIB=/absolute/path/to/libricemath_cgt_capi.so php -d ffi.enable=1 example.php
```

The output is:

```text
heap 0: 1
INVALID_INPUT a: the nimber 0 has no inverse
```

Reduce heap 0 to one token. `found` is false when no winning move exists.

## Numbers, lists and errors

PHP has signed 64-bit integers. An unsigned 64-bit value is a PHP `int` with the same bits.
A value above 2^63 - 1 shows as a negative number. Use `sprintf('%u', $x)` to print it as unsigned text.
`U128(lo, hi)` stores two unsigned halves. `Dyadic(num, exp)` holds the exact fraction
`num / 2^exp`. The numerator is signed. The exponent is a power, not a number of decimal places.
Use `new Dyadic(5)` for the integer 5.

Slices are PHP lists (arrays of `int`). Grundy methods take the length that you want and return a list
with that many values, from position 0. `signExpansion` returns the list of signs. Lengths count
elements; heap sizes count tokens; indices start at zero.
Pass `null` for an absent bound of `simplestBetween`.
Results are `readonly` objects. `Pair`, `NimMove` and `Period` have a `found` flag.
`Options` has `hasLeft` and `hasRight` flags. Ignore a field when its flag is false.
`Period` also has `values`, the Grundy values that `octalPeriod` computed.
The walls of a `Thermograph` are lists of `Point(temperature, value)` objects.

This library has no result with a standard deviation: every answer is exact, so there is no note
about uncertainty. It has no `float` calls, and no `bulk` or `batch` calls.

A rejected call throws `CgtException`. A call returns no status code. Read these fields:

- `kind`: an `ErrorKind` value: `INVALID_INPUT`, `NO_VALUE`, `NULL_POINTER`, `PANIC`, `UNKNOWN_ERROR`
  (or `LOAD_FAILED` when the C library cannot be loaded).
- `field` and `reason`: the name of the input that is wrong, and the text of the reason.
- `status`: the encoded C status. It is also `getCode()`.
- `set` says which detail fields are valid: bit 1: `expected`, bit 2: `found`, bit 4: `index`,
  bit 8: `expectedValue`, bit 16: `foundValue`.

A game code with a NUL byte raises `InvalidArgumentException`. The package makes no PHP warning,
notice or deprecation message on PHP 8.2 to 8.5 with `error_reporting(E_ALL)`.
Calls keep no shared state, so they are safe from more than one request.

## Functions

All operations have the same units and mathematical limits as below.
The PHP call signature follows each heading. There are no C f32/f64 exports and no C callbacks in
this release. No header function is excluded.

| Function | Inputs and units | Result and unit |
|---|---|---|
| `nimProduct` | `a` and `b`: nimbers, whole numbers from 0 to 2^64 - 1. They have no unit. | the nim product, a whole number from 0 to 2^64 - 1. |
| `nimSquare` | `a`: a nimber from 0 to 2^64 - 1. It has no unit. | the nim square, a whole number from 0 to 2^64 - 1. |
| `nimPower` | `a`: a nimber from 0 to 2^64 - 1. `e`: the exponent, a whole number from 0 to 2^64 - 1. Neither has a unit. | the nim power. An exponent of 0 gives 1, also when `a` is 0. |
| `nimInverse` | `a`: a nimber from 1 to 2^64 - 1. It has no unit. | the nimber `x` with `a` times `x` equal to 1. |
| `nimSqrt` | `a`: a nimber from 0 to 2^64 - 1. It has no unit. | the nimber whose nim square is `a`. |
| `nimTrace` | `a`: a nimber from 0 to 2^64 - 1. It has no unit. | 0 or 1, as a whole number. |
| `nimOrder` | `a`: a nimber from 1 to 2^64 - 1. It has no unit. | the smallest exponent `e` above 0 with `a` to the power `e` equal to 1. |
| `nimDiscreteLog` | `base`: a nimber from 1 to 2^64 - 1. `a`: a nimber from 1 to 2^64 - 1. Neither has a unit. | the smallest exponent `e`, 0 or more, with `base` to the power `e` equal to `a`. |
| `nimIsPrimitive` | `a`: a nimber from 0 to 2^64 - 1. It has no unit. | true or false. The number 0 gives false. |
| `nimProduct128` | `a` and `b`: nimbers from 0 to 2^128 - 1. They have no unit. | the nim product, a whole number from 0 to 2^128 - 1. |
| `nimSquare128` | `a`: a nimber from 0 to 2^128 - 1. It has no unit. | the nim square, a whole number from 0 to 2^128 - 1. |
| `nimPower128` | `a`: a nimber from 0 to 2^128 - 1. `e`: the exponent, from 0 to 2^128 - 1. Neither has a unit. | the nim power. An exponent of 0 gives 1. |
| `nimInverse128` | `a`: a nimber from 1 to 2^128 - 1. It has no unit. | the nimber that gives 1 when you multiply it with `a`. |
| `nimWinningMove` | `heaps`: a list of heap sizes in tokens. Each size is from 0 to 2^64 - 1. The list can have any length. | the heap index (from 0) and the new size of that heap, or nothing when you are already in a losing position. The result is not the number of tokens to take. |
| `misereNimIsPPosition` | `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. The list can have any length. | true when the player to move loses, and false if not. An empty list gives false. |
| `mooreNimIsPPosition` | `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. `k`: how many heaps one move may touch, from 1 to 2^32 - 1. | true when the player to move loses. An empty list gives true. |
| `staircaseNimWinningMove` | `coins`: a list of coin counts, each from 0 to 2^64 - 1. Entry `i` is on step `i + 1`. The list can have any length. | the index of the step and the number of coins to move, or nothing when you are in a losing position. |
| `laskerNimGrundy` | `n`: the heap size in tokens, from 0 to 2^64 - 1. | the Grundy value. For the size 2^64 - 1 the true value does not fit, and the result is 2^64 - 1. |
| `laskerNimIsPPosition` | `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. The list can have any length. | true when the player to move loses. An empty list gives true. |
| `subtractionGrundy` | `set`: the allowed numbers of tokens to remove. The list is not empty, its numbers rise in strict order, and each is from 1 to 64. `out`: a list to fill. Entry `n` gets the value for a heap of `n` tokens. It can be empty. | nothing, but `out` is filled. Each value is at most the length of `set`. |
| `subtractionPeriod` | `set`: the allowed numbers of tokens to remove. The list is not empty, its numbers rise in strict order, and each is from 1 to 64. | two whole numbers: where the repeat starts and the length of the repeat, both counted in heap sizes. |
| `octalGrundy` | `code`: text that starts with `0.`, then 1 to 32 digits from 0 to 7. The last digit is not 0. `out`: a list to fill. Entry `n` gets the value for a heap of `n` tokens. It can be empty. | nothing, but `out` is filled. |
| `octalPeriod` | `code`: the same text as for `octal_grundy`. `out`: a list to fill. A longer list gives more proof. | the start and the length of the repeat, or nothing when the list is too short to prove a repeat. Nothing does not prove that no repeat exists. |
| `hexGrundy` | `code`: text that starts with `d0.`, where `d0` is one of `0`, `4`, `8` or `c`. Then come 1 to 32 lowercase hexadecimal digits. The last digit is not 0, except that a single `0` is allowed when `d0` is not `0`. `out`: a list to fill. It can be empty. | nothing, but `out` is filled. |
| `birthday` | `x`: a dyadic rational `m / 2^k`, with `m` a 64-bit signed whole number and `k` from 0 to 62. | the birthday, a whole number of days. Zero has birthday 0. |
| `simplestBetween` | `lo` and `hi`: dyadic rationals, or nothing for no bound. If both exist, `lo` is below `hi`. | the number with the smallest birthday that lies strictly between the bounds. With no bounds, the result is 0. |
| `signExpansion` | `x`: a dyadic rational. `out`: a list of signs to fill. It needs at least `birthday(x)` places. | the count of signs written. The signs are +1 or -1. |
| `fromSignExpansion` | `signs`: a list of +1 and -1 values. It can have any length. An empty list means 0. | the dyadic rational at the end of the path. |
| `canonicalOptions` | `x`: a dyadic rational. | a pair. Each side is a number or nothing. Zero has no options. A whole number has only the option toward zero. |
| `blueRedStringValue` | `blue`: a list of true or false values, from the ground up. True is a blue edge. False is a red edge. The list can be empty. | the exact value, a dyadic rational. An empty list gives 0. |
| `greenTreeValue` | `parent`: a list with one entry for each edge. Vertex 0 is the ground. Entry `i - 1` is the parent of vertex `i`, and it must be below `i`. There are at most 256 edges. | the nimber of the tree. An empty list gives 0. |
| `greenGraphValue` | `edges`: a list of pairs of vertex labels, from 0 to 256. Label 0 is the ground. There are at most 256 edges. | the nimber of the drawing. An empty list gives 0. |
| `wythoffPair` | `k`: the index of the pair, from 0 to 2^64 - 1. It has no unit. | two heap sizes in tokens, the smaller first. The index 0 gives (0, 0). |
| `isWythoffPPosition` | `a` and `b`: the two heap sizes in tokens, each from 0 to 2^64 - 1. The order does not matter. | true when the player to move loses. The position (0, 0) gives true. |
| `wythoffWinningMove` | `a` and `b`: the two heap sizes in tokens, each from 0 to 2^64 - 1. | the new heap sizes, in the same order as the input. The result is nothing when the position is already losing. |
| `thermographOfNumber` | `x`: a dyadic rational. | a `Thermograph`. A whole number has temperature -1. Another number `m / 2^k` has temperature -1 / 2^k. |
| `mast` | a `Thermograph`. | the value of the mast, a dyadic rational. It is not a temperature. |
| `temperature` | a `Thermograph`. | the temperature, a dyadic rational. It can be negative. |
| `left` | a `Thermograph`. | a list of pairs (temperature, value). There are at most 32 pairs. |
| `right` | a `Thermograph`. | a list of pairs (temperature, value). There are at most 32 pairs. |
| `errorKind` | none | none |
| `errorKindName` | none | none |
| `version` | none | none |

### nimProduct

**In plain words:** Multiplies two nimbers by the nimber rules. Use it when you work with Grundy values and need the nimber product of two values.

**Inputs:** `a` and `b`: nimbers, whole numbers from 0 to 2^64 - 1. They have no unit.

**Result:** the nim product, a whole number from 0 to 2^64 - 1.

**It fails when:** it never fails.

**PHP:** `int nimProduct(int $a, int $b)`.

### nimSquare

**In plain words:** Gives the nim product of a nimber with itself. Use it when you need `a` times `a` under the nimber rules.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** the nim square, a whole number from 0 to 2^64 - 1.

**It fails when:** it never fails.

**PHP:** `int nimSquare(int $a)`.

### nimPower

**In plain words:** Multiplies a nimber by itself `e` times under the nimber rules. Use it for repeated nimber products.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. `e`: the exponent, a whole number from 0 to 2^64 - 1. Neither has a unit.

**Result:** the nim power. An exponent of 0 gives 1, also when `a` is 0.

**It fails when:** it never fails.

**PHP:** `int nimPower(int $a, int $e)`.

### nimInverse

**In plain words:** Finds the nimber that gives 1 when you multiply it with `a`. Use it to divide in nimber arithmetic.

**Inputs:** `a`: a nimber from 1 to 2^64 - 1. It has no unit.

**Result:** the nimber `x` with `a` times `x` equal to 1.

**It fails when:** `a` is 0. The error is `INVALID_INPUT` for `a`.

**PHP:** `int nimInverse(int $a)`.

### nimSqrt

**In plain words:** Finds the square root of a nimber. Every nimber has exactly one square root, so you can always ask.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** the nimber whose nim square is `a`.

**It fails when:** it never fails.

**PHP:** `int nimSqrt(int $a)`.

### nimTrace

**In plain words:** Reduces a nimber to a single bit, 0 or 1. Use it when you study the structure of the nimber field.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** 0 or 1, as a whole number.

**It fails when:** it never fails.

**PHP:** `int nimTrace(int $a)`.

### nimOrder

**In plain words:** Tells you how many times you must multiply a nimber by itself to get 1. Use it to learn how large the cycle of a nimber is.

**Inputs:** `a`: a nimber from 1 to 2^64 - 1. It has no unit.

**Result:** the smallest exponent `e` above 0 with `a` to the power `e` equal to 1.

**It fails when:** `a` is 0. The error is `INVALID_INPUT` for `a`.

**PHP:** `int nimOrder(int $a)`.

### nimDiscreteLog

**In plain words:** Finds the exponent that turns one nimber into another. Use it when you know `base` and the target `a`, and you want the power.

**Inputs:** `base`: a nimber from 1 to 2^64 - 1. `a`: a nimber from 1 to 2^64 - 1. Neither has a unit.

**Result:** the smallest exponent `e`, 0 or more, with `base` to the power `e` equal to `a`.

**It fails when:** `base` or `a` is 0 (`INVALID_INPUT`), or `a` is not a power of `base` (`NO_VALUE`).

**PHP:** `int nimDiscreteLog(int $base, int $a)`.

### nimIsPrimitive

**In plain words:** Tells you if a nimber makes all other non-zero nimbers when you take its powers. Use it to find a good base for `nim_discrete_log`.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** true or false. The number 0 gives false.

**It fails when:** it never fails.

**PHP:** `bool nimIsPrimitive(int $a)`.

### nimProduct128

**In plain words:** Multiplies two large nimbers by the nimber rules. Use it when 64 bits are not enough.

**Inputs:** `a` and `b`: nimbers from 0 to 2^128 - 1. They have no unit.

**Result:** the nim product, a whole number from 0 to 2^128 - 1.

**It fails when:** it never fails.

**PHP:** `U128 nimProduct128(U128 $a, U128 $b)`.

### nimSquare128

**In plain words:** Gives the nim square of a large nimber. Use it when 64 bits are not enough.

**Inputs:** `a`: a nimber from 0 to 2^128 - 1. It has no unit.

**Result:** the nim square, a whole number from 0 to 2^128 - 1.

**It fails when:** it never fails.

**PHP:** `U128 nimSquare128(U128 $a)`.

### nimPower128

**In plain words:** Raises a large nimber to a power. Use it when 64 bits are not enough.

**Inputs:** `a`: a nimber from 0 to 2^128 - 1. `e`: the exponent, from 0 to 2^128 - 1. Neither has a unit.

**Result:** the nim power. An exponent of 0 gives 1.

**It fails when:** it never fails.

**PHP:** `U128 nimPower128(U128 $a, U128 $e)`.

### nimInverse128

**In plain words:** Finds the inverse of a large nimber. Use it to divide when 64 bits are not enough.

**Inputs:** `a`: a nimber from 1 to 2^128 - 1. It has no unit.

**Result:** the nimber that gives 1 when you multiply it with `a`.

**It fails when:** `a` is 0. The error is `INVALID_INPUT` for `a`.

**PHP:** `U128 nimInverse128(U128 $a)`.

### nimWinningMove

**In plain words:** Tells you which heap to reduce, and to what size, so that you win at nim. Use it when it is your turn and the last token wins.

**Inputs:** `heaps`: a list of heap sizes in tokens. Each size is from 0 to 2^64 - 1. The list can have any length.

**Result:** the heap index (from 0) and the new size of that heap, or nothing when you are already in a losing position. The result is not the number of tokens to take.

**It fails when:** it never fails.

**PHP:** `NimMove nimWinningMove(array $heaps)`.

### misereNimIsPPosition

**In plain words:** Tells you if the player to move loses at nim when the last token loses. Use it for the misere rule.

**Inputs:** `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. The list can have any length.

**Result:** true when the player to move loses, and false if not. An empty list gives false.

**It fails when:** it never fails.

**PHP:** `bool misereNimIsPPosition(array $heaps)`.

### mooreNimIsPPosition

**In plain words:** Tells you if the player to move loses at Moore's nim. In this game, a move can take tokens from up to `k` heaps at once.

**Inputs:** `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. `k`: how many heaps one move may touch, from 1 to 2^32 - 1.

**Result:** true when the player to move loses. An empty list gives true.

**It fails when:** `k` is 0. The error is `INVALID_INPUT` for `k`.

**PHP:** `bool mooreNimIsPPosition(array $heaps, int $k)`.

### staircaseNimWinningMove

**In plain words:** Tells you which move wins at staircase nim. In this game, coins sit on steps, and a move takes coins from a step to the step below.

**Inputs:** `coins`: a list of coin counts, each from 0 to 2^64 - 1. Entry `i` is on step `i + 1`. The list can have any length.

**Result:** the index of the step and the number of coins to move, or nothing when you are in a losing position.

**It fails when:** it never fails.

**PHP:** `NimMove staircaseNimWinningMove(array $coins)`.

### laskerNimGrundy

**In plain words:** Gives the Grundy value of one heap in Lasker's nim. In this game, a move takes tokens from a heap or splits a heap in two.

**Inputs:** `n`: the heap size in tokens, from 0 to 2^64 - 1.

**Result:** the Grundy value. For the size 2^64 - 1 the true value does not fit, and the result is 2^64 - 1.

**It fails when:** it never fails.

**PHP:** `int laskerNimGrundy(int $n)`.

### laskerNimIsPPosition

**In plain words:** Tells you if the player to move loses at Lasker's nim. Use it to check a whole position.

**Inputs:** `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. The list can have any length.

**Result:** true when the player to move loses. An empty list gives true.

**It fails when:** it never fails.

**PHP:** `bool laskerNimIsPPosition(array $heaps)`.

### subtractionGrundy

**In plain words:** Gives the Grundy value of each heap size in a game where a move removes a number of tokens from a fixed list. Use it to find which heap sizes lose.

**Inputs:** `set`: the allowed numbers of tokens to remove. The list is not empty, its numbers rise in strict order, and each is from 1 to 64. `out`: a list to fill. Entry `n` gets the value for a heap of `n` tokens. It can be empty.

**Result:** nothing, but `out` is filled. Each value is at most the length of `set`.

**It fails when:** `set` is empty, not in strict order, has a repeat, or has a number outside 1 to 64 (`INVALID_INPUT` for `set`). It also fails with `NO_VALUE` when a value does not fit.

**PHP:** `array subtractionGrundy(array $set, int $length)`.

### subtractionPeriod

**In plain words:** Tells you when the Grundy values of a subtraction game start to repeat and how long the repeating part is. Use it to describe all heap sizes at once.

**Inputs:** `set`: the allowed numbers of tokens to remove. The list is not empty, its numbers rise in strict order, and each is from 1 to 64.

**Result:** two whole numbers: where the repeat starts and the length of the repeat, both counted in heap sizes.

**It fails when:** `set` is not valid (`INVALID_INPUT` for `set`). It fails with `NO_VALUE` when the search takes more than 2^24 steps.

**PHP:** `Period subtractionPeriod(array $set)`.

### octalGrundy

**In plain words:** Gives the Grundy value of each heap size in an octal game. Use it when a rule code such as `0.77` describes the game.

**Inputs:** `code`: text that starts with `0.`, then 1 to 32 digits from 0 to 7. The last digit is not 0. `out`: a list to fill. Entry `n` gets the value for a heap of `n` tokens. It can be empty.

**Result:** nothing, but `out` is filled.

**It fails when:** the code has no `0.` start, has a wrong number of digits, has a wrong digit, or ends in 0 (`INVALID_INPUT` for `code`). It fails with `NO_VALUE` when a value reaches 8192.

**PHP:** `array octalGrundy(string $code, int $length)`.

### octalPeriod

**In plain words:** Fills in the Grundy values and tells you when they start to repeat, if the list is long enough to prove it. Use it to find the repeat of an octal game.

**Inputs:** `code`: the same text as for `octal_grundy`. `out`: a list to fill. A longer list gives more proof.

**Result:** the start and the length of the repeat, or nothing when the list is too short to prove a repeat. Nothing does not prove that no repeat exists.

**It fails when:** the code is not valid (`INVALID_INPUT` for `code`), or a value reaches 8192 (`NO_VALUE`).

**PHP:** `Period octalPeriod(string $code, int $length)`.

### hexGrundy

**In plain words:** Gives the Grundy value of each heap size in a hexadecimal game. These games also allow a heap to split in three.

**Inputs:** `code`: text that starts with `d0.`, where `d0` is one of `0`, `4`, `8` or `c`. Then come 1 to 32 lowercase hexadecimal digits. The last digit is not 0, except that a single `0` is allowed when `d0` is not `0`. `out`: a list to fill. It can be empty.

**Result:** nothing, but `out` is filled.

**It fails when:** the code is not valid (`INVALID_INPUT` for `code`), or a value reaches 8192 (`NO_VALUE`).

**PHP:** `array hexGrundy(string $code, int $length)`.

### birthday

**In plain words:** Tells you on which day a surreal number is made. A small number is made early. Use it to size the list for `sign_expansion`.

**Inputs:** `x`: a dyadic rational `m / 2^k`, with `m` a 64-bit signed whole number and `k` from 0 to 62.

**Result:** the birthday, a whole number of days. Zero has birthday 0.

**It fails when:** it never fails.

**PHP:** `int birthday(Dyadic $x)`.

### simplestBetween

**In plain words:** Finds the simplest surreal number between two bounds. Use it when you know an open range and want the number that is made first.

**Inputs:** `lo` and `hi`: dyadic rationals, or nothing for no bound. If both exist, `lo` is below `hi`.

**Result:** the number with the smallest birthday that lies strictly between the bounds. With no bounds, the result is 0.

**It fails when:** both bounds exist and `lo` is not below `hi` (`INVALID_INPUT` for `hi`). It fails with `NO_VALUE` when the answer does not fit a dyadic rational.

**PHP:** `Dyadic simplestBetween(?Dyadic $lo, ?Dyadic $hi)`.

### signExpansion

**In plain words:** Writes a surreal number as a path of up and down steps from 0. Use it to see the number as a list of signs.

**Inputs:** `x`: a dyadic rational. `out`: a list of signs to fill. It needs at least `birthday(x)` places.

**Result:** the count of signs written. The signs are +1 or -1.

**It fails when:** `out` is too short (`INVALID_INPUT` for `out`). Nothing is written then.

**PHP:** `array signExpansion(Dyadic $x, int $capacity = 128)`.

### fromSignExpansion

**In plain words:** Turns a path of up and down steps back into a surreal number. Use it to read a list of signs.

**Inputs:** `signs`: a list of +1 and -1 values. It can have any length. An empty list means 0.

**Result:** the dyadic rational at the end of the path.

**It fails when:** an entry is not +1 or -1 (`INVALID_INPUT` for `signs`). It fails with `NO_VALUE` when the result does not fit a dyadic rational.

**PHP:** `Dyadic fromSignExpansion(array $signs)`.

### canonicalOptions

**In plain words:** Gives the left and right options that build a surreal number in its simplest form. Use it to see which two numbers make `x`.

**Inputs:** `x`: a dyadic rational.

**Result:** a pair. Each side is a number or nothing. Zero has no options. A whole number has only the option toward zero.

**It fails when:** it never fails.

**PHP:** `Options canonicalOptions(Dyadic $x)`.

### blueRedStringValue

**In plain words:** Gives the value of a stalk of blue and red edges. Blue edges help the left player. Red edges help the right player.

**Inputs:** `blue`: a list of true or false values, from the ground up. True is a blue edge. False is a red edge. The list can be empty.

**Result:** the exact value, a dyadic rational. An empty list gives 0.

**It fails when:** the value does not fit a dyadic rational (`NO_VALUE`).

**PHP:** `Dyadic blueRedStringValue(array $blue)`.

### greenTreeValue

**In plain words:** Gives the nimber of a green tree. Both players may cut any edge of a green tree. Use it to find who wins.

**Inputs:** `parent`: a list with one entry for each edge. Vertex 0 is the ground. Entry `i - 1` is the parent of vertex `i`, and it must be below `i`. There are at most 256 edges.

**Result:** the nimber of the tree. An empty list gives 0.

**It fails when:** a parent index is not below its vertex, or there are more than 256 edges (`INVALID_INPUT` for `parent`). It fails with `NO_VALUE` when a value does not fit.

**PHP:** `int greenTreeValue(array $parent)`.

### greenGraphValue

**In plain words:** Gives the nimber of a green drawing that may have loops and cycles. Use it when the picture is not a tree.

**Inputs:** `edges`: a list of pairs of vertex labels, from 0 to 256. Label 0 is the ground. There are at most 256 edges.

**Result:** the nimber of the drawing. An empty list gives 0.

**It fails when:** there are more than 256 edges or a label is above 256 (`INVALID_INPUT` for `edges`). It fails with `NO_VALUE` on overflow.

**PHP:** `int greenGraphValue(array $edges)`.

### wythoffPair

**In plain words:** Gives the `k`-th losing position of Wythoff's game. Use it to list all losing positions in order.

**Inputs:** `k`: the index of the pair, from 0 to 2^64 - 1. It has no unit.

**Result:** two heap sizes in tokens, the smaller first. The index 0 gives (0, 0).

**It fails when:** the larger heap does not fit in 64 bits (`NO_VALUE`).

**PHP:** `Pair wythoffPair(int $k)`.

### isWythoffPPosition

**In plain words:** Tells you if the player to move loses at Wythoff's game. Use it to check a position.

**Inputs:** `a` and `b`: the two heap sizes in tokens, each from 0 to 2^64 - 1. The order does not matter.

**Result:** true when the player to move loses. The position (0, 0) gives true.

**It fails when:** it never fails.

**PHP:** `bool isWythoffPPosition(int $a, int $b)`.

### wythoffWinningMove

**In plain words:** Tells you what heap sizes to leave so that you win at Wythoff's game. A move takes tokens from one heap, or the same number from both.

**Inputs:** `a` and `b`: the two heap sizes in tokens, each from 0 to 2^64 - 1.

**Result:** the new heap sizes, in the same order as the input. The result is nothing when the position is already losing.

**It fails when:** it never fails.

**PHP:** `Pair wythoffWinningMove(int $a, int $b)`.

### thermographOfNumber

**In plain words:** Builds the thermograph of a surreal number. Use it as a base to build the thermograph of a game.

**Inputs:** `x`: a dyadic rational.

**Result:** a `Thermograph`. A whole number has temperature -1. Another number `m / 2^k` has temperature -1 / 2^k.

**It fails when:** a coordinate does not fit a dyadic rational, or a wall needs more than 32 points (`NO_VALUE`).

**PHP:** `Thermograph thermographOfNumber(Dyadic $x)`.

### mast

**In plain words:** Gives the mean value of a game. Use it to see how much a game is worth on average.

**Inputs:** a `Thermograph`.

**Result:** the value of the mast, a dyadic rational. It is not a temperature.

**It fails when:** it never fails.

**PHP:** `$graph->mast`.

### temperature

**In plain words:** Gives the temperature of a game. This is the point where the two walls meet.

**Inputs:** a `Thermograph`.

**Result:** the temperature, a dyadic rational. It can be negative.

**It fails when:** it never fails.

**PHP:** `$graph->temperature`.

### left

**In plain words:** Gives the points of the left wall. Use it to draw the thermograph.

**Inputs:** a `Thermograph`.

**Result:** a list of pairs (temperature, value). There are at most 32 pairs.

**It fails when:** it never fails.

**PHP:** `$graph->left` (a list of `Point`).

### right

**In plain words:** Gives the points of the right wall. Use it to draw the thermograph.

**Inputs:** a `Thermograph`.

**Result:** a list of pairs (temperature, value). There are at most 32 pairs.

**It fails when:** it never fails.

**PHP:** `$graph->right` (a list of `Point`).

### errorKind

**PHP:** `ErrorKind errorKind(int $code)`. Decodes a C status to its enum.
The diagnostic has no unit.

### errorKindName

**PHP:** `string errorKindName(int $code)`. Gives the C category name for a diagnostic.

### version

**PHP:** `string version()`. Gives the loaded C library version. No input or unit.

## Release notes

### 0.1.2

- PHP 8.2 package over the C library with FFI.
- Exact readonly results, one exception class with the C error detail, and a loader with three places.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
`ricemath-cgt` gives exact answers for two-player games with no luck.
It covers nimbers, heap games, surreal numbers, Hackenbush and Wythoff's game.
Call static methods of `RiceMath\Cgt\Cgt`. The package uses the FFI extension of PHP
and the C library of this project. No other PHP package is needed.

## Install

Use PHP 8.2 or later (tested on PHP 8.2 to 8.5) with the `ffi` extension.
The package is not on Packagist yet. Until then, build it from the source in three steps.

1. Copy the `php/` folder of this repository to your project, for example to `libs/ricemath-cgt/php`.
2. Build the C library in a copy of this repository:

```sh
cargo build --release -p ricemath-cgt-capi
```

   This makes `target/release/libricemath_cgt_capi.so` (`.dylib` on macOS, `ricemath_cgt_capi.dll`
   on Windows). Copy the file to `php/lib/` in your copy, or set `RICEMATH_CGT_LIB` (see below).
3. Add a Composer path repository to the `composer.json` of your project, then run `composer update`:

```json
{
    "repositories": [{"type": "path", "url": "libs/ricemath-cgt/php"}],
    "require": {"ricemath/cgt": "*@dev"}
}
```

Without Composer, load the classes with your own autoloader for the namespace `RiceMath\Cgt` and the folder `php/src/`.

The loader tries these places in order: the file in the environment variable `RICEMATH_CGT_LIB`,
then `php/lib/` (next to `src/`), then the system search of the operating system. A failed place falls
through to the next one. When all fail, the exception `CgtException` (kind `LOAD_FAILED`) names each
place that was tried.

### FFI settings

PHP allows FFI in the command line without a setting. In a web server (PHP-FPM or Apache), the
default value of `ffi.enable` is `preload`: FFI works only in a preloaded script, and it does not
work in a normal request. You have two choices:

- Set `ffi.enable=1` in `php.ini`. This lets every script of that PHP use FFI.
- Keep `ffi.enable=preload`, and load the package in a preload script (`opcache.preload`). The
  preload script calls `FFI::load` or loads the classes; this keeps FFI off for other scripts.

Check the setting with `php -i | grep ffi.enable`.

## Example

Save this complete program as `example.php` in your project:

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\Cgt\Cgt;
use RiceMath\Cgt\CgtException;

$move = Cgt::nimWinningMove([3, 4, 5]);
echo "heap {$move->heap}: {$move->size}\n";
try {
    Cgt::nimInverse(0);
} catch (CgtException $error) {
    echo $error->kind->name, ' ', $error->field, ': ', $error->reason, "\n";
}
```

Run it with:

```sh
RICEMATH_CGT_LIB=/absolute/path/to/libricemath_cgt_capi.so php -d ffi.enable=1 example.php
```

The output is:

```text
heap 0: 1
INVALID_INPUT a: the nimber 0 has no inverse
```

Reduce heap 0 to one token. `found` is false when no winning move exists.

## Numbers, lists and errors

PHP has signed 64-bit integers. An unsigned 64-bit value is a PHP `int` with the same bits.
A value above 2^63 - 1 shows as a negative number. Use `sprintf('%u', $x)` to print it as unsigned text.
`U128(lo, hi)` stores two unsigned halves. `Dyadic(num, exp)` holds the exact fraction
`num / 2^exp`. The numerator is signed. The exponent is a power, not a number of decimal places.
Use `new Dyadic(5)` for the integer 5.

Slices are PHP lists (arrays of `int`). Grundy methods take the length that you want and return a list
with that many values, from position 0. `signExpansion` returns the list of signs. Lengths count
elements; heap sizes count tokens; indices start at zero.
Pass `null` for an absent bound of `simplestBetween`.
Results are `readonly` objects. `Pair`, `NimMove` and `Period` have a `found` flag.
`Options` has `hasLeft` and `hasRight` flags. Ignore a field when its flag is false.
`Period` also has `values`, the Grundy values that `octalPeriod` computed.
The walls of a `Thermograph` are lists of `Point(temperature, value)` objects.

This library has no result with a standard deviation: every answer is exact, so there is no note
about uncertainty. It has no `float` calls, and no `bulk` or `batch` calls.

A rejected call throws `CgtException`. A call returns no status code. Read these fields:

- `kind`: an `ErrorKind` value: `INVALID_INPUT`, `NO_VALUE`, `NULL_POINTER`, `PANIC`, `UNKNOWN_ERROR`
  (or `LOAD_FAILED` when the C library cannot be loaded).
- `field` and `reason`: the name of the input that is wrong, and the text of the reason.
- `status`: the encoded C status. It is also `getCode()`.
- `set` says which detail fields are valid: bit 1: `expected`, bit 2: `found`, bit 4: `index`,
  bit 8: `expectedValue`, bit 16: `foundValue`.

A game code with a NUL byte raises `InvalidArgumentException`. The package makes no PHP warning,
notice or deprecation message on PHP 8.2 to 8.5 with `error_reporting(E_ALL)`.
Calls keep no shared state, so they are safe from more than one request.

## Functions

All operations have the same units and mathematical limits as below.
The PHP call signature follows each heading. There are no C f32/f64 exports and no C callbacks in
this release. No header function is excluded.

Not in this language: thermograph.

| Function | Inputs and units | Result and unit |
|---|---|---|
| `nimProduct` | `a` and `b`: nimbers, whole numbers from 0 to 2^64 - 1. They have no unit. | the nim product, a whole number from 0 to 2^64 - 1. |
| `nimSquare` | `a`: a nimber from 0 to 2^64 - 1. It has no unit. | the nim square, a whole number from 0 to 2^64 - 1. |
| `nimPower` | `a`: a nimber from 0 to 2^64 - 1. `e`: the exponent, a whole number from 0 to 2^64 - 1. Neither has a unit. | the nim power. An exponent of 0 gives 1, also when `a` is 0. |
| `nimInverse` | `a`: a nimber from 1 to 2^64 - 1. It has no unit. | the nimber `x` with `a` times `x` equal to 1. |
| `nimSqrt` | `a`: a nimber from 0 to 2^64 - 1. It has no unit. | the nimber whose nim square is `a`. |
| `nimTrace` | `a`: a nimber from 0 to 2^64 - 1. It has no unit. | 0 or 1, as a whole number. |
| `nimOrder` | `a`: a nimber from 1 to 2^64 - 1. It has no unit. | the smallest exponent `e` above 0 with `a` to the power `e` equal to 1. |
| `nimDiscreteLog` | `base`: a nimber from 1 to 2^64 - 1. `a`: a nimber from 1 to 2^64 - 1. Neither has a unit. | the smallest exponent `e`, 0 or more, with `base` to the power `e` equal to `a`. |
| `nimIsPrimitive` | `a`: a nimber from 0 to 2^64 - 1. It has no unit. | true or false. The number 0 gives false. |
| `nimProduct128` | `a` and `b`: nimbers from 0 to 2^128 - 1. They have no unit. | the nim product, a whole number from 0 to 2^128 - 1. |
| `nimSquare128` | `a`: a nimber from 0 to 2^128 - 1. It has no unit. | the nim square, a whole number from 0 to 2^128 - 1. |
| `nimPower128` | `a`: a nimber from 0 to 2^128 - 1. `e`: the exponent, from 0 to 2^128 - 1. Neither has a unit. | the nim power. An exponent of 0 gives 1. |
| `nimInverse128` | `a`: a nimber from 1 to 2^128 - 1. It has no unit. | the nimber that gives 1 when you multiply it with `a`. |
| `nimWinningMove` | `heaps`: a list of heap sizes in tokens. Each size is from 0 to 2^64 - 1. The list can have any length. | the heap index (from 0) and the new size of that heap, or nothing when you are already in a losing position. The result is not the number of tokens to take. |
| `misereNimIsPPosition` | `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. The list can have any length. | true when the player to move loses, and false if not. An empty list gives false. |
| `mooreNimIsPPosition` | `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. `k`: how many heaps one move may touch, from 1 to 2^32 - 1. | true when the player to move loses. An empty list gives true. |
| `staircaseNimWinningMove` | `coins`: a list of coin counts, each from 0 to 2^64 - 1. Entry `i` is on step `i + 1`. The list can have any length. | the index of the step and the number of coins to move, or nothing when you are in a losing position. |
| `laskerNimGrundy` | `n`: the heap size in tokens, from 0 to 2^64 - 1. | the Grundy value. For the size 2^64 - 1 the true value does not fit, and the result is 2^64 - 1. |
| `laskerNimIsPPosition` | `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. The list can have any length. | true when the player to move loses. An empty list gives true. |
| `subtractionGrundy` | `set`: the allowed numbers of tokens to remove. The list is not empty, its numbers rise in strict order, and each is from 1 to 64. `out`: a list to fill. Entry `n` gets the value for a heap of `n` tokens. It can be empty. | nothing, but `out` is filled. Each value is at most the length of `set`. |
| `subtractionPeriod` | `set`: the allowed numbers of tokens to remove. The list is not empty, its numbers rise in strict order, and each is from 1 to 64. | two whole numbers: where the repeat starts and the length of the repeat, both counted in heap sizes. |
| `octalGrundy` | `code`: text that starts with `0.`, then 1 to 32 digits from 0 to 7. The last digit is not 0. `out`: a list to fill. Entry `n` gets the value for a heap of `n` tokens. It can be empty. | nothing, but `out` is filled. |
| `octalPeriod` | `code`: the same text as for `octal_grundy`. `out`: a list to fill. A longer list gives more proof. | the start and the length of the repeat, or nothing when the list is too short to prove a repeat. Nothing does not prove that no repeat exists. |
| `hexGrundy` | `code`: text that starts with `d0.`, where `d0` is one of `0`, `4`, `8` or `c`. Then come 1 to 32 lowercase hexadecimal digits. The last digit is not 0, except that a single `0` is allowed when `d0` is not `0`. `out`: a list to fill. It can be empty. | nothing, but `out` is filled. |
| `birthday` | `x`: a dyadic rational `m / 2^k`, with `m` a 64-bit signed whole number and `k` from 0 to 62. | the birthday, a whole number of days. Zero has birthday 0. |
| `simplestBetween` | `lo` and `hi`: dyadic rationals, or nothing for no bound. If both exist, `lo` is below `hi`. | the number with the smallest birthday that lies strictly between the bounds. With no bounds, the result is 0. |
| `signExpansion` | `x`: a dyadic rational. `out`: a list of signs to fill. It needs at least `birthday(x)` places. | the count of signs written. The signs are +1 or -1. |
| `fromSignExpansion` | `signs`: a list of +1 and -1 values. It can have any length. An empty list means 0. | the dyadic rational at the end of the path. |
| `canonicalOptions` | `x`: a dyadic rational. | a pair. Each side is a number or nothing. Zero has no options. A whole number has only the option toward zero. |
| `blueRedStringValue` | `blue`: a list of true or false values, from the ground up. True is a blue edge. False is a red edge. The list can be empty. | the exact value, a dyadic rational. An empty list gives 0. |
| `greenTreeValue` | `parent`: a list with one entry for each edge. Vertex 0 is the ground. Entry `i - 1` is the parent of vertex `i`, and it must be below `i`. There are at most 256 edges. | the nimber of the tree. An empty list gives 0. |
| `greenGraphValue` | `edges`: a list of pairs of vertex labels, from 0 to 256. Label 0 is the ground. There are at most 256 edges. | the nimber of the drawing. An empty list gives 0. |
| `wythoffPair` | `k`: the index of the pair, from 0 to 2^64 - 1. It has no unit. | two heap sizes in tokens, the smaller first. The index 0 gives (0, 0). |
| `isWythoffPPosition` | `a` and `b`: the two heap sizes in tokens, each from 0 to 2^64 - 1. The order does not matter. | true when the player to move loses. The position (0, 0) gives true. |
| `wythoffWinningMove` | `a` and `b`: the two heap sizes in tokens, each from 0 to 2^64 - 1. | the new heap sizes, in the same order as the input. The result is nothing when the position is already losing. |
| `thermographOfNumber` | `x`: a dyadic rational. | a `Thermograph`. A whole number has temperature -1. Another number `m / 2^k` has temperature -1 / 2^k. |
| `mast` | a `Thermograph`. | the value of the mast, a dyadic rational. It is not a temperature. |
| `temperature` | a `Thermograph`. | the temperature, a dyadic rational. It can be negative. |
| `left` | a `Thermograph`. | a list of pairs (temperature, value). There are at most 32 pairs. |
| `right` | a `Thermograph`. | a list of pairs (temperature, value). There are at most 32 pairs. |
| `errorKind` | none | none |
| `errorKindName` | none | none |
| `version` | none | none |

### nimProduct

**In plain words:** Multiplies two nimbers by the nimber rules. Use it when you work with Grundy values and need the nimber product of two values.

**Inputs:** `a` and `b`: nimbers, whole numbers from 0 to 2^64 - 1. They have no unit.

**Result:** the nim product, a whole number from 0 to 2^64 - 1.

**It fails when:** it never fails.

**PHP:** `int nimProduct(int $a, int $b)`.

### nimSquare

**In plain words:** Gives the nim product of a nimber with itself. Use it when you need `a` times `a` under the nimber rules.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** the nim square, a whole number from 0 to 2^64 - 1.

**It fails when:** it never fails.

**PHP:** `int nimSquare(int $a)`.

### nimPower

**In plain words:** Multiplies a nimber by itself `e` times under the nimber rules. Use it for repeated nimber products.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. `e`: the exponent, a whole number from 0 to 2^64 - 1. Neither has a unit.

**Result:** the nim power. An exponent of 0 gives 1, also when `a` is 0.

**It fails when:** it never fails.

**PHP:** `int nimPower(int $a, int $e)`.

### nimInverse

**In plain words:** Finds the nimber that gives 1 when you multiply it with `a`. Use it to divide in nimber arithmetic.

**Inputs:** `a`: a nimber from 1 to 2^64 - 1. It has no unit.

**Result:** the nimber `x` with `a` times `x` equal to 1.

**It fails when:** `a` is 0. The error is `INVALID_INPUT` for `a`.

**PHP:** `int nimInverse(int $a)`.

### nimSqrt

**In plain words:** Finds the square root of a nimber. Every nimber has exactly one square root, so you can always ask.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** the nimber whose nim square is `a`.

**It fails when:** it never fails.

**PHP:** `int nimSqrt(int $a)`.

### nimTrace

**In plain words:** Reduces a nimber to a single bit, 0 or 1. Use it when you study the structure of the nimber field.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** 0 or 1, as a whole number.

**It fails when:** it never fails.

**PHP:** `int nimTrace(int $a)`.

### nimOrder

**In plain words:** Tells you how many times you must multiply a nimber by itself to get 1. Use it to learn how large the cycle of a nimber is.

**Inputs:** `a`: a nimber from 1 to 2^64 - 1. It has no unit.

**Result:** the smallest exponent `e` above 0 with `a` to the power `e` equal to 1.

**It fails when:** `a` is 0. The error is `INVALID_INPUT` for `a`.

**PHP:** `int nimOrder(int $a)`.

### nimDiscreteLog

**In plain words:** Finds the exponent that turns one nimber into another. Use it when you know `base` and the target `a`, and you want the power.

**Inputs:** `base`: a nimber from 1 to 2^64 - 1. `a`: a nimber from 1 to 2^64 - 1. Neither has a unit.

**Result:** the smallest exponent `e`, 0 or more, with `base` to the power `e` equal to `a`.

**It fails when:** `base` or `a` is 0 (`INVALID_INPUT`), or `a` is not a power of `base` (`NO_VALUE`).

**PHP:** `int nimDiscreteLog(int $base, int $a)`.

### nimIsPrimitive

**In plain words:** Tells you if a nimber makes all other non-zero nimbers when you take its powers. Use it to find a good base for `nim_discrete_log`.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** true or false. The number 0 gives false.

**It fails when:** it never fails.

**PHP:** `bool nimIsPrimitive(int $a)`.

### nimProduct128

**In plain words:** Multiplies two large nimbers by the nimber rules. Use it when 64 bits are not enough.

**Inputs:** `a` and `b`: nimbers from 0 to 2^128 - 1. They have no unit.

**Result:** the nim product, a whole number from 0 to 2^128 - 1.

**It fails when:** it never fails.

**PHP:** `U128 nimProduct128(U128 $a, U128 $b)`.

### nimSquare128

**In plain words:** Gives the nim square of a large nimber. Use it when 64 bits are not enough.

**Inputs:** `a`: a nimber from 0 to 2^128 - 1. It has no unit.

**Result:** the nim square, a whole number from 0 to 2^128 - 1.

**It fails when:** it never fails.

**PHP:** `U128 nimSquare128(U128 $a)`.

### nimPower128

**In plain words:** Raises a large nimber to a power. Use it when 64 bits are not enough.

**Inputs:** `a`: a nimber from 0 to 2^128 - 1. `e`: the exponent, from 0 to 2^128 - 1. Neither has a unit.

**Result:** the nim power. An exponent of 0 gives 1.

**It fails when:** it never fails.

**PHP:** `U128 nimPower128(U128 $a, U128 $e)`.

### nimInverse128

**In plain words:** Finds the inverse of a large nimber. Use it to divide when 64 bits are not enough.

**Inputs:** `a`: a nimber from 1 to 2^128 - 1. It has no unit.

**Result:** the nimber that gives 1 when you multiply it with `a`.

**It fails when:** `a` is 0. The error is `INVALID_INPUT` for `a`.

**PHP:** `U128 nimInverse128(U128 $a)`.

### nimWinningMove

**In plain words:** Tells you which heap to reduce, and to what size, so that you win at nim. Use it when it is your turn and the last token wins.

**Inputs:** `heaps`: a list of heap sizes in tokens. Each size is from 0 to 2^64 - 1. The list can have any length.

**Result:** the heap index (from 0) and the new size of that heap, or nothing when you are already in a losing position. The result is not the number of tokens to take.

**It fails when:** it never fails.

**PHP:** `NimMove nimWinningMove(array $heaps)`.

### misereNimIsPPosition

**In plain words:** Tells you if the player to move loses at nim when the last token loses. Use it for the misere rule.

**Inputs:** `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. The list can have any length.

**Result:** true when the player to move loses, and false if not. An empty list gives false.

**It fails when:** it never fails.

**PHP:** `bool misereNimIsPPosition(array $heaps)`.

### mooreNimIsPPosition

**In plain words:** Tells you if the player to move loses at Moore's nim. In this game, a move can take tokens from up to `k` heaps at once.

**Inputs:** `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. `k`: how many heaps one move may touch, from 1 to 2^32 - 1.

**Result:** true when the player to move loses. An empty list gives true.

**It fails when:** `k` is 0. The error is `INVALID_INPUT` for `k`.

**PHP:** `bool mooreNimIsPPosition(array $heaps, int $k)`.

### staircaseNimWinningMove

**In plain words:** Tells you which move wins at staircase nim. In this game, coins sit on steps, and a move takes coins from a step to the step below.

**Inputs:** `coins`: a list of coin counts, each from 0 to 2^64 - 1. Entry `i` is on step `i + 1`. The list can have any length.

**Result:** the index of the step and the number of coins to move, or nothing when you are in a losing position.

**It fails when:** it never fails.

**PHP:** `NimMove staircaseNimWinningMove(array $coins)`.

### laskerNimGrundy

**In plain words:** Gives the Grundy value of one heap in Lasker's nim. In this game, a move takes tokens from a heap or splits a heap in two.

**Inputs:** `n`: the heap size in tokens, from 0 to 2^64 - 1.

**Result:** the Grundy value. For the size 2^64 - 1 the true value does not fit, and the result is 2^64 - 1.

**It fails when:** it never fails.

**PHP:** `int laskerNimGrundy(int $n)`.

### laskerNimIsPPosition

**In plain words:** Tells you if the player to move loses at Lasker's nim. Use it to check a whole position.

**Inputs:** `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. The list can have any length.

**Result:** true when the player to move loses. An empty list gives true.

**It fails when:** it never fails.

**PHP:** `bool laskerNimIsPPosition(array $heaps)`.

### subtractionGrundy

**In plain words:** Gives the Grundy value of each heap size in a game where a move removes a number of tokens from a fixed list. Use it to find which heap sizes lose.

**Inputs:** `set`: the allowed numbers of tokens to remove. The list is not empty, its numbers rise in strict order, and each is from 1 to 64. `out`: a list to fill. Entry `n` gets the value for a heap of `n` tokens. It can be empty.

**Result:** nothing, but `out` is filled. Each value is at most the length of `set`.

**It fails when:** `set` is empty, not in strict order, has a repeat, or has a number outside 1 to 64 (`INVALID_INPUT` for `set`). It also fails with `NO_VALUE` when a value does not fit.

**PHP:** `array subtractionGrundy(array $set, int $length)`.

### subtractionPeriod

**In plain words:** Tells you when the Grundy values of a subtraction game start to repeat and how long the repeating part is. Use it to describe all heap sizes at once.

**Inputs:** `set`: the allowed numbers of tokens to remove. The list is not empty, its numbers rise in strict order, and each is from 1 to 64.

**Result:** two whole numbers: where the repeat starts and the length of the repeat, both counted in heap sizes.

**It fails when:** `set` is not valid (`INVALID_INPUT` for `set`). It fails with `NO_VALUE` when the search takes more than 2^24 steps.

**PHP:** `Period subtractionPeriod(array $set)`.

### octalGrundy

**In plain words:** Gives the Grundy value of each heap size in an octal game. Use it when a rule code such as `0.77` describes the game.

**Inputs:** `code`: text that starts with `0.`, then 1 to 32 digits from 0 to 7. The last digit is not 0. `out`: a list to fill. Entry `n` gets the value for a heap of `n` tokens. It can be empty.

**Result:** nothing, but `out` is filled.

**It fails when:** the code has no `0.` start, has a wrong number of digits, has a wrong digit, or ends in 0 (`INVALID_INPUT` for `code`). It fails with `NO_VALUE` when a value reaches 8192.

**PHP:** `array octalGrundy(string $code, int $length)`.

### octalPeriod

**In plain words:** Fills in the Grundy values and tells you when they start to repeat, if the list is long enough to prove it. Use it to find the repeat of an octal game.

**Inputs:** `code`: the same text as for `octal_grundy`. `out`: a list to fill. A longer list gives more proof.

**Result:** the start and the length of the repeat, or nothing when the list is too short to prove a repeat. Nothing does not prove that no repeat exists.

**It fails when:** the code is not valid (`INVALID_INPUT` for `code`), or a value reaches 8192 (`NO_VALUE`).

**PHP:** `Period octalPeriod(string $code, int $length)`.

### hexGrundy

**In plain words:** Gives the Grundy value of each heap size in a hexadecimal game. These games also allow a heap to split in three.

**Inputs:** `code`: text that starts with `d0.`, where `d0` is one of `0`, `4`, `8` or `c`. Then come 1 to 32 lowercase hexadecimal digits. The last digit is not 0, except that a single `0` is allowed when `d0` is not `0`. `out`: a list to fill. It can be empty.

**Result:** nothing, but `out` is filled.

**It fails when:** the code is not valid (`INVALID_INPUT` for `code`), or a value reaches 8192 (`NO_VALUE`).

**PHP:** `array hexGrundy(string $code, int $length)`.

### birthday

**In plain words:** Tells you on which day a surreal number is made. A small number is made early. Use it to size the list for `sign_expansion`.

**Inputs:** `x`: a dyadic rational `m / 2^k`, with `m` a 64-bit signed whole number and `k` from 0 to 62.

**Result:** the birthday, a whole number of days. Zero has birthday 0.

**It fails when:** it never fails.

**PHP:** `int birthday(Dyadic $x)`.

### simplestBetween

**In plain words:** Finds the simplest surreal number between two bounds. Use it when you know an open range and want the number that is made first.

**Inputs:** `lo` and `hi`: dyadic rationals, or nothing for no bound. If both exist, `lo` is below `hi`.

**Result:** the number with the smallest birthday that lies strictly between the bounds. With no bounds, the result is 0.

**It fails when:** both bounds exist and `lo` is not below `hi` (`INVALID_INPUT` for `hi`). It fails with `NO_VALUE` when the answer does not fit a dyadic rational.

**PHP:** `Dyadic simplestBetween(?Dyadic $lo, ?Dyadic $hi)`.

### signExpansion

**In plain words:** Writes a surreal number as a path of up and down steps from 0. Use it to see the number as a list of signs.

**Inputs:** `x`: a dyadic rational. `out`: a list of signs to fill. It needs at least `birthday(x)` places.

**Result:** the count of signs written. The signs are +1 or -1.

**It fails when:** `out` is too short (`INVALID_INPUT` for `out`). Nothing is written then.

**PHP:** `array signExpansion(Dyadic $x, int $capacity = 128)`.

### fromSignExpansion

**In plain words:** Turns a path of up and down steps back into a surreal number. Use it to read a list of signs.

**Inputs:** `signs`: a list of +1 and -1 values. It can have any length. An empty list means 0.

**Result:** the dyadic rational at the end of the path.

**It fails when:** an entry is not +1 or -1 (`INVALID_INPUT` for `signs`). It fails with `NO_VALUE` when the result does not fit a dyadic rational.

**PHP:** `Dyadic fromSignExpansion(array $signs)`.

### canonicalOptions

**In plain words:** Gives the left and right options that build a surreal number in its simplest form. Use it to see which two numbers make `x`.

**Inputs:** `x`: a dyadic rational.

**Result:** a pair. Each side is a number or nothing. Zero has no options. A whole number has only the option toward zero.

**It fails when:** it never fails.

**PHP:** `Options canonicalOptions(Dyadic $x)`.

### blueRedStringValue

**In plain words:** Gives the value of a stalk of blue and red edges. Blue edges help the left player. Red edges help the right player.

**Inputs:** `blue`: a list of true or false values, from the ground up. True is a blue edge. False is a red edge. The list can be empty.

**Result:** the exact value, a dyadic rational. An empty list gives 0.

**It fails when:** the value does not fit a dyadic rational (`NO_VALUE`).

**PHP:** `Dyadic blueRedStringValue(array $blue)`.

### greenTreeValue

**In plain words:** Gives the nimber of a green tree. Both players may cut any edge of a green tree. Use it to find who wins.

**Inputs:** `parent`: a list with one entry for each edge. Vertex 0 is the ground. Entry `i - 1` is the parent of vertex `i`, and it must be below `i`. There are at most 256 edges.

**Result:** the nimber of the tree. An empty list gives 0.

**It fails when:** a parent index is not below its vertex, or there are more than 256 edges (`INVALID_INPUT` for `parent`). It fails with `NO_VALUE` when a value does not fit.

**PHP:** `int greenTreeValue(array $parent)`.

### greenGraphValue

**In plain words:** Gives the nimber of a green drawing that may have loops and cycles. Use it when the picture is not a tree.

**Inputs:** `edges`: a list of pairs of vertex labels, from 0 to 256. Label 0 is the ground. There are at most 256 edges.

**Result:** the nimber of the drawing. An empty list gives 0.

**It fails when:** there are more than 256 edges or a label is above 256 (`INVALID_INPUT` for `edges`). It fails with `NO_VALUE` on overflow.

**PHP:** `int greenGraphValue(array $edges)`.

### wythoffPair

**In plain words:** Gives the `k`-th losing position of Wythoff's game. Use it to list all losing positions in order.

**Inputs:** `k`: the index of the pair, from 0 to 2^64 - 1. It has no unit.

**Result:** two heap sizes in tokens, the smaller first. The index 0 gives (0, 0).

**It fails when:** the larger heap does not fit in 64 bits (`NO_VALUE`).

**PHP:** `Pair wythoffPair(int $k)`.

### isWythoffPPosition

**In plain words:** Tells you if the player to move loses at Wythoff's game. Use it to check a position.

**Inputs:** `a` and `b`: the two heap sizes in tokens, each from 0 to 2^64 - 1. The order does not matter.

**Result:** true when the player to move loses. The position (0, 0) gives true.

**It fails when:** it never fails.

**PHP:** `bool isWythoffPPosition(int $a, int $b)`.

### wythoffWinningMove

**In plain words:** Tells you what heap sizes to leave so that you win at Wythoff's game. A move takes tokens from one heap, or the same number from both.

**Inputs:** `a` and `b`: the two heap sizes in tokens, each from 0 to 2^64 - 1.

**Result:** the new heap sizes, in the same order as the input. The result is nothing when the position is already losing.

**It fails when:** it never fails.

**PHP:** `Pair wythoffWinningMove(int $a, int $b)`.

### thermographOfNumber

**In plain words:** Builds the thermograph of a surreal number. Use it as a base to build the thermograph of a game.

**Inputs:** `x`: a dyadic rational.

**Result:** a `Thermograph`. A whole number has temperature -1. Another number `m / 2^k` has temperature -1 / 2^k.

**It fails when:** a coordinate does not fit a dyadic rational, or a wall needs more than 32 points (`NO_VALUE`).

**PHP:** `Thermograph thermographOfNumber(Dyadic $x)`.

### mast

**In plain words:** Gives the mean value of a game. Use it to see how much a game is worth on average.

**Inputs:** a `Thermograph`.

**Result:** the value of the mast, a dyadic rational. It is not a temperature.

**It fails when:** it never fails.

**PHP:** `$graph->mast`.

### temperature

**In plain words:** Gives the temperature of a game. This is the point where the two walls meet.

**Inputs:** a `Thermograph`.

**Result:** the temperature, a dyadic rational. It can be negative.

**It fails when:** it never fails.

**PHP:** `$graph->temperature`.

### left

**In plain words:** Gives the points of the left wall. Use it to draw the thermograph.

**Inputs:** a `Thermograph`.

**Result:** a list of pairs (temperature, value). There are at most 32 pairs.

**It fails when:** it never fails.

**PHP:** `$graph->left` (a list of `Point`).

### right

**In plain words:** Gives the points of the right wall. Use it to draw the thermograph.

**Inputs:** a `Thermograph`.

**Result:** a list of pairs (temperature, value). There are at most 32 pairs.

**It fails when:** it never fails.

**PHP:** `$graph->right` (a list of `Point`).

### errorKind

**PHP:** `ErrorKind errorKind(int $code)`. Decodes a C status to its enum.
The diagnostic has no unit.

### errorKindName

**PHP:** `string errorKindName(int $code)`. Gives the C category name for a diagnostic.

### version

**PHP:** `string version()`. Gives the loaded C library version. No input or unit.

## Release notes

### 0.1.2

- PHP 8.2 package over the C library with FFI.
- Exact readonly results, one exception class with the C error detail, and a loader with three places.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
