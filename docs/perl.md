# Math::RiceMath::Cgt, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-cgt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cgt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cgt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cgt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cgt/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cgt/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cgt/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cgt/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cgt/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-cgt/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cgt/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cgt/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cgt/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-cgt/blob/main/cobol/README.md)

`ricemath-cgt` is a library of exact answers for two-player games with no luck. In these games, two players take turns, and the player who cannot move loses. Think of a pile of coins: each player takes some coins in turn, and the one who takes the last coin wins. The library tells you who wins, which move to play, and what value a position has. It never rounds a result. When the library cannot give an exact answer, it says so and does not guess. Game designers, puzzle makers, students and researchers use it. For example, take three piles of 3, 4 and 5 coins. Call `nim_winning_move` with the list `[3, 4, 5]`. It tells you to reduce the first pile to 1 coin, and then the other player is in a losing position.

This page is for the Perl dist `Math::RiceMath::Cgt` (version 0.1.2). It is pure Perl: it needs no compiler, no C library and no XS. It has the same functions as the Rust crate `ricemath-cgt`.

## Install

Install the release from CPAN:

```sh
cpanm Math::RiceMath::Cgt
```

See [Math::RiceMath::Cgt on MetaCPAN](https://metacpan.org/pod/Math::RiceMath::Cgt).

You can also build it from a checkout of the repository:

```sh
git clone https://github.com/ricemath/ricemath-cgt
cd ricemath-cgt/perl
perl Makefile.PL
make
make test
```

To use the code without an install, run `perl -Iricemath-cgt/perl/lib script.pl`.

- **Supported versions:** Perl 5.20 or later. The dist needs no module outside the Perl core. The tests use `Test2::V0`.
- **Supported platforms:** each platform that has Perl 5.20 or later. The dist is pure Perl.
- **Import line:** `use Math::RiceMath::Cgt qw(nim_product wythoff_pair);`. Each function is also in its own module, for example `Math::RiceMath::Cgt::Nim`.

## Quick start

Program 1 gets a result. It prints a nim product and a winning move:

```perl
use strict;
use warnings;

use Math::RiceMath::Cgt qw(nim_product nim_winning_move);

print 'nim_product(3, 7) = ', nim_product( 3, 7 ), "\n";
my $move = nim_winning_move( [ 3, 4, 5 ] );
print "nim_winning_move([3, 4, 5]) = [@{$move}]\n";
```

```text
nim_product(3, 7) = 14
nim_winning_move([3, 4, 5]) = [0 1]
```

Program 2 shows an error. The nimber 0 has no inverse, so `nim_inverse(0)` throws an error object:

```perl
use strict;
use warnings;

use Math::RiceMath::Cgt qw(nim_inverse);

my $ok = eval { nim_inverse(0); 1 };
if ( !$ok ) {
    my $error = $@;
    if ( ref $error && $error->isa('Math::RiceMath::Cgt::Error::InvalidInput') ) {
        print 'caught: ', $error->name, ' - ', $error->reason, "\n";
    }
}
```

```text
caught: a - the nimber 0 has no inverse
```

## Functions

Every function is exported on request by `Math::RiceMath::Cgt` (`@EXPORT_OK`). Nimbers and game values have no unit. Heap sizes count tokens. Indexes start at 0. A "heap" is an unsigned 64-bit integer. A "heaps" argument is an array reference of heaps. A function with an `$out` argument writes into that array reference. Each name in the table links to its section.

| Name | Use |
|---|---|
| [`nim_product`](#nim_product), [`nim_square`](#nim_square), [`nim_power`](#nim_power), [`nim_inverse`](#nim_inverse), [`nim_sqrt`](#nim_sqrt) | Nimber arithmetic |
| [`nim_trace`](#nim_trace), [`nim_order`](#nim_order), [`nim_discrete_log`](#nim_discrete_log), [`nim_is_primitive`](#nim_is_primitive) | Nimber field functions |
| [`nim_product_128`](#nim_product_128), [`nim_square_128`](#nim_square_128), [`nim_power_128`](#nim_power_128), [`nim_inverse_128`](#nim_inverse_128) | Nimber arithmetic on 128 bits |
| [`nim_winning_move`](#nim_winning_move), [`misere_nim_is_p_position`](#misere_nim_is_p_position), [`moore_nim_is_p_position`](#moore_nim_is_p_position) | Nim positions |
| [`staircase_nim_winning_move`](#staircase_nim_winning_move), [`lasker_nim_grundy`](#lasker_nim_grundy), [`lasker_nim_is_p_position`](#lasker_nim_is_p_position) | Nim variants |
| [`subtraction_grundy`](#subtraction_grundy), [`subtraction_period`](#subtraction_period) | Subtraction games |
| [`octal_grundy`](#octal_grundy), [`octal_period`](#octal_period), [`hex_grundy`](#hex_grundy) | Octal and hexadecimal games |
| [`birthday`](#birthday), [`simplest_between`](#simplest_between), [`sign_expansion`](#sign_expansion), [`from_sign_expansion`](#from_sign_expansion), [`canonical_options`](#canonical_options) | Surreal numbers |
| [`blue_red_string_value`](#blue_red_string_value), [`green_tree_value`](#green_tree_value), [`green_graph_value`](#green_graph_value) | Hackenbush |
| [`wythoff_pair`](#wythoff_pair), [`is_wythoff_p_position`](#is_wythoff_p_position), [`wythoff_winning_move`](#wythoff_winning_move) | Wythoff's game |
| [`thermograph_of_number`](#thermograph_of_number), [`thermograph`](#thermograph), [`mast`](#mast), [`temperature`](#temperature), [`left_wall`](#left_wall), [`right_wall`](#right_wall) | Thermographs |
| [`Math::RiceMath::Cgt::Dyadic->new`](#mathricemathcgtdyadic-new), [`Math::RiceMath::Cgt::Dyadic->from_int`](#mathricemathcgtdyadic-from_int), [`Math::RiceMath::Cgt::Dyadic->from_string`](#mathricemathcgtdyadic-from_string) | Exact fractions |

### `nim_product`

- **In plain words:** Multiplies two nimbers by the nimber rules. Use it when you work with Grundy values and need the nimber product of two values.
- **Call:** `my $p = nim_product( $a, $b );` (module `Math::RiceMath::Cgt`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | integer | none | a nimber | 0 to 2^64 - 1 |
| `b` | integer | none | a nimber | 0 to 2^64 - 1 |

- **Result:** an integer: the nim product. It has no unit.
- **Errors:** This function gives no error.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(nim_product);
print nim_product( 3, 7 ), "\n";
```

```text
14
```

- **Method:** It splits each number in two halves and multiplies the halves with the nimber rules.

### `nim_square`

- **In plain words:** Gives the nim product of a nimber with itself. Use it when you need `a` times `a` under the nimber rules.
- **Call:** `my $s = nim_square($a);` (module `Math::RiceMath::Cgt`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | integer | none | a nimber | 0 to 2^64 - 1 |

- **Result:** an integer: the nim square.
- **Errors:** This function gives no error.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(nim_square);
print nim_square(5), "\n";
```

```text
7
```

- **Method:** It calls the nim product with the same number twice.

### `nim_power`

- **In plain words:** Multiplies a nimber by itself `e` times under the nimber rules. Use it for repeated nimber products.
- **Call:** `my $p = nim_power( $a, $e );` (module `Math::RiceMath::Cgt`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | integer | none | a nimber | 0 to 2^64 - 1 |
| `e` | integer | none | the exponent | 0 to 2^64 - 1 |

- **Result:** an integer: the nim power.
- **Errors:** This function gives no error.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(nim_power);
print nim_power( 3, 5 ), "\n";
```

```text
2
```

- **Method:** It squares and multiplies along the bits of the exponent.

### `nim_inverse`

- **In plain words:** Finds the nimber that gives 1 when you multiply it with `a`. Use it to divide in nimber arithmetic.
- **Call:** `my $x = nim_inverse($a);` (module `Math::RiceMath::Cgt`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | integer | none | a nimber | 1 to 2^64 - 1 |

- **Result:** an integer: the inverse nimber.
- **Errors:** It fails when `a` is 0. The error is `InvalidInput` (class `Math::RiceMath::Cgt::Error::InvalidInput`) for `a`. For `InvalidInput`, correct the input that the error names. Catch the error with `eval` and test its class with `isa`.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(nim_inverse);
print nim_inverse(3), "\n";
```

```text
2
```

- **Method:** It raises `a` to the power 2^64 - 2.

### `nim_sqrt`

- **In plain words:** Finds the square root of a nimber. Every nimber has exactly one square root, so you can always ask.
- **Call:** `my $r = nim_sqrt($a);` (module `Math::RiceMath::Cgt`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | integer | none | a nimber | 0 to 2^64 - 1 |

- **Result:** an integer: the square root nimber.
- **Errors:** This function gives no error.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(nim_sqrt);
print nim_sqrt(5), "\n";
```

```text
6
```

- **Method:** It raises `a` to the power 2^63, which undoes squaring.

### `nim_trace`

- **In plain words:** Reduces a nimber to a single bit, 0 or 1. Use it when you study the structure of the nimber field.
- **Call:** `my $t = nim_trace($a);` (module `Math::RiceMath::Cgt`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | integer | none | a nimber | 0 to 2^64 - 1 |

- **Result:** an integer: 0 or 1.
- **Errors:** This function gives no error.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(nim_trace);
print nim_trace(5), "\n";
```

```text
0
```

- **Method:** It adds (XOR) the 64 powers `a`, `a` squared, `a` to the power 4, and so on.

### `nim_order`

- **In plain words:** Tells you how many times you must multiply a nimber by itself to get 1. Use it to learn how large the cycle of a nimber is.
- **Call:** `my $n = nim_order($a);` (module `Math::RiceMath::Cgt`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | integer | none | a nimber | 1 to 2^64 - 1 |

- **Result:** an integer: the smallest exponent `e` above 0 with `$a` to the power `e` equal to 1.
- **Errors:** It fails when `a` is 0. The error is `InvalidInput` (class `Math::RiceMath::Cgt::Error::InvalidInput`) for `a`. For `InvalidInput`, correct the input that the error names. Catch the error with `eval` and test its class with `isa`.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(nim_order);
print nim_order(3), "\n";
```

```text
3
```

- **Method:** It starts from 2^64 - 1 and removes each prime factor that is not needed.

### `nim_discrete_log`

- **In plain words:** Finds the exponent that turns one nimber into another. Use it when you know `base` and the target `a`, and you want the power.
- **Call:** `my $e = nim_discrete_log( $base, $a );` (module `Math::RiceMath::Cgt`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `base` | integer | none | a nimber | 1 to 2^64 - 1 |
| `a` | integer | none | a nimber | 1 to 2^64 - 1 |

- **Result:** an integer: the smallest exponent `e`, 0 or more, with `$base` to the power `e` equal to `$a`.
- **Errors:** It fails when `base` or `a` is 0 (`InvalidInput` (class `Math::RiceMath::Cgt::Error::InvalidInput`)), or `a` is not a power of `base` (`NoValue` (class `Math::RiceMath::Cgt::Error::NoValue`)). For `InvalidInput`, correct the input that the error names. For `NoValue`, use inputs that give a smaller result. Catch the error with `eval` and test its class with `isa`.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(nim_discrete_log);
print nim_discrete_log( 2, 3 ), "\n";
```

```text
2
```

- **Method:** It solves the problem in each small prime part of the group order and joins the parts.

### `nim_is_primitive`

- **In plain words:** Tells you if a nimber makes all other non-zero nimbers when you take its powers. Use it to find a good base for `nim_discrete_log`.
- **Call:** `my $yes = nim_is_primitive($a);` (module `Math::RiceMath::Cgt`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | integer | none | a nimber | 0 to 2^64 - 1 |

- **Result:** an integer: 1 for true, 0 for false. The number 0 gives 0.
- **Errors:** This function gives no error.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(nim_is_primitive);
print nim_is_primitive(2), "\n";
```

```text
0
```

- **Method:** It checks that the order of `a` is 2^64 - 1.

### `nim_product_128`

- **In plain words:** Multiplies two large nimbers by the nimber rules. Use it when 64 bits are not enough.
- **Call:** `my $p = nim_product_128( $a, $b );` (module `Math::RiceMath::Cgt`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | integer, decimal string or `Math::BigInt` | none | a nimber | 0 to 2^128 - 1 |
| `b` | integer, decimal string or `Math::BigInt` | none | a nimber | 0 to 2^128 - 1 |

- **Result:** a `Math::BigInt`: the nim product.
- **Errors:** This function gives no error.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(nim_product_128);
print nim_product_128( '18446744073709551616', 3 ), "\n";
```

```text
55340232221128654848
```

- **Method:** It splits each number in two 64-bit halves and uses the nimber rules on the halves.

### `nim_square_128`

- **In plain words:** Gives the nim square of a large nimber. Use it when 64 bits are not enough.
- **Call:** `my $s = nim_square_128($a);` (module `Math::RiceMath::Cgt`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | integer, decimal string or `Math::BigInt` | none | a nimber | 0 to 2^128 - 1 |

- **Result:** a `Math::BigInt`: the nim square.
- **Errors:** This function gives no error.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(nim_square_128);
print nim_square_128(5), "\n";
```

```text
7
```

- **Method:** It takes the nim product of the number with itself.

### `nim_power_128`

- **In plain words:** Raises a large nimber to a power. Use it when 64 bits are not enough.
- **Call:** `my $p = nim_power_128( $a, $e );` (module `Math::RiceMath::Cgt`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | integer, decimal string or `Math::BigInt` | none | a nimber | 0 to 2^128 - 1 |
| `e` | integer, decimal string or `Math::BigInt` | none | the exponent | 0 to 2^128 - 1 |

- **Result:** a `Math::BigInt`: the nim power.
- **Errors:** This function gives no error.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(nim_power_128);
print nim_power_128( 3, 5 ), "\n";
```

```text
2
```

- **Method:** It squares and multiplies along the bits of the exponent.

### `nim_inverse_128`

- **In plain words:** Finds the inverse of a large nimber. Use it to divide when 64 bits are not enough.
- **Call:** `my $x = nim_inverse_128($a);` (module `Math::RiceMath::Cgt`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | integer, decimal string or `Math::BigInt` | none | a nimber | 1 to 2^128 - 1 |

- **Result:** a `Math::BigInt`: the inverse nimber.
- **Errors:** It fails when `a` is 0. The error is `InvalidInput` (class `Math::RiceMath::Cgt::Error::InvalidInput`) for `a`. For `InvalidInput`, correct the input that the error names. Catch the error with `eval` and test its class with `isa`.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(nim_inverse_128);
print nim_inverse_128(3), "\n";
```

```text
2
```

- **Method:** It raises `a` to the power 2^128 - 2.

### `nim_winning_move`

- **In plain words:** Tells you which heap to reduce, and to what size, so that you win at nim. Use it when it is your turn and the last token wins.
- **Call:** `my $move = nim_winning_move($heaps);` (module `Math::RiceMath::Cgt`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `heaps` | array reference of integers | tokens | the heap sizes | each size 0 to 2^64 - 1; any length |

- **Result:** an array reference `[ index, new size ]`, or the empty list in a losing position.
- **Errors:** This function gives no error.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(nim_winning_move);
my $move = nim_winning_move( [ 3, 4, 5 ] );
print "@{$move}\n";
```

```text
0 1
```

- **Method:** It computes the nim sum and finds the first heap that can be reduced to cancel it.

### `misere_nim_is_p_position`

- **In plain words:** Tells you if the player to move loses at nim when the last token loses. Use it for the misere rule.
- **Call:** `my $lost = misere_nim_is_p_position($heaps);` (module `Math::RiceMath::Cgt`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `heaps` | array reference of integers | tokens | the heap sizes | each size 0 to 2^64 - 1; any length |

- **Result:** 1 when the player to move loses, 0 if not. An empty list gives 0.
- **Errors:** This function gives no error.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(misere_nim_is_p_position);
print misere_nim_is_p_position( [ 1, 1, 1 ] ), "\n";
```

```text
1
```

- **Method:** It uses Bouton's rule: when all heaps hold at most 1 token, an odd count of 1-heaps loses; if not, a nim sum of 0 loses.

### `moore_nim_is_p_position`

- **In plain words:** Tells you if the player to move loses at Moore's nim. In this game, a move can take tokens from up to `k` heaps at once.
- **Call:** `my $lost = moore_nim_is_p_position( $heaps, $k );` (module `Math::RiceMath::Cgt`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `heaps` | array reference of integers | tokens | the heap sizes | each size 0 to 2^64 - 1; any length |
| `k` | integer | heaps | how many heaps one move may touch | 1 to 2^32 - 1 |

- **Result:** 1 when the player to move loses, 0 if not. An empty list gives 1.
- **Errors:** It fails when `k` is 0. The error is `InvalidInput` (class `Math::RiceMath::Cgt::Error::InvalidInput`) for `k`. For `InvalidInput`, correct the input that the error names. Catch the error with `eval` and test its class with `isa`.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(moore_nim_is_p_position);
print moore_nim_is_p_position( [ 1, 2, 3 ], 2 ), "\n";
```

```text
0
```

- **Method:** It counts the 1-bits in each bit place over all heaps and checks that each count divides by `k + 1`.

### `staircase_nim_winning_move`

- **In plain words:** Tells you which move wins at staircase nim. In this game, coins sit on steps, and a move takes coins from a step to the step below.
- **Call:** `my $move = staircase_nim_winning_move($coins);` (module `Math::RiceMath::Cgt`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coins` | array reference of integers | coins | the coin counts; entry `i` is on step `i + 1` | each count 0 to 2^64 - 1; any length |

- **Result:** an array reference `[ step, coins moved ]`, or the empty list in a losing position.
- **Errors:** This function gives no error.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(staircase_nim_winning_move);
my $move = staircase_nim_winning_move( [ 3, 4, 5 ] );
print "@{$move}\n";
```

```text
1 2
```

- **Method:** It computes the nim sum of the coin counts on the odd steps and ignores the even steps.

### `lasker_nim_grundy`

- **In plain words:** Gives the Grundy value of one heap in Lasker's nim. In this game, a move takes tokens from a heap or splits a heap in two.
- **Call:** `my $g = lasker_nim_grundy($n);` (module `Math::RiceMath::Cgt`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | integer | tokens | the heap size | 0 to 2^64 - 1 |

- **Result:** an integer: the Grundy value. For the size 2^64 - 1 the result is 2^64 - 1.
- **Errors:** This function gives no error.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(lasker_nim_grundy);
print lasker_nim_grundy(7), "\n";
```

```text
8
```

- **Method:** It uses the size modulo 4: the value is `n` for 1 and 2, `n + 1` for 3, and `n - 1` for 0.

### `lasker_nim_is_p_position`

- **In plain words:** Tells you if the player to move loses at Lasker's nim. Use it to check a whole position.
- **Call:** `my $lost = lasker_nim_is_p_position($heaps);` (module `Math::RiceMath::Cgt`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `heaps` | array reference of integers | tokens | the heap sizes | each size 0 to 2^64 - 1; any length |

- **Result:** 1 when the player to move loses, 0 if not. An empty list gives 1.
- **Errors:** This function gives no error.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(lasker_nim_is_p_position);
print lasker_nim_is_p_position( [ 1, 2, 3 ] ), "\n";
```

```text
0
```

- **Method:** It checks that the nim sum of the Grundy values of the heaps is 0.

### `subtraction_grundy`

- **In plain words:** Gives the Grundy value of each heap size in a game where a move removes a number of tokens from a fixed list. Use it to find which heap sizes lose.
- **Call:** `subtraction_grundy( $set, $out );` (module `Math::RiceMath::Cgt`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `set` | array reference of integers | tokens | the allowed numbers of tokens to remove | not empty; strictly rising; each 1 to 64 |
| `out` | array reference | none | the list to fill; entry `n` gets the value for a heap of `n` tokens | can be empty |

- **Result:** 1. The array `$out` is filled. Each value is at most the length of `$set`.
- **Errors:** It fails when `set` is empty, not in strict order, has a repeat, or has a number outside 1 to 64 (`InvalidInput` (class `Math::RiceMath::Cgt::Error::InvalidInput`) for `set`). It also fails with `NoValue` (class `Math::RiceMath::Cgt::Error::NoValue`) when a value does not fit. For `InvalidInput`, correct the input that the error names. For `NoValue`, use inputs that give a smaller result. Catch the error with `eval` and test its class with `isa`.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(subtraction_grundy);
my @grundy = (0) x 8;
subtraction_grundy( [ 1, 3, 4 ], \@grundy );
print "@grundy\n";
```

```text
0 1 0 1 2 3 2 0
```

- **Method:** It computes each value as the mex of the values of the heaps that one move reaches.

### `subtraction_period`

- **In plain words:** Tells you when the Grundy values of a subtraction game start to repeat and how long the repeating part is. Use it to describe all heap sizes at once.
- **Call:** `my $r = subtraction_period($set);` (module `Math::RiceMath::Cgt`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `set` | array reference of integers | tokens | the allowed numbers of tokens to remove | not empty; strictly rising; each 1 to 64 |

- **Result:** an array reference `[ preperiod, period ]`. Both numbers count heap sizes.
- **Errors:** It fails when `set` is not valid (`InvalidInput` (class `Math::RiceMath::Cgt::Error::InvalidInput`) for `set`). It fails with `NoValue` (class `Math::RiceMath::Cgt::Error::NoValue`) when the search takes more than 2^24 steps. For `InvalidInput`, correct the input that the error names. For `NoValue`, use inputs that give a smaller result. Catch the error with `eval` and test its class with `isa`.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(subtraction_period);
my $r = subtraction_period( [ 1, 3, 4 ] );
print "@{$r}\n";
```

```text
0 7
```

- **Method:** It follows the sequence in a window of fixed width until a window repeats.

### `octal_grundy`

- **In plain words:** Gives the Grundy value of each heap size in an octal game. Use it when a rule code such as `0.77` describes the game.
- **Call:** `octal_grundy( $code, $out );` (module `Math::RiceMath::Cgt`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `code` | string | none | the game code, for example `0.77` | `0.` then 1 to 32 digits from 0 to 7; the last digit is not 0 |
| `out` | array reference | none | the list to fill; entry `n` gets the value for a heap of `n` tokens | can be empty |

- **Result:** The array `$out` is filled.
- **Errors:** It fails when the code has no `0.` start, has a wrong number of digits, has a wrong digit, or ends in 0 (`InvalidInput` (class `Math::RiceMath::Cgt::Error::InvalidInput`) for `code`). It fails with `NoValue` (class `Math::RiceMath::Cgt::Error::NoValue`) when a value reaches 8192. For `InvalidInput`, correct the input that the error names. For `NoValue`, use inputs that give a smaller result. Catch the error with `eval` and test its class with `isa`.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(octal_grundy);
my @out = (0) x 8;
octal_grundy( '0.77', \@out );
print "@out\n";
```

```text
0 1 2 3 1 4 3 2
```

- **Method:** It computes each value as the mex of the values of the positions that the code allows.

### `octal_period`

- **In plain words:** Fills in the Grundy values and tells you when they start to repeat, if the list is long enough to prove it. Use it to find the repeat of an octal game.
- **Call:** `my $r = octal_period( $code, $out );` (module `Math::RiceMath::Cgt`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `code` | string | none | the game code, as for `octal_grundy` | as for `octal_grundy` |
| `out` | array reference | none | the list to fill; a longer list gives more proof | can be empty |

- **Result:** an array reference `[ preperiod, period ]`, or the empty list when the list is too short to prove a repeat. The empty list does not prove that no repeat exists.
- **Errors:** It fails when the code is not valid (`InvalidInput` (class `Math::RiceMath::Cgt::Error::InvalidInput`) for `code`), or a value reaches 8192 (`NoValue` (class `Math::RiceMath::Cgt::Error::NoValue`)). For `InvalidInput`, correct the input that the error names. For `NoValue`, use inputs that give a smaller result. Catch the error with `eval` and test its class with `isa`.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(octal_period);
my @out = (0) x 200;
my $r = octal_period( '0.77', \@out );
print "@{$r}\n";
```

```text
71 12
```

- **Method:** It fills the list and looks for the smallest repeat that the octal periodicity theorem proves.

### `hex_grundy`

- **In plain words:** Gives the Grundy value of each heap size in a hexadecimal game. These games also allow a heap to split in three.
- **Call:** `hex_grundy( $code, $out );` (module `Math::RiceMath::Cgt`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `code` | string | none | the game code, for example `4.7` | `d0.` with `d0` one of `0`, `4`, `8`, `c`, then 1 to 32 lowercase hexadecimal digits; the last digit is not 0, except a single `0` when `d0` is not `0` |
| `out` | array reference | none | the list to fill; entry `n` gets the value for a heap of `n` tokens | can be empty |

- **Result:** The array `$out` is filled.
- **Errors:** It fails when the code is not valid (`InvalidInput` (class `Math::RiceMath::Cgt::Error::InvalidInput`) for `code`), or a value reaches 8192 (`NoValue` (class `Math::RiceMath::Cgt::Error::NoValue`)). For `InvalidInput`, correct the input that the error names. For `NoValue`, use inputs that give a smaller result. Catch the error with `eval` and test its class with `isa`.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(hex_grundy);
my @out = (0) x 8;
hex_grundy( '4.7', \@out );
print "@out\n";
```

```text
0 1 2 1 2 1 2 1
```

- **Method:** It computes each value as the mex of the values of the positions that the code allows.

### `birthday`

- **In plain words:** Tells you on which day a surreal number is made. A small number is made early. Use it to size the list for `sign_expansion`.
- **Call:** `my $days = birthday($x);` (module `Math::RiceMath::Cgt`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Math::RiceMath::Cgt::Dyadic` object | none | a dyadic rational `m / 2^k` | `m` a 64-bit signed integer; `k` 0 to 62 |

- **Result:** an integer: the birthday, a whole number of days. Zero has birthday 0.
- **Errors:** This function gives no error.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(birthday);
use Math::RiceMath::Cgt::Dyadic;
my $x = Math::RiceMath::Cgt::Dyadic->new( 3, 2 );
print birthday($x), "\n";
```

```text
3
```

- **Method:** An integer has its absolute value as birthday; any other number has the floor of its absolute value, plus 1, plus `k`.

### `simplest_between`

- **In plain words:** Finds the simplest surreal number between two bounds. Use it when you know an open range and want the number that is made first.
- **Call:** `my $x = simplest_between( $lo, $hi );` (module `Math::RiceMath::Cgt`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lo` | Dyadic object or `undef` | none | the lower bound; `nil` (`undef`) for no bound | below `hi` when both exist |
| `hi` | Dyadic object or `undef` | none | the upper bound; `nil` (`undef`) for no bound | above `lo` when both exist |

- **Result:** a Dyadic object: the number with the smallest birthday strictly between the bounds. With no bounds the result is 0.
- **Errors:** It fails when both bounds exist and `lo` is not below `hi` (`InvalidInput` (class `Math::RiceMath::Cgt::Error::InvalidInput`) for `hi`). It fails with `NoValue` (class `Math::RiceMath::Cgt::Error::NoValue`) when the answer does not fit a dyadic rational. For `InvalidInput`, correct the input that the error names. For `NoValue`, use inputs that give a smaller result. Catch the error with `eval` and test its class with `isa`.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(simplest_between);
use Math::RiceMath::Cgt::Dyadic;
my $lo = Math::RiceMath::Cgt::Dyadic->from_int(1);
my $hi = Math::RiceMath::Cgt::Dyadic->from_int(2);
print simplest_between( $lo, $hi ), "\n";
```

```text
3/2
```

- **Method:** It searches the integers and then the halves, quarters and so on, until a number lies in the range.

### `sign_expansion`

- **In plain words:** Writes a surreal number as a path of up and down steps from 0. Use it to see the number as a list of signs.
- **Call:** `my $n = sign_expansion( $x, $out );` (module `Math::RiceMath::Cgt`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Math::RiceMath::Cgt::Dyadic` object | none | a dyadic rational `m / 2^k` | `m` a 64-bit signed integer; `k` 0 to 62 |
| `out` | array reference | none | the list of signs to fill | at least `birthday(x)` places |

- **Result:** an integer: the count of signs written. The signs are +1 or -1.
- **Errors:** It fails when `out` is too short (`InvalidInput` (class `Math::RiceMath::Cgt::Error::InvalidInput`) for `out`). Nothing is written then. For `InvalidInput`, correct the input that the error names. Catch the error with `eval` and test its class with `isa`.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(sign_expansion);
use Math::RiceMath::Cgt::Dyadic;
my $x = Math::RiceMath::Cgt::Dyadic->new( 3, 2 );
my @out = (0) x 8;
my $n = sign_expansion( $x, \@out );
print "@out[0 .. $n - 1]\n";
```

```text
1 -1 1
```

- **Method:** It walks from 0 to `x` in the tree of surreal numbers and records each step.

### `from_sign_expansion`

- **In plain words:** Turns a path of up and down steps back into a surreal number. Use it to read a list of signs.
- **Call:** `my $x = from_sign_expansion($signs);` (module `Math::RiceMath::Cgt`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `signs` | array reference of 1 and -1 | none | the path of signs | each +1 or -1; any length; an empty list means 0 |

- **Result:** a Dyadic object: the number at the end of the path.
- **Errors:** It fails when an entry is not +1 or -1 (`InvalidInput` (class `Math::RiceMath::Cgt::Error::InvalidInput`) for `signs`). It fails with `NoValue` (class `Math::RiceMath::Cgt::Error::NoValue`) when the result does not fit a dyadic rational. For `InvalidInput`, correct the input that the error names. For `NoValue`, use inputs that give a smaller result. Catch the error with `eval` and test its class with `isa`.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(from_sign_expansion);
print from_sign_expansion( [ 1, 1, -1 ] ), "\n";
```

```text
3/2
```

- **Method:** It walks from 0 in the tree of surreal numbers and follows each sign.

### `canonical_options`

- **In plain words:** Gives the left and right options that build a surreal number in its simplest form. Use it to see which two numbers make `x`.
- **Call:** `my ( $left, $right ) = canonical_options($x);` (module `Math::RiceMath::Cgt`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Math::RiceMath::Cgt::Dyadic` object | none | a dyadic rational `m / 2^k` | `m` a 64-bit signed integer; `k` 0 to 62 |

- **Result:** a list `( $left, $right )`. Each side is a Dyadic object or `undef`. Zero has no options. A whole number has only the option toward zero.
- **Errors:** This function gives no error.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(canonical_options);
use Math::RiceMath::Cgt::Dyadic;
my $x = Math::RiceMath::Cgt::Dyadic->new( 3, 2 );
my ( $left, $right ) = canonical_options($x);
print "$left $right\n";
```

```text
1/2 1
```

- **Method:** For `m / 2^k` with `k` at least 1, the options are `x` minus `1 / 2^k` and `x` plus `1 / 2^k`.

### `blue_red_string_value`

- **In plain words:** Gives the value of a stalk of blue and red edges. Blue edges help the left player. Red edges help the right player.
- **Call:** `my $x = blue_red_string_value($blue);` (module `Math::RiceMath::Cgt`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `blue` | array reference of booleans | none | the edges from the ground up; true is blue, false is red | can be empty |

- **Result:** a Dyadic object: the exact value. An empty list gives 0.
- **Errors:** It fails when the value does not fit a dyadic rational (`NoValue` (class `Math::RiceMath::Cgt::Error::NoValue`)). For `NoValue`, use inputs that give a smaller result. Catch the error with `eval` and test its class with `isa`.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(blue_red_string_value);
print blue_red_string_value( [ 1, 1, 0 ] ), "\n";
```

```text
3/2
```

- **Method:** It uses Berlekamp's rule: the first run of one colour counts whole, and each later edge counts half as much as the one before.

### `green_tree_value`

- **In plain words:** Gives the nimber of a green tree. Both players may cut any edge of a green tree. Use it to find who wins.
- **Call:** `my $v = green_tree_value($parent);` (module `Math::RiceMath::Cgt`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `parent` | array reference of integers | none | one entry for each edge; vertex 0 is the ground; entry `i - 1` is the parent of vertex `i` | each parent is below its vertex; at most 256 edges |

- **Result:** an integer: the nimber of the tree. An empty list gives 0.
- **Errors:** It fails when a parent index is not below its vertex, or there are more than 256 edges (`InvalidInput` (class `Math::RiceMath::Cgt::Error::InvalidInput`) for `parent`). It fails with `NoValue` (class `Math::RiceMath::Cgt::Error::NoValue`) when a value does not fit. For `InvalidInput`, correct the input that the error names. For `NoValue`, use inputs that give a smaller result. Catch the error with `eval` and test its class with `isa`.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(green_tree_value);
print green_tree_value( [ 0, 0, 1 ] ), "\n";
```

```text
3
```

- **Method:** It uses the colon principle: the value of a vertex is the nim sum of the values of its children, each plus 1.

### `green_graph_value`

- **In plain words:** Gives the nimber of a green drawing that may have loops and cycles. Use it when the picture is not a tree.
- **Call:** `my $v = green_graph_value($edges);` (module `Math::RiceMath::Cgt`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `edges` | array reference of pairs of integers | none | the edges as pairs of vertex labels; label 0 is the ground | labels 0 to 256; at most 256 edges |

- **Result:** an integer: the nimber of the drawing. An empty list gives 0.
- **Errors:** It fails when there are more than 256 edges or a label is above 256 (`InvalidInput` (class `Math::RiceMath::Cgt::Error::InvalidInput`) for `edges`). It fails with `NoValue` (class `Math::RiceMath::Cgt::Error::NoValue`) on overflow. For `InvalidInput`, correct the input that the error names. For `NoValue`, use inputs that give a smaller result. Catch the error with `eval` and test its class with `isa`.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(green_graph_value);
print green_graph_value( [ [ 0, 1 ], [ 1, 2 ], [ 2, 0 ] ] ), "\n";
```

```text
1
```

- **Method:** It finds the bridges of the drawing, fuses the other parts, and uses the colon principle.

### `wythoff_pair`

- **In plain words:** Gives the `k`-th losing position of Wythoff's game. Use it to list all losing positions in order.
- **Call:** `my ( $a, $b ) = wythoff_pair($k);` (module `Math::RiceMath::Cgt`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | integer | none | the index of the pair | 0 to 2^64 - 1 |

- **Result:** a list `( $a, $b )` of two heap sizes in tokens, the smaller first. The index 0 gives (0, 0).
- **Errors:** It fails when the larger heap does not fit in 64 bits (`NoValue` (class `Math::RiceMath::Cgt::Error::NoValue`)). For `NoValue`, use inputs that give a smaller result. Catch the error with `eval` and test its class with `isa`.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(wythoff_pair);
my @pair = wythoff_pair(2);
print "@pair\n";
```

```text
3 5
```

- **Method:** The smaller heap is `k` times the golden ratio, rounded down. The larger heap is the smaller one plus `k`.

### `is_wythoff_p_position`

- **In plain words:** Tells you if the player to move loses at Wythoff's game. Use it to check a position.
- **Call:** `my $lost = is_wythoff_p_position( $a, $b );` (module `Math::RiceMath::Cgt`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | integer | tokens | the size of the first heap | 0 to 2^64 - 1 |
| `b` | integer | tokens | the size of the second heap | 0 to 2^64 - 1 |

- **Result:** 1 when the player to move loses, 0 if not. The position (0, 0) gives 1.
- **Errors:** This function gives no error.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(is_wythoff_p_position);
print is_wythoff_p_position( 3, 5 ), "\n";
```

```text
1
```

- **Method:** It checks if the pair is one of the pairs from `wythoff_pair`.

### `wythoff_winning_move`

- **In plain words:** Tells you what heap sizes to leave so that you win at Wythoff's game. A move takes tokens from one heap, or the same number from both.
- **Call:** `my ( $x, $y ) = wythoff_winning_move( $a, $b );` (module `Math::RiceMath::Cgt`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | integer | tokens | the size of the first heap | 0 to 2^64 - 1 |
| `b` | integer | tokens | the size of the second heap | 0 to 2^64 - 1 |

- **Result:** a list `( $x, $y )` of the new heap sizes in the order of the input, or the empty list when the position is already losing.
- **Errors:** This function gives no error.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(wythoff_winning_move);
my @move = wythoff_winning_move( 4, 9 );
print "@move\n";
```

```text
4 7
```

- **Method:** It finds a losing position that one move can reach, and it keeps the most tokens.

### `thermograph_of_number`

- **In plain words:** Builds the thermograph of a surreal number. Use it as a base to build the thermograph of a game.
- **Call:** `my $g = thermograph_of_number($x);` (module `Math::RiceMath::Cgt`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Math::RiceMath::Cgt::Dyadic` object | none | a dyadic rational `m / 2^k` | `m` a 64-bit signed integer; `k` 0 to 62 |

- **Result:** a thermograph object.
- **Errors:** It fails when a coordinate does not fit a dyadic rational, or a wall needs more than 32 points (`NoValue` (class `Math::RiceMath::Cgt::Error::NoValue`)). For `NoValue`, use inputs that give a smaller result. Catch the error with `eval` and test its class with `isa`.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(thermograph_of_number);
use Math::RiceMath::Cgt::Dyadic;
use Math::RiceMath::Cgt::Thermograph;
my $x = Math::RiceMath::Cgt::Dyadic->new( 3, 2 );
my $g = thermograph_of_number($x);
print $g->mast, ' ', $g->temperature, "\n";
```

```text
3/4 -1/4
```

- **Method:** It builds two vertical walls at the value of the number.

### `thermograph`

- **In plain words:** Builds the thermograph of a game from the thermographs of its left and right options. Use it to find the mean value and the temperature of a game.
- **Call:** `my $g = thermograph( $left, $right );` (module `Math::RiceMath::Cgt`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `left` | array reference of thermograph objects | none | the thermographs of the Left options | not empty |
| `right` | array reference of thermograph objects | none | the thermographs of the Right options | not empty |

- **Result:** a thermograph object.
- **Errors:** It fails when a list is empty (`InvalidInput` (class `Math::RiceMath::Cgt::Error::InvalidInput`) for `left`, then `right`). It fails with `NoValue` (class `Math::RiceMath::Cgt::Error::NoValue`) when the game hides a number (for example `{-5 | 5}`), a wall needs more than 32 points, or a value does not fit. For `InvalidInput`, correct the input that the error names. For `NoValue`, use inputs that give a smaller result. Catch the error with `eval` and test its class with `isa`.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(thermograph_of_number thermograph);
use Math::RiceMath::Cgt::Dyadic;
use Math::RiceMath::Cgt::Thermograph;
my $zero = thermograph_of_number( Math::RiceMath::Cgt::Dyadic->from_int(0) );
my $g = thermograph( [$zero], [$zero] );
print $g->mast, ' ', $g->temperature, "\n";
```

```text
0 0
```

- **Method:** It takes the best left walls and the best right walls of the options and follows them until they meet.

### `mast`

- **In plain words:** Gives the mean value of a game. Use it to see how much a game is worth on average.
- **Call:** `my $mast = $g->mast;` (module `Math::RiceMath::Cgt::Thermograph`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | thermograph object | none | the thermograph that you ask | none |

- **Result:** a Dyadic object: the mast value.
- **Errors:** This function gives no error.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(thermograph_of_number);
use Math::RiceMath::Cgt::Dyadic;
use Math::RiceMath::Cgt::Thermograph;
my $x = Math::RiceMath::Cgt::Dyadic->new( 3, 2 );
my $g = thermograph_of_number($x);
print $g->mast, "\n";
```

```text
3/4
```

- **Method:** It reads the value that is stored in the thermograph.

### `temperature`

- **In plain words:** Gives the temperature of a game. This is the point where the two walls meet.
- **Call:** `my $temp = $g->temperature;` (module `Math::RiceMath::Cgt::Thermograph`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | thermograph object | none | the thermograph that you ask | none |

- **Result:** a Dyadic object: the temperature. It can be negative.
- **Errors:** This function gives no error.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(thermograph_of_number);
use Math::RiceMath::Cgt::Dyadic;
use Math::RiceMath::Cgt::Thermograph;
my $x = Math::RiceMath::Cgt::Dyadic->new( 3, 2 );
my $g = thermograph_of_number($x);
print $g->temperature, "\n";
```

```text
-1/4
```

- **Method:** It reads the value that is stored in the thermograph.

### `left_wall`

- **In plain words:** Gives the points of the left wall. Use it to draw the thermograph.
- **Call:** `my $wall = $g->left_wall;` (module `Math::RiceMath::Cgt::Thermograph`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | thermograph object | none | the thermograph that you ask | none |

- **Result:** an array reference of points. Each point is an array reference `[ temperature, value ]` of Dyadic objects. There are at most 32 points.
- **Errors:** This function gives no error.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(thermograph_of_number);
use Math::RiceMath::Cgt::Dyadic;
use Math::RiceMath::Cgt::Thermograph;
my $x = Math::RiceMath::Cgt::Dyadic->new( 3, 2 );
my $g = thermograph_of_number($x);
print scalar @{ $g->left_wall }, "\n";
```

```text
3
```

- **Method:** It reads the points that are stored in the thermograph.

### `right_wall`

- **In plain words:** Gives the points of the right wall. Use it to draw the thermograph.
- **Call:** `my $wall = $g->right_wall;` (module `Math::RiceMath::Cgt::Thermograph`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | thermograph object | none | the thermograph that you ask | none |

- **Result:** an array reference of points. Each point is an array reference `[ temperature, value ]` of Dyadic objects. There are at most 32 points.
- **Errors:** This function gives no error.
- **Example:**

```perl
use Math::RiceMath::Cgt qw(thermograph_of_number);
use Math::RiceMath::Cgt::Dyadic;
use Math::RiceMath::Cgt::Thermograph;
my $x = Math::RiceMath::Cgt::Dyadic->new( 3, 2 );
my $g = thermograph_of_number($x);
print scalar @{ $g->right_wall }, "\n";
```

```text
2
```

- **Method:** It reads the points that are stored in the thermograph.

### `Math::RiceMath::Cgt::Dyadic->new`

- **In plain words:** Makes an exact fraction `m / 2^k`. Use it to give a number to the surreal and thermograph functions.
- **Call:** `my $x = Math::RiceMath::Cgt::Dyadic->new( $num, $exp );` (module `Math::RiceMath::Cgt::Dyadic`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `num` | integer | none | the top of the fraction | a 64-bit signed integer |
| `exp` | integer | none | the power of 2 below the line | 0 to 62 after the fraction is reduced |

- **Result:** a Dyadic object: the fraction in lowest terms.
- **Errors:** It fails when the power is still above 62 after the fraction is reduced (`InvalidInput` (class `Math::RiceMath::Cgt::Error::InvalidInput`) for `exp`). For `InvalidInput`, correct the input that the error names. Catch the error with `eval` and test its class with `isa`.
- **Example:**

```perl
use Math::RiceMath::Cgt::Dyadic;
my $x = Math::RiceMath::Cgt::Dyadic->new( 6, 3 );
print "$x\n";
```

```text
3/4
```

- **Method:** It removes common factors of 2 until the top is odd or the power is 0.

### `Math::RiceMath::Cgt::Dyadic->from_int`

- **In plain words:** Makes an exact fraction from a whole number. Use it when you have an integer and a function wants a fraction.
- **Call:** `my $x = Math::RiceMath::Cgt::Dyadic->from_int($n);` (module `Math::RiceMath::Cgt::Dyadic`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | integer | none | the whole number | a 64-bit signed integer |

- **Result:** a Dyadic object: the fraction `n / 1`.
- **Errors:** This function gives no error.
- **Example:**

```perl
use Math::RiceMath::Cgt::Dyadic;
print Math::RiceMath::Cgt::Dyadic->from_int(-5), "\n";
```

```text
-5
```

- **Method:** It stores `n` with the power 0.

### `Math::RiceMath::Cgt::Dyadic->from_string`

- **In plain words:** Reads a dyadic fraction from text such as `3/8` or `5` and gives it in lowest terms. Use it when the fraction comes from a file or from a person.
- **Call:** `my $x = Math::RiceMath::Cgt::Dyadic->from_string($text);` (module `Math::RiceMath::Cgt::Dyadic`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `text` | string | none | the fraction as text, `n` or `n/d` | `n` a 64-bit signed integer; `d` a power of 2 up to 2^63 |

- **Result:** a Dyadic object: the fraction in lowest terms.
- **Errors:** It fails when the text is not `n` or `n/d` with `d` a power of 2 (`InvalidInput` (class `Math::RiceMath::Cgt::Error::InvalidInput`) for `text`), or the power of 2 is still above 62 after the fraction is reduced (`InvalidInput` for `exp`). For `InvalidInput`, correct the input that the error names. Catch the error with `eval` and test its class with `isa`.
- **Example:**

```perl
use Math::RiceMath::Cgt::Dyadic;
my $x = Math::RiceMath::Cgt::Dyadic->from_string('6/8');
print "$x\n";
```

```text
3/4
```

- **Method:** It splits the text at the slash and counts the factors of 2 in the bottom part.

## Errors

A function throws an object, not a string. There are two classes:

- `Math::RiceMath::Cgt::Error::InvalidInput`: an input is wrong. The methods are `name` (the input) and `reason`.
- `Math::RiceMath::Cgt::Error::NoValue`: the input is valid, but the exact result does not exist or does not fit. The method is `reason`.

Both classes inherit from `Math::RiceMath::Cgt::Error`, which has the methods `kind` (the class name, for example `InvalidInput`) and `message`. The object turns into its message when you use it as a string. Catch it with `eval` and test the class with `isa`, as program 2 does:

```perl
my $ok = eval { nim_inverse(0); 1 };
if ( !$ok ) {
    my $error = $@;
    print $error->kind, ': ', $error->message, "\n" if ref $error;
}
```

The functions check the inputs in the order of the arguments, and the first wrong input gives the error.

## Number types

- A value below 2^64 is a plain Perl integer. A larger value is a `Math::BigInt`. The 128-bit functions take a number, a decimal string or a `Math::BigInt`, and give a `Math::BigInt`.
- A fraction `m / 2^k` is a `Math::RiceMath::Cgt::Dyadic` object, always in lowest terms. `Math::RiceMath::Cgt::Dyadic->new( $num, $exp )` is `$num / 2**$exp`. The object turns into text such as `3/4` in a string. It has the methods `numerator`, `exponent`, `is_integer`, `floor`, `compare`, `checked_add`, `checked_sub`, `checked_neg`, `checked_half` (each gives `undef` when the result does not fit), `try_add`, `try_sub`, `try_neg`, `try_half` (each throws `NoValue` when the result does not fit) and `to_string`.
- A thermograph is a `Math::RiceMath::Cgt::Thermograph` object with the methods `mast`, `temperature`, `left_wall` and `right_wall`.
- A boolean result is 1 or 0.

## Accuracy

No function uses floating point numbers. Every result is an exact whole number, a yes or no answer or an exact fraction `m / 2^k`. No rounding and no tolerance is involved.

- **What was compared:** every result of the Perl code was compared with an exact result from separate Python programs, and for some functions with a high-precision calculation. The comparison checks each output field for equality. Error cases were compared too.
- **Largest error:** 0. Each compared result was equal to the exact result.
- **Limit:** a result that does not fit its type gives an error. It never gives a wrong number.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-cgt/blob/main/CHANGELOG.md).

- **Unreleased:** the dist has 37 functions. Eleven of them are not in the Rust root: `nim_discrete_log`, `nim_is_primitive`, `nim_product_128`, `nim_square_128`, `nim_power_128`, `nim_inverse_128`, `staircase_nim_winning_move`, `lasker_nim_grundy`, `lasker_nim_is_p_position`, `hex_grundy` and `green_graph_value`.
- **Unreleased:** `thermograph` gives `NoValue` for a game that hides a number, for example `{-5 | 5}`.
- **0.1.1 (2026-12-08):** the Rust crate `ricemath-cgt` is on crates.io. The Perl dist `Math::RiceMath::Cgt` has the same version number. Version 0.1.2 is on CPAN, so `cpanm Math::RiceMath::Cgt` works. You can also build it from a checkout.
- **0.1.0 (2026-12-07):** first release of the Rust crate `ricemath-cgt`. Every result is exact. The library has no dependency.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-cgt/issues).

## Technical notes

This part is for people who work on the Perl dist. A user does not need it.

`tools/gate.sh` runs these Perl steps:

1. `perl -c` and `podchecker` on every Perl file in `perl/`.
2. `perlcritic` at severity 3 with `perl/.perlcriticrc`. The gate also checks that every exception has a policy name and a reason.
3. `perltidy` with `perl/.perltidyrc` shows no change.
4. `prove -I perl/lib -r perl/t` runs every test in `perl/t/`, with `Test2::V0`.

A lint exception has this form, and no other:

```perl
my $x = f();    ## no critic (Policy::Name) -- reason
```

The test `perl/t/20-docs.t` runs the example script and compares its output with this page. The test `perl/t/22-pages.t` runs each example of the page and compares its output with the block after it. The test `perl/t/21-dist.t` builds the dist in a temporary copy: `perl Makefile.PL`, `make distcheck` and `make dist`.

### The example script

The script `perl/examples/example.pl`:

```perl
#!/usr/bin/env perl

use strict;
use warnings;

use English qw(-no_match_vars);
use Math::RiceMath::Cgt::Dyadic;
use Math::RiceMath::Cgt qw(
    nim_product nim_inverse nim_winning_move wythoff_pair subtraction_grundy birthday
);

# Nimber product.
print 'nim_product(3, 7) = ', nim_product( 3, 7 ), "\n";

# Winning move in nim: [heap index, new heap size].
my $move = nim_winning_move( [ 3, 4, 5 ] );
print "nim_winning_move([3, 4, 5]) = [@{$move}]\n";

# The second P-position of Wythoff's game.
my @pair = wythoff_pair(2);
print "wythoff_pair(2) = (@pair)\n";

# Grundy values of the subtraction game with moves 1, 3 and 4.
my @grundy = (0) x 8;
subtraction_grundy( [ 1, 3, 4 ], \@grundy );
print "subtraction_grundy([1, 3, 4]) = @grundy\n";

# Birthday of the dyadic number 3/4.
my $x = Math::RiceMath::Cgt::Dyadic->new( 3, 2 );
print 'birthday(3/4) = ', birthday($x), "\n";

# An error is an object: test it with isa.
my $ok = eval { nim_inverse(0); 1 };
if ( !$ok ) {
    my $error = $EVAL_ERROR;
    if ( ref $error && $error->isa('Math::RiceMath::Cgt::Error::InvalidInput') ) {
        print 'caught: ', $error->name, ' - ', $error->reason, "\n";
    }
}
```

<!-- expected output of perl/examples/example.pl -->

```text
nim_product(3, 7) = 14
nim_winning_move([3, 4, 5]) = [0 1]
wythoff_pair(2) = (3 5)
subtraction_grundy([1, 3, 4]) = 0 1 0 1 2 3 2 0
birthday(3/4) = 3
caught: a - the nimber 0 has no inverse
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
