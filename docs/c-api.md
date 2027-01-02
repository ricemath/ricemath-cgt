# ricemath-cgt, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-cgt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cgt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cgt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cgt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cgt/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cgt/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cgt/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cgt/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cgt/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cgt/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cgt/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cgt/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cgt/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cgt/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cgt/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cgt/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cgt/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-cgt/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-cgt/blob/main/blood/README.md)

`ricemath-cgt` is a library of exact answers for two-player games with no luck. In these games, two players take turns, and the player who cannot move loses. Think of a pile of coins: each player takes some coins in turn, and the one who takes the last coin wins. The library tells you who wins, which move to play, and what value a position has. It never rounds a result. When the library cannot give an exact answer, it says so and does not guess. Game designers, puzzle makers, students and researchers use it. For example, take three piles of 3, 4 and 5 coins. Call `nim_winning_move` with the list `[3, 4, 5]`. It tells you to reduce the first pile to 1 coin, and then the other player is in a losing position.

This is the C library of `ricemath-cgt`. It is a thin C99 layer over the Rust functions, with the same exact results. It builds static and shared libraries. It allocates no memory and keeps no state, so calls from any thread are safe.

## Install

Build the library from a checkout (the commands are for Linux):

```sh
cargo build --release -p ricemath-cgt-capi
python3 -I tools/gen_capi.py
```

- You need a C99 compiler and Rust 1.85 or later.
- The second command writes the header `capi/include/ricemath_cgt.h`.
- Include the header: `#include "ricemath_cgt.h"`. The header also works in C++: it wraps its declarations in `extern "C"`.

Link statically:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_cgt_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link the shared library and set its search path when you run:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_cgt_capi -o prog
LD_LIBRARY_PATH=target/release ./prog
```

The shared library records its short name (`libricemath_cgt_capi.so` on Linux, `@rpath/libricemath_cgt_capi.dylib` on macOS), not the build folder. A program finds it through an rpath or a standard folder, so the library works after it is moved into a folder such as `/usr/local/lib`.

## Quick start

A program that gets a result:

```c
#include <stdio.h>
#include <stdint.h>
#include "ricemath_cgt.h"

int main(void) {
    uint64_t out = 0;
    int32_t status = rm_cgt_nim_product(2, 3, &out, NULL);
    printf("status %d, nim product %llu\n", (int)status, (unsigned long long)out);
    return status;
}
```

```text
status 0, nim product 1
```

A program that shows an error:

```c
#include <stdio.h>
#include <stdint.h>
#include "ricemath_cgt.h"

int main(void) {
    uint64_t out = 0;
    rm_cgt_error_detail detail;
    int32_t status = rm_cgt_nim_inverse(0, &out, &detail);
    if (status != RM_CGT_OK) {
        printf("status %d, kind %d (%s)\n", (int)status, (int)rm_cgt_error_kind(status),
               rm_cgt_error_kind_name(status));
        printf("field %s, reason %s\n", detail.field, detail.reason);
    }
    return 0;
}
```

```text
status 257, kind 1 (invalid_input)
field a, reason the nimber 0 has no inverse
```

The full example program is [capi/examples/example.c](https://github.com/ricemath/ricemath-cgt/blob/main/capi/examples/example.c). It prints this output with either library:

<!-- expected output of capi/examples/example.c -->
```text
nim_product(16, 16): 24
nim_inverse(2): 3
subtraction_grundy({1, 2}): 0 1 2 0 1 2 0 1
octal_period(0.77): 71 12
wythoff_pair(10): 16 26
blue_red_string_value({1, 0, 1}): 3/2^2
simplest_between(1/4, 3/4): 1/2^1
thermograph_of_number(3/4): mast 3/2^2 temperature -1/2^2
error: code 1025 kind 1 invalid_input position 3 (hi)
```

## Prebuilt archives

Prebuilt archives are on the releases page: https://github.com/ricemath/ricemath-cgt/releases

Each baseline archive is named `ricemath-cgt-capi-<version>-<target>.tar.gz`. On Windows, the name ends in `.zip`. An archive for a fixed processor level adds the level: `ricemath-cgt-capi-<version>-<target>-<level>.tar.gz`.

| Archive | Target | Level | Use |
| --- | --- | --- | --- |
| `ricemath-cgt-capi-<version>-x86_64-unknown-linux-gnu` | Linux x86-64 | baseline | Normal and recommended |
| `ricemath-cgt-capi-<version>-aarch64-unknown-linux-gnu` | Linux ARM64 | baseline | Normal and recommended |
| `ricemath-cgt-capi-<version>-x86_64-apple-darwin` | macOS Intel | baseline | Normal and recommended |
| `ricemath-cgt-capi-<version>-aarch64-apple-darwin` | macOS ARM64 | baseline | Normal and recommended |
| `ricemath-cgt-capi-<version>-x86_64-pc-windows-msvc` | Windows x86-64 | baseline | Normal and recommended |
| `ricemath-cgt-capi-<version>-aarch64-pc-windows-msvc` | Windows ARM64 | baseline | Normal and recommended |
| `ricemath-cgt-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v3` | Linux x86-64 | x86-64-v3 | Optional |
| `ricemath-cgt-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v4` | Linux x86-64 | x86-64-v4 | Optional |
| `ricemath-cgt-capi-<version>-x86_64-pc-windows-msvc-x86-64-v3` | Windows x86-64 | x86-64-v3 | Optional |
| `ricemath-cgt-capi-<version>-x86_64-pc-windows-msvc-x86-64-v4` | Windows x86-64 | x86-64-v4 | Optional |

Use the baseline archive unless you know the level of your processor. The level archives are built with `-C target-cpu=<level> -C target-feature=-fma`, so no fused multiply-add can change a result bit. Each level archive is replayed against the baseline results before it is packed. If the release runner has no processor of the level x86-64-v4, the release text says `<target> <level>: built and not run`.

To see the level of a processor on Linux, run `/lib64/ld-linux-x86-64.so.2 --help`. The end of the output lists the levels that the processor supports, for example `x86-64-v3 (supported, searched)`.

A program stops with an illegal-instruction error on a processor below the level of its archive.

Each archive holds `include/ricemath_cgt.h`, the shared and static libraries in `lib/`, and the license files.

Each release also has a file named `SHA256SUMS.txt`. Download it with the archives. Then verify the archives:

```sh
sha256sum -c SHA256SUMS.txt
```

## Functions

Every function returns an `int32_t` status and takes a last argument `rm_cgt_error_detail *detail`. In the sections below, the C name of each function has the prefix `rm_cgt_`. Each example is the body of `main` after these lines: `#include <stdio.h>`, `#include <stdint.h>`, `#include <stddef.h>` and `#include "ricemath_cgt.h"`.

- [nim_product](#nim_product): Multiplies two nimbers by the nimber rules.
- [nim_square](#nim_square): Gives the nim product of a nimber with itself.
- [nim_power](#nim_power): Multiplies a nimber by itself `e` times under the nimber rules.
- [nim_inverse](#nim_inverse): Finds the nimber that gives 1 when you multiply it with `a`.
- [nim_sqrt](#nim_sqrt): Finds the square root of a nimber.
- [nim_trace](#nim_trace): Reduces a nimber to a single bit, 0 or 1.
- [nim_order](#nim_order): Tells you how many times you must multiply a nimber by itself to get 1.
- [nim_discrete_log](#nim_discrete_log): Finds the exponent that turns one nimber into another.
- [nim_is_primitive](#nim_is_primitive): Tells you if a nimber makes all other non-zero nimbers when you take its powers.
- [nim_product_128](#nim_product_128): Multiplies two large nimbers by the nimber rules.
- [nim_square_128](#nim_square_128): Gives the nim square of a large nimber.
- [nim_power_128](#nim_power_128): Raises a large nimber to a power.
- [nim_inverse_128](#nim_inverse_128): Finds the inverse of a large nimber.
- [nim_winning_move](#nim_winning_move): Tells you which heap to reduce, and to what size, so that you win at nim.
- [misere_nim_is_p_position](#misere_nim_is_p_position): Tells you if the player to move loses at nim when the last token loses.
- [moore_nim_is_p_position](#moore_nim_is_p_position): Tells you if the player to move loses at Moore's nim.
- [staircase_nim_winning_move](#staircase_nim_winning_move): Tells you which move wins at staircase nim.
- [lasker_nim_grundy](#lasker_nim_grundy): Gives the Grundy value of one heap in Lasker's nim.
- [lasker_nim_is_p_position](#lasker_nim_is_p_position): Tells you if the player to move loses at Lasker's nim.
- [subtraction_grundy](#subtraction_grundy): Gives the Grundy value of each heap size in a game where a move removes a number of tokens from a fixed list.
- [subtraction_period](#subtraction_period): Tells you when the Grundy values of a subtraction game start to repeat and how long the repeating part is.
- [octal_grundy](#octal_grundy): Gives the Grundy value of each heap size in an octal game.
- [octal_period](#octal_period): Fills in the Grundy values and tells you when they start to repeat, if the list is long enough to prove it.
- [hex_grundy](#hex_grundy): Gives the Grundy value of each heap size in a hexadecimal game.
- [birthday](#birthday): Tells you on which day a surreal number is made.
- [simplest_between](#simplest_between): Finds the simplest surreal number between two bounds.
- [sign_expansion](#sign_expansion): Writes a surreal number as a path of up and down steps from 0.
- [from_sign_expansion](#from_sign_expansion): Turns a path of up and down steps back into a surreal number.
- [canonical_options](#canonical_options): Gives the left and right options that build a surreal number in its simplest form.
- [blue_red_string_value](#blue_red_string_value): Gives the value of a stalk of blue and red edges.
- [green_tree_value](#green_tree_value): Gives the nimber of a green tree.
- [green_graph_value](#green_graph_value): Gives the nimber of a green drawing that may have loops and cycles.
- [wythoff_pair](#wythoff_pair): Gives the `k`-th losing position of Wythoff's game.
- [is_wythoff_p_position](#is_wythoff_p_position): Tells you if the player to move loses at Wythoff's game.
- [wythoff_winning_move](#wythoff_winning_move): Tells you what heap sizes to leave so that you win at Wythoff's game.
- [thermograph_of_number](#thermograph_of_number): Builds the thermograph of a surreal number.

Not in this language: thermograph. The core type has private fields, and the C layer has no way to build its input. Use `thermograph_of_number` for a number.

### nim_product

**In plain words:** Multiplies two nimbers by the nimber rules. Use it when you work with Grundy values and need the nimber product of two values.

- **Call:** `int32_t rm_cgt_nim_product(uint64_t a, uint64_t b, uint64_t *out, rm_cgt_error_detail *detail);` (the C name has the prefix `rm_cgt_`).
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `a` | `uint64_t` | none | nimbers, whole numbers from 0 to 2^64 - 1. | They have no unit. |
| `b` | `uint64_t` | none | nimbers, whole numbers from 0 to 2^64 - 1. | They have no unit. |
| `out` | `uint64_t *` | none | where the result is written. Pointer: must not be `NULL`; you own it; the library writes it. | none beyond the type |
| `detail` | `rm_cgt_error_detail *` | none | optional place for the error detail. Pointer: may be `NULL`; you own it. | none beyond the type |

- **Result:** the function returns an `int32_t` status (0 is `RM_CGT_OK`). On success, `out` holds `uint64_t`. The nim product, a whole number from 0 to 2^64 - 1.
- **Errors:** It never fails. A null pointer where one is required gives `RM_CGT_NULL_POINTER`. The status is `kind + 256 * (position + 1)`, with the 0-based position of the argument in the call. Correct the named input and call again.
- **Example:**

```c
uint64_t out = 0;
int32_t st = rm_cgt_nim_product(2, 3, &out, NULL);
printf("status %d, out %llu\n", (int)st, (unsigned long long)out);
```

```text
status 0, out 1
```

- **Method:** It splits each number in two halves and multiplies the halves with the nimber rules.

### nim_square

**In plain words:** Gives the nim product of a nimber with itself. Use it when you need `a` times `a` under the nimber rules.

- **Call:** `int32_t rm_cgt_nim_square(uint64_t a, uint64_t *out, rm_cgt_error_detail *detail);` (the C name has the prefix `rm_cgt_`).
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `a` | `uint64_t` | none | a nimber from 0 to 2^64 - 1. | It has no unit. |
| `out` | `uint64_t *` | none | where the result is written. Pointer: must not be `NULL`; you own it; the library writes it. | none beyond the type |
| `detail` | `rm_cgt_error_detail *` | none | optional place for the error detail. Pointer: may be `NULL`; you own it. | none beyond the type |

- **Result:** the function returns an `int32_t` status (0 is `RM_CGT_OK`). On success, `out` holds `uint64_t`. The nim square, a whole number from 0 to 2^64 - 1.
- **Errors:** It never fails. A null pointer where one is required gives `RM_CGT_NULL_POINTER`. The status is `kind + 256 * (position + 1)`, with the 0-based position of the argument in the call. Correct the named input and call again.
- **Example:**

```c
uint64_t out = 0;
int32_t st = rm_cgt_nim_square(2, &out, NULL);
printf("status %d, out %llu\n", (int)st, (unsigned long long)out);
```

```text
status 0, out 3
```

- **Method:** It calls the nim product with the same number twice.

### nim_power

**In plain words:** Multiplies a nimber by itself `e` times under the nimber rules. Use it for repeated nimber products.

- **Call:** `int32_t rm_cgt_nim_power(uint64_t a, uint64_t e, uint64_t *out, rm_cgt_error_detail *detail);` (the C name has the prefix `rm_cgt_`).
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `a` | `uint64_t` | none | a nimber from 0 to 2^64 - 1. | none beyond the type |
| `e` | `uint64_t` | none | the exponent, a whole number from 0 to 2^64 - 1. | Neither has a unit. |
| `out` | `uint64_t *` | none | where the result is written. Pointer: must not be `NULL`; you own it; the library writes it. | none beyond the type |
| `detail` | `rm_cgt_error_detail *` | none | optional place for the error detail. Pointer: may be `NULL`; you own it. | none beyond the type |

- **Result:** the function returns an `int32_t` status (0 is `RM_CGT_OK`). On success, `out` holds `uint64_t`. The nim power. An exponent of 0 gives 1, also when `a` is 0.
- **Errors:** It never fails. A null pointer where one is required gives `RM_CGT_NULL_POINTER`. The status is `kind + 256 * (position + 1)`, with the 0-based position of the argument in the call. Correct the named input and call again.
- **Example:**

```c
uint64_t out = 0;
int32_t st = rm_cgt_nim_power(2, 3, &out, NULL);
printf("status %d, out %llu\n", (int)st, (unsigned long long)out);
```

```text
status 0, out 1
```

- **Method:** It squares and multiplies along the bits of the exponent.

### nim_inverse

**In plain words:** Finds the nimber that gives 1 when you multiply it with `a`. Use it to divide in nimber arithmetic.

- **Call:** `int32_t rm_cgt_nim_inverse(uint64_t a, uint64_t *out, rm_cgt_error_detail *detail);` (the C name has the prefix `rm_cgt_`).
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `a` | `uint64_t` | none | a nimber from 1 to 2^64 - 1. | It has no unit. |
| `out` | `uint64_t *` | none | where the result is written. Pointer: must not be `NULL`; you own it; the library writes it. | none beyond the type |
| `detail` | `rm_cgt_error_detail *` | none | optional place for the error detail. Pointer: may be `NULL`; you own it. | none beyond the type |

- **Result:** the function returns an `int32_t` status (0 is `RM_CGT_OK`). On success, `out` holds `uint64_t`. The nimber `x` with `a` times `x` equal to 1.
- **Errors:** `a` is 0. The error is `RM_CGT_INVALID_INPUT` for `a`. A null pointer where one is required gives `RM_CGT_NULL_POINTER`. The status is `kind + 256 * (position + 1)`, with the 0-based position of the argument in the call. Correct the named input and call again.
- **Example:**

```c
uint64_t out = 0;
int32_t st = rm_cgt_nim_inverse(2, &out, NULL);
printf("status %d, out %llu\n", (int)st, (unsigned long long)out);
```

```text
status 0, out 3
```

- **Method:** It raises `a` to the power 2^64 - 2.

### nim_sqrt

**In plain words:** Finds the square root of a nimber. Every nimber has exactly one square root, so you can always ask.

- **Call:** `int32_t rm_cgt_nim_sqrt(uint64_t a, uint64_t *out, rm_cgt_error_detail *detail);` (the C name has the prefix `rm_cgt_`).
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `a` | `uint64_t` | none | a nimber from 0 to 2^64 - 1. | It has no unit. |
| `out` | `uint64_t *` | none | where the result is written. Pointer: must not be `NULL`; you own it; the library writes it. | none beyond the type |
| `detail` | `rm_cgt_error_detail *` | none | optional place for the error detail. Pointer: may be `NULL`; you own it. | none beyond the type |

- **Result:** the function returns an `int32_t` status (0 is `RM_CGT_OK`). On success, `out` holds `uint64_t`. The nimber whose nim square is `a`.
- **Errors:** It never fails. A null pointer where one is required gives `RM_CGT_NULL_POINTER`. The status is `kind + 256 * (position + 1)`, with the 0-based position of the argument in the call. Correct the named input and call again.
- **Example:**

```c
uint64_t out = 0;
int32_t st = rm_cgt_nim_sqrt(4, &out, NULL);
printf("status %d, out %llu\n", (int)st, (unsigned long long)out);
```

```text
status 0, out 7
```

- **Method:** It raises `a` to the power 2^63, which undoes squaring.

### nim_trace

**In plain words:** Reduces a nimber to a single bit, 0 or 1. Use it when you study the structure of the nimber field.

- **Call:** `int32_t rm_cgt_nim_trace(uint64_t a, uint64_t *out, rm_cgt_error_detail *detail);` (the C name has the prefix `rm_cgt_`).
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `a` | `uint64_t` | none | a nimber from 0 to 2^64 - 1. | It has no unit. |
| `out` | `uint64_t *` | none | where the result is written. Pointer: must not be `NULL`; you own it; the library writes it. | none beyond the type |
| `detail` | `rm_cgt_error_detail *` | none | optional place for the error detail. Pointer: may be `NULL`; you own it. | none beyond the type |

- **Result:** the function returns an `int32_t` status (0 is `RM_CGT_OK`). On success, `out` holds `uint64_t`. 0 or 1, as a whole number.
- **Errors:** It never fails. A null pointer where one is required gives `RM_CGT_NULL_POINTER`. The status is `kind + 256 * (position + 1)`, with the 0-based position of the argument in the call. Correct the named input and call again.
- **Example:**

```c
uint64_t out = 0;
int32_t st = rm_cgt_nim_trace(2, &out, NULL);
printf("status %d, out %llu\n", (int)st, (unsigned long long)out);
```

```text
status 0, out 0
```

- **Method:** It adds (XOR) the 64 powers `a`, `a` squared, `a` to the power 4, and so on.

### nim_order

**In plain words:** Tells you how many times you must multiply a nimber by itself to get 1. Use it to learn how large the cycle of a nimber is.

- **Call:** `int32_t rm_cgt_nim_order(uint64_t a, uint64_t *out, rm_cgt_error_detail *detail);` (the C name has the prefix `rm_cgt_`).
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `a` | `uint64_t` | none | a nimber from 1 to 2^64 - 1. | It has no unit. |
| `out` | `uint64_t *` | none | where the result is written. Pointer: must not be `NULL`; you own it; the library writes it. | none beyond the type |
| `detail` | `rm_cgt_error_detail *` | none | optional place for the error detail. Pointer: may be `NULL`; you own it. | none beyond the type |

- **Result:** the function returns an `int32_t` status (0 is `RM_CGT_OK`). On success, `out` holds `uint64_t`. The smallest exponent `e` above 0 with `a` to the power `e` equal to 1.
- **Errors:** `a` is 0. The error is `RM_CGT_INVALID_INPUT` for `a`. A null pointer where one is required gives `RM_CGT_NULL_POINTER`. The status is `kind + 256 * (position + 1)`, with the 0-based position of the argument in the call. Correct the named input and call again.
- **Example:**

```c
uint64_t out = 0;
int32_t st = rm_cgt_nim_order(2, &out, NULL);
printf("status %d, out %llu\n", (int)st, (unsigned long long)out);
```

```text
status 0, out 3
```

- **Method:** It starts from 2^64 - 1 and removes each prime factor that is not needed.

### nim_discrete_log

**In plain words:** Finds the exponent that turns one nimber into another. Use it when you know `base` and the target `a`, and you want the power.

- **Call:** `int32_t rm_cgt_nim_discrete_log(uint64_t base, uint64_t a, uint64_t *out, rm_cgt_error_detail *detail);` (the C name has the prefix `rm_cgt_`).
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `base` | `uint64_t` | none | a nimber from 1 to 2^64 - 1. | none beyond the type |
| `a` | `uint64_t` | none | a nimber from 1 to 2^64 - 1. | Neither has a unit. |
| `out` | `uint64_t *` | none | where the result is written. Pointer: must not be `NULL`; you own it; the library writes it. | none beyond the type |
| `detail` | `rm_cgt_error_detail *` | none | optional place for the error detail. Pointer: may be `NULL`; you own it. | none beyond the type |

- **Result:** the function returns an `int32_t` status (0 is `RM_CGT_OK`). On success, `out` holds `uint64_t`. The smallest exponent `e`, 0 or more, with `base` to the power `e` equal to `a`.
- **Errors:** `base` or `a` is 0 (`RM_CGT_INVALID_INPUT`), or `a` is not a power of `base` (`RM_CGT_NO_VALUE`). A null pointer where one is required gives `RM_CGT_NULL_POINTER`. The status is `kind + 256 * (position + 1)`, with the 0-based position of the argument in the call. Correct the named input and call again.
- **Example:**

```c
uint64_t out = 0;
int32_t st = rm_cgt_nim_discrete_log(2, 3, &out, NULL);
printf("status %d, out %llu\n", (int)st, (unsigned long long)out);
```

```text
status 0, out 2
```

- **Method:** It solves the problem in each small prime part of the group order and joins the parts.

### nim_is_primitive

**In plain words:** Tells you if a nimber makes all other non-zero nimbers when you take its powers. Use it to find a good base for `nim_discrete_log`.

- **Call:** `int32_t rm_cgt_nim_is_primitive(uint64_t a, int32_t *out, rm_cgt_error_detail *detail);` (the C name has the prefix `rm_cgt_`).
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `a` | `uint64_t` | none | a nimber from 0 to 2^64 - 1. | It has no unit. |
| `out` | `int32_t *` | none | where the result is written. Pointer: must not be `NULL`; you own it; the library writes it. | none beyond the type |
| `detail` | `rm_cgt_error_detail *` | none | optional place for the error detail. Pointer: may be `NULL`; you own it. | none beyond the type |

- **Result:** the function returns an `int32_t` status (0 is `RM_CGT_OK`). On success, `out` holds `int32_t`. True or false. The number 0 gives false.
- **Errors:** It never fails. A null pointer where one is required gives `RM_CGT_NULL_POINTER`. The status is `kind + 256 * (position + 1)`, with the 0-based position of the argument in the call. Correct the named input and call again.
- **Example:**

```c
int32_t out = 0;
int32_t st = rm_cgt_nim_is_primitive(2, &out, NULL);
printf("status %d, out %d\n", (int)st, (int)out);
```

```text
status 0, out 0
```

- **Method:** It checks that the order of `a` is 2^64 - 1.

### nim_product_128

**In plain words:** Multiplies two large nimbers by the nimber rules. Use it when 64 bits are not enough.

- **Call:** `int32_t rm_cgt_nim_product_128(uint64_t a_lo, uint64_t a_hi, uint64_t b_lo, uint64_t b_hi, rm_cgt_u128 *out, rm_cgt_error_detail *detail);` (the C name has the prefix `rm_cgt_`).
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `a_lo` | `uint64_t` | none | low 64 bits of `a`. | 0 to 2^64 - 1 |
| `a_hi` | `uint64_t` | none | high 64 bits of `a`. | 0 to 2^64 - 1 |
| `b_lo` | `uint64_t` | none | low 64 bits of `b`. | 0 to 2^64 - 1 |
| `b_hi` | `uint64_t` | none | high 64 bits of `b`. | 0 to 2^64 - 1 |
| `out` | `rm_cgt_u128 *` | none | where the result is written. Pointer: must not be `NULL`; you own it; the library writes it. | none beyond the type |
| `detail` | `rm_cgt_error_detail *` | none | optional place for the error detail. Pointer: may be `NULL`; you own it. | none beyond the type |

- **Result:** the function returns an `int32_t` status (0 is `RM_CGT_OK`). On success, `out` holds `rm_cgt_u128`: `lo` and `hi` (`uint64_t`), the low and high 64 bits. The nim product, a whole number from 0 to 2^128 - 1.
- **Errors:** It never fails. A null pointer where one is required gives `RM_CGT_NULL_POINTER`. The status is `kind + 256 * (position + 1)`, with the 0-based position of the argument in the call. Correct the named input and call again.
- **Example:**

```c
rm_cgt_u128 out = {0, 0};
int32_t st = rm_cgt_nim_product_128(2, 0, 3, 0, &out, NULL);
printf("status %d, lo %llu, hi %llu\n", (int)st, (unsigned long long)out.lo, (unsigned long long)out.hi);
```

```text
status 0, lo 1, hi 0
```

- **Method:** It splits each number in two 64-bit halves and uses the nimber rules on the halves.

### nim_square_128

**In plain words:** Gives the nim square of a large nimber. Use it when 64 bits are not enough.

- **Call:** `int32_t rm_cgt_nim_square_128(uint64_t a_lo, uint64_t a_hi, rm_cgt_u128 *out, rm_cgt_error_detail *detail);` (the C name has the prefix `rm_cgt_`).
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `a_lo` | `uint64_t` | none | low 64 bits of `a`. | 0 to 2^64 - 1 |
| `a_hi` | `uint64_t` | none | high 64 bits of `a`. | 0 to 2^64 - 1 |
| `out` | `rm_cgt_u128 *` | none | where the result is written. Pointer: must not be `NULL`; you own it; the library writes it. | none beyond the type |
| `detail` | `rm_cgt_error_detail *` | none | optional place for the error detail. Pointer: may be `NULL`; you own it. | none beyond the type |

- **Result:** the function returns an `int32_t` status (0 is `RM_CGT_OK`). On success, `out` holds `rm_cgt_u128`: `lo` and `hi` (`uint64_t`), the low and high 64 bits. The nim square, a whole number from 0 to 2^128 - 1.
- **Errors:** It never fails. A null pointer where one is required gives `RM_CGT_NULL_POINTER`. The status is `kind + 256 * (position + 1)`, with the 0-based position of the argument in the call. Correct the named input and call again.
- **Example:**

```c
rm_cgt_u128 out = {0, 0};
int32_t st = rm_cgt_nim_square_128(2, 0, &out, NULL);
printf("status %d, lo %llu, hi %llu\n", (int)st, (unsigned long long)out.lo, (unsigned long long)out.hi);
```

```text
status 0, lo 3, hi 0
```

- **Method:** It takes the nim product of the number with itself.

### nim_power_128

**In plain words:** Raises a large nimber to a power. Use it when 64 bits are not enough.

- **Call:** `int32_t rm_cgt_nim_power_128(uint64_t a_lo, uint64_t a_hi, uint64_t e_lo, uint64_t e_hi, rm_cgt_u128 *out, rm_cgt_error_detail *detail);` (the C name has the prefix `rm_cgt_`).
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `a_lo` | `uint64_t` | none | low 64 bits of `a`. | 0 to 2^64 - 1 |
| `a_hi` | `uint64_t` | none | high 64 bits of `a`. | 0 to 2^64 - 1 |
| `e_lo` | `uint64_t` | none | low 64 bits of `e`. | 0 to 2^64 - 1 |
| `e_hi` | `uint64_t` | none | high 64 bits of `e`. | 0 to 2^64 - 1 |
| `out` | `rm_cgt_u128 *` | none | where the result is written. Pointer: must not be `NULL`; you own it; the library writes it. | none beyond the type |
| `detail` | `rm_cgt_error_detail *` | none | optional place for the error detail. Pointer: may be `NULL`; you own it. | none beyond the type |

- **Result:** the function returns an `int32_t` status (0 is `RM_CGT_OK`). On success, `out` holds `rm_cgt_u128`: `lo` and `hi` (`uint64_t`), the low and high 64 bits. The nim power. An exponent of 0 gives 1.
- **Errors:** It never fails. A null pointer where one is required gives `RM_CGT_NULL_POINTER`. The status is `kind + 256 * (position + 1)`, with the 0-based position of the argument in the call. Correct the named input and call again.
- **Example:**

```c
rm_cgt_u128 out = {0, 0};
int32_t st = rm_cgt_nim_power_128(2, 0, 3, 0, &out, NULL);
printf("status %d, lo %llu, hi %llu\n", (int)st, (unsigned long long)out.lo, (unsigned long long)out.hi);
```

```text
status 0, lo 1, hi 0
```

- **Method:** It squares and multiplies along the bits of the exponent.

### nim_inverse_128

**In plain words:** Finds the inverse of a large nimber. Use it to divide when 64 bits are not enough.

- **Call:** `int32_t rm_cgt_nim_inverse_128(uint64_t a_lo, uint64_t a_hi, rm_cgt_u128 *out, rm_cgt_error_detail *detail);` (the C name has the prefix `rm_cgt_`).
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `a_lo` | `uint64_t` | none | low 64 bits of `a`. | 0 to 2^64 - 1 |
| `a_hi` | `uint64_t` | none | high 64 bits of `a`. | 0 to 2^64 - 1 |
| `out` | `rm_cgt_u128 *` | none | where the result is written. Pointer: must not be `NULL`; you own it; the library writes it. | none beyond the type |
| `detail` | `rm_cgt_error_detail *` | none | optional place for the error detail. Pointer: may be `NULL`; you own it. | none beyond the type |

- **Result:** the function returns an `int32_t` status (0 is `RM_CGT_OK`). On success, `out` holds `rm_cgt_u128`: `lo` and `hi` (`uint64_t`), the low and high 64 bits. The nimber that gives 1 when you multiply it with `a`.
- **Errors:** `a` is 0. The error is `RM_CGT_INVALID_INPUT` for `a`. A null pointer where one is required gives `RM_CGT_NULL_POINTER`. The status is `kind + 256 * (position + 1)`, with the 0-based position of the argument in the call. Correct the named input and call again.
- **Example:**

```c
rm_cgt_u128 out = {0, 0};
int32_t st = rm_cgt_nim_inverse_128(2, 0, &out, NULL);
printf("status %d, lo %llu, hi %llu\n", (int)st, (unsigned long long)out.lo, (unsigned long long)out.hi);
```

```text
status 0, lo 3, hi 0
```

- **Method:** It raises `a` to the power 2^128 - 2.

### nim_winning_move

**In plain words:** Tells you which heap to reduce, and to what size, so that you win at nim. Use it when it is your turn and the last token wins.

- **Call:** `int32_t rm_cgt_nim_winning_move(const uint64_t *heaps, size_t heaps_len, rm_cgt_nim_move *out, rm_cgt_error_detail *detail);` (the C name has the prefix `rm_cgt_`).
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `heaps` | `const uint64_t *` | tokens | a list of heap sizes in tokens. Pointer: must not be `NULL`; you own it; read only. | Each size is from 0 to 2^64 - 1. The list can have any length. |
| `heaps_len` | `size_t` | tokens | how many entries `heaps` has. | at most the real length of the array |
| `out` | `rm_cgt_nim_move *` | none | where the result is written. Pointer: must not be `NULL`; you own it; the library writes it. | none beyond the type |
| `detail` | `rm_cgt_error_detail *` | none | optional place for the error detail. Pointer: may be `NULL`; you own it. | none beyond the type |

- **Result:** the function returns an `int32_t` status (0 is `RM_CGT_OK`). On success, `out` holds `rm_cgt_nim_move`: `found` (`int32_t`), `heap` (`size_t`, index from 0 of the heap or step), `size` (`uint64_t`, tokens left, or coins moved). The heap index (from 0) and the new size of that heap, or nothing when you are already in a losing position. The result is not the number of tokens to take.
- **Errors:** It never fails. A null pointer where one is required gives `RM_CGT_NULL_POINTER`. The status is `kind + 256 * (position + 1)`, with the 0-based position of the argument in the call. Correct the named input and call again.
- **Example:**

```c
uint64_t heaps[] = {3, 4, 5};
rm_cgt_nim_move out = {0, 0, 0};
int32_t st = rm_cgt_nim_winning_move(heaps, 3, &out, NULL);
printf("status %d, found %d, index %zu, size %llu\n", (int)st, (int)out.found, out.heap, (unsigned long long)out.size);
```

```text
status 0, found 1, index 0, size 1
```

- **Method:** It computes the nim sum and finds the first heap that can be reduced to cancel it.

### misere_nim_is_p_position

**In plain words:** Tells you if the player to move loses at nim when the last token loses. Use it for the misere rule.

- **Call:** `int32_t rm_cgt_misere_nim_is_p_position(const uint64_t *heaps, size_t heaps_len, int32_t *out, rm_cgt_error_detail *detail);` (the C name has the prefix `rm_cgt_`).
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `heaps` | `const uint64_t *` | tokens | a list of heap sizes in tokens, each from 0 to 2^64 - 1. Pointer: must not be `NULL`; you own it; read only. | The list can have any length. |
| `heaps_len` | `size_t` | tokens | how many entries `heaps` has. | at most the real length of the array |
| `out` | `int32_t *` | none | where the result is written. Pointer: must not be `NULL`; you own it; the library writes it. | none beyond the type |
| `detail` | `rm_cgt_error_detail *` | none | optional place for the error detail. Pointer: may be `NULL`; you own it. | none beyond the type |

- **Result:** the function returns an `int32_t` status (0 is `RM_CGT_OK`). On success, `out` holds `int32_t`. True when the player to move loses, and false if not. An empty list gives false.
- **Errors:** It never fails. A null pointer where one is required gives `RM_CGT_NULL_POINTER`. The status is `kind + 256 * (position + 1)`, with the 0-based position of the argument in the call. Correct the named input and call again.
- **Example:**

```c
uint64_t heaps[] = {1, 1};
int32_t out = 0;
int32_t st = rm_cgt_misere_nim_is_p_position(heaps, 2, &out, NULL);
printf("status %d, out %d\n", (int)st, (int)out);
```

```text
status 0, out 0
```

- **Method:** It uses Bouton's rule: when all heaps hold at most 1 token, an odd count of 1-heaps loses; if not, a nim sum of 0 loses.

### moore_nim_is_p_position

**In plain words:** Tells you if the player to move loses at Moore's nim. In this game, a move can take tokens from up to `k` heaps at once.

- **Call:** `int32_t rm_cgt_moore_nim_is_p_position(const uint64_t *heaps, size_t heaps_len, uint32_t k, int32_t *out, rm_cgt_error_detail *detail);` (the C name has the prefix `rm_cgt_`).
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `heaps` | `const uint64_t *` | tokens | a list of heap sizes in tokens, each from 0 to 2^64 - 1. Pointer: must not be `NULL`; you own it; read only. | none beyond the type |
| `heaps_len` | `size_t` | tokens | how many entries `heaps` has. | at most the real length of the array |
| `k` | `uint32_t` | tokens | how many heaps one move may touch, from 1 to 2^32 - 1. | none beyond the type |
| `out` | `int32_t *` | none | where the result is written. Pointer: must not be `NULL`; you own it; the library writes it. | none beyond the type |
| `detail` | `rm_cgt_error_detail *` | none | optional place for the error detail. Pointer: may be `NULL`; you own it. | none beyond the type |

- **Result:** the function returns an `int32_t` status (0 is `RM_CGT_OK`). On success, `out` holds `int32_t`. True when the player to move loses. An empty list gives true.
- **Errors:** `k` is 0. The error is `RM_CGT_INVALID_INPUT` for `k`. A null pointer where one is required gives `RM_CGT_NULL_POINTER`. The status is `kind + 256 * (position + 1)`, with the 0-based position of the argument in the call. Correct the named input and call again.
- **Example:**

```c
uint64_t heaps[] = {1, 1, 1};
int32_t out = 0;
int32_t st = rm_cgt_moore_nim_is_p_position(heaps, 3, 2, &out, NULL);
printf("status %d, out %d\n", (int)st, (int)out);
```

```text
status 0, out 1
```

- **Method:** It counts the 1-bits in each bit place over all heaps and checks that each count divides by `k + 1`.

### staircase_nim_winning_move

**In plain words:** Tells you which move wins at staircase nim. In this game, coins sit on steps, and a move takes coins from a step to the step below.

- **Call:** `int32_t rm_cgt_staircase_nim_winning_move(const uint64_t *coins, size_t coins_len, rm_cgt_nim_move *out, rm_cgt_error_detail *detail);` (the C name has the prefix `rm_cgt_`).
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `coins` | `const uint64_t *` | tokens | a list of coin counts, each from 0 to 2^64 - 1. Pointer: must not be `NULL`; you own it; read only. | Entry `i` is on step `i + 1`. The list can have any length. |
| `coins_len` | `size_t` | tokens | how many entries `coins` has. | at most the real length of the array |
| `out` | `rm_cgt_nim_move *` | none | where the result is written. Pointer: must not be `NULL`; you own it; the library writes it. | none beyond the type |
| `detail` | `rm_cgt_error_detail *` | none | optional place for the error detail. Pointer: may be `NULL`; you own it. | none beyond the type |

- **Result:** the function returns an `int32_t` status (0 is `RM_CGT_OK`). On success, `out` holds `rm_cgt_nim_move`: `found` (`int32_t`), `heap` (`size_t`, index from 0 of the heap or step), `size` (`uint64_t`, tokens left, or coins moved). The index of the step and the number of coins to move, or nothing when you are in a losing position.
- **Errors:** It never fails. A null pointer where one is required gives `RM_CGT_NULL_POINTER`. The status is `kind + 256 * (position + 1)`, with the 0-based position of the argument in the call. Correct the named input and call again.
- **Example:**

```c
uint64_t coins[] = {1, 2, 3};
rm_cgt_nim_move out = {0, 0, 0};
int32_t st = rm_cgt_staircase_nim_winning_move(coins, 3, &out, NULL);
printf("status %d, found %d, index %zu, size %llu\n", (int)st, (int)out.found, out.heap, (unsigned long long)out.size);
```

```text
status 0, found 1, index 1, size 2
```

- **Method:** It computes the nim sum of the coin counts on the odd steps and ignores the even steps.

### lasker_nim_grundy

**In plain words:** Gives the Grundy value of one heap in Lasker's nim. In this game, a move takes tokens from a heap or splits a heap in two.

- **Call:** `int32_t rm_cgt_lasker_nim_grundy(uint64_t n, uint64_t *out, rm_cgt_error_detail *detail);` (the C name has the prefix `rm_cgt_`).
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `n` | `uint64_t` | tokens | the heap size in tokens, from 0 to 2^64 - 1. | none beyond the type |
| `out` | `uint64_t *` | none | where the result is written. Pointer: must not be `NULL`; you own it; the library writes it. | none beyond the type |
| `detail` | `rm_cgt_error_detail *` | none | optional place for the error detail. Pointer: may be `NULL`; you own it. | none beyond the type |

- **Result:** the function returns an `int32_t` status (0 is `RM_CGT_OK`). On success, `out` holds `uint64_t`. The Grundy value. For the size 2^64 - 1 the true value does not fit, and the result is 2^64 - 1.
- **Errors:** It never fails. A null pointer where one is required gives `RM_CGT_NULL_POINTER`. The status is `kind + 256 * (position + 1)`, with the 0-based position of the argument in the call. Correct the named input and call again.
- **Example:**

```c
uint64_t out = 0;
int32_t st = rm_cgt_lasker_nim_grundy(5, &out, NULL);
printf("status %d, out %llu\n", (int)st, (unsigned long long)out);
```

```text
status 0, out 5
```

- **Method:** It uses the size modulo 4: the value is `n` for 1 and 2, `n + 1` for 3, and `n - 1` for 0.

### lasker_nim_is_p_position

**In plain words:** Tells you if the player to move loses at Lasker's nim. Use it to check a whole position.

- **Call:** `int32_t rm_cgt_lasker_nim_is_p_position(const uint64_t *heaps, size_t heaps_len, int32_t *out, rm_cgt_error_detail *detail);` (the C name has the prefix `rm_cgt_`).
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `heaps` | `const uint64_t *` | tokens | a list of heap sizes in tokens, each from 0 to 2^64 - 1. Pointer: must not be `NULL`; you own it; read only. | The list can have any length. |
| `heaps_len` | `size_t` | tokens | how many entries `heaps` has. | at most the real length of the array |
| `out` | `int32_t *` | none | where the result is written. Pointer: must not be `NULL`; you own it; the library writes it. | none beyond the type |
| `detail` | `rm_cgt_error_detail *` | none | optional place for the error detail. Pointer: may be `NULL`; you own it. | none beyond the type |

- **Result:** the function returns an `int32_t` status (0 is `RM_CGT_OK`). On success, `out` holds `int32_t`. True when the player to move loses. An empty list gives true.
- **Errors:** It never fails. A null pointer where one is required gives `RM_CGT_NULL_POINTER`. The status is `kind + 256 * (position + 1)`, with the 0-based position of the argument in the call. Correct the named input and call again.
- **Example:**

```c
uint64_t heaps[] = {1, 2, 3};
int32_t out = 0;
int32_t st = rm_cgt_lasker_nim_is_p_position(heaps, 3, &out, NULL);
printf("status %d, out %d\n", (int)st, (int)out);
```

```text
status 0, out 0
```

- **Method:** It checks that the nim sum of the Grundy values of the heaps is 0.

### subtraction_grundy

**In plain words:** Gives the Grundy value of each heap size in a game where a move removes a number of tokens from a fixed list. Use it to find which heap sizes lose.

- **Call:** `int32_t rm_cgt_subtraction_grundy(const uint32_t *set, size_t set_len, uint32_t *out, size_t out_len, rm_cgt_error_detail *detail);` (the C name has the prefix `rm_cgt_`).
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `set` | `const uint32_t *` | tokens | the allowed numbers of tokens to remove. Pointer: must not be `NULL`; you own it; read only. | The list is not empty, its numbers rise in strict order, and each is from 1 to 64. |
| `set_len` | `size_t` | none | how many entries `set` has. | at most the real length of the array |
| `out` | `uint32_t *` | none | a list to fill. Pointer: must not be `NULL`; you own it; the library writes it. | Entry `n` gets the value for a heap of `n` tokens. It can be empty. |
| `out_len` | `size_t` | none | how many entries to compute. | none beyond the type |
| `detail` | `rm_cgt_error_detail *` | none | optional place for the error detail. Pointer: may be `NULL`; you own it. | none beyond the type |

- **Result:** the function returns an `int32_t` status (0 is `RM_CGT_OK`). On success, `out` holds `uint32_t`. Nothing, but `out` is filled. Each value is at most the length of `set`.
- **Errors:** `set` is empty, not in strict order, has a repeat, or has a number outside 1 to 64 (`RM_CGT_INVALID_INPUT` for `set`). It also fails with `RM_CGT_NO_VALUE` when a value does not fit. A null pointer where one is required gives `RM_CGT_NULL_POINTER`. The status is `kind + 256 * (position + 1)`, with the 0-based position of the argument in the call. Correct the named input and call again.
- **Example:**

```c
uint32_t set[] = {1, 2, 3};
uint32_t out[8] = {0};
int32_t st = rm_cgt_subtraction_grundy(set, 3, out, 8, NULL);
printf("status %d, out", (int)st);
for (int i = 0; i < 8; i++) printf(" %u", (unsigned)out[i]);
printf("\n");
```

```text
status 0, out 0 1 2 3 0 1 2 3
```

- **Method:** It computes each value as the mex of the values of the heaps that one move reaches.

### subtraction_period

**In plain words:** Tells you when the Grundy values of a subtraction game start to repeat and how long the repeating part is. Use it to describe all heap sizes at once.

- **Call:** `int32_t rm_cgt_subtraction_period(const uint32_t *set, size_t set_len, rm_cgt_period *out, rm_cgt_error_detail *detail);` (the C name has the prefix `rm_cgt_`).
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `set` | `const uint32_t *` | tokens | the allowed numbers of tokens to remove. Pointer: must not be `NULL`; you own it; read only. | The list is not empty, its numbers rise in strict order, and each is from 1 to 64. |
| `set_len` | `size_t` | none | how many entries `set` has. | at most the real length of the array |
| `out` | `rm_cgt_period *` | none | where the result is written. Pointer: must not be `NULL`; you own it; the library writes it. | none beyond the type |
| `detail` | `rm_cgt_error_detail *` | none | optional place for the error detail. Pointer: may be `NULL`; you own it. | none beyond the type |

- **Result:** the function returns an `int32_t` status (0 is `RM_CGT_OK`). On success, `out` holds `rm_cgt_period`: `found` (`int32_t`), `start` (`size_t`, first heap size of the repeat), `period` (`size_t`, length of the repeat). Two whole numbers: where the repeat starts and the length of the repeat, both counted in heap sizes.
- **Errors:** `set` is not valid (`RM_CGT_INVALID_INPUT` for `set`). It fails with `RM_CGT_NO_VALUE` when the search takes more than 2^24 steps. A null pointer where one is required gives `RM_CGT_NULL_POINTER`. The status is `kind + 256 * (position + 1)`, with the 0-based position of the argument in the call. Correct the named input and call again.
- **Example:**

```c
uint32_t set[] = {1, 2, 3};
rm_cgt_period out = {0, 0, 0};
int32_t st = rm_cgt_subtraction_period(set, 3, &out, NULL);
printf("status %d, found %d, start %zu, period %zu\n", (int)st, (int)out.found, out.start, out.period);
```

```text
status 0, found 1, start 0, period 4
```

- **Method:** It follows the sequence in a window of fixed width until a window repeats.

### octal_grundy

**In plain words:** Gives the Grundy value of each heap size in an octal game. Use it when a rule code such as `0.77` describes the game.

- **Call:** `int32_t rm_cgt_octal_grundy(const char *code, uint32_t *out, size_t out_len, rm_cgt_error_detail *detail);` (the C name has the prefix `rm_cgt_`).
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `code` | `const char *` | none | text that starts with `0.`, then 1 to 32 digits from 0 to 7. Pointer: must not be `NULL`; you own it; read only. | The last digit is not 0. |
| `out` | `uint32_t *` | none | a list to fill. Pointer: must not be `NULL`; you own it; the library writes it. | Entry `n` gets the value for a heap of `n` tokens. It can be empty. |
| `out_len` | `size_t` | none | how many entries to compute. | none beyond the type |
| `detail` | `rm_cgt_error_detail *` | none | optional place for the error detail. Pointer: may be `NULL`; you own it. | none beyond the type |

- **Result:** the function returns an `int32_t` status (0 is `RM_CGT_OK`). On success, `out` holds `uint32_t`. Nothing, but `out` is filled.
- **Errors:** The code has no `0.` start, has a wrong number of digits, has a wrong digit, or ends in 0 (`RM_CGT_INVALID_INPUT` for `code`). It fails with `RM_CGT_NO_VALUE` when a value reaches 8192. A null pointer where one is required gives `RM_CGT_NULL_POINTER`. The status is `kind + 256 * (position + 1)`, with the 0-based position of the argument in the call. Correct the named input and call again.
- **Example:**

```c
uint32_t out[8] = {0};
int32_t st = rm_cgt_octal_grundy("0.77", out, 8, NULL);
printf("status %d, out", (int)st);
for (int i = 0; i < 8; i++) printf(" %u", (unsigned)out[i]);
printf("\n");
```

```text
status 0, out 0 1 2 3 1 4 3 2
```

- **Method:** It computes each value as the mex of the values of the positions that the code allows.

### octal_period

**In plain words:** Fills in the Grundy values and tells you when they start to repeat, if the list is long enough to prove it. Use it to find the repeat of an octal game.

- **Call:** `int32_t rm_cgt_octal_period(const char *code, uint32_t *out, size_t out_len, rm_cgt_period *period, rm_cgt_error_detail *detail);` (the C name has the prefix `rm_cgt_`).
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `code` | `const char *` | none | the same text as for `octal_grundy`. Pointer: must not be `NULL`; you own it; read only. | none beyond the type |
| `out` | `uint32_t *` | none | a list to fill. Pointer: must not be `NULL`; you own it; the library writes it. | A longer list gives more proof. |
| `out_len` | `size_t` | none | how many entries to compute. | none beyond the type |
| `period` | `rm_cgt_period *` | none | `code`: the same text as for `octal_grundy`. `out`: a list to fill. A longer list gives more proof. Pointer: must not be `NULL`; you own it; the library writes it. | see the meaning |
| `detail` | `rm_cgt_error_detail *` | none | optional place for the error detail. Pointer: may be `NULL`; you own it. | none beyond the type |

- **Result:** the function returns an `int32_t` status (0 is `RM_CGT_OK`). On success, `out` holds `uint32_t`. The start and the length of the repeat, or nothing when the list is too short to prove a repeat. Nothing does not prove that no repeat exists.
- **Errors:** The code is not valid (`RM_CGT_INVALID_INPUT` for `code`), or a value reaches 8192 (`RM_CGT_NO_VALUE`). A null pointer where one is required gives `RM_CGT_NULL_POINTER`. The status is `kind + 256 * (position + 1)`, with the 0-based position of the argument in the call. Correct the named input and call again.
- **Example:**

```c
uint32_t out[16] = {0};
rm_cgt_period period = {0, 0, 0};
int32_t st = rm_cgt_octal_period("0.77", out, 16, &period, NULL);
printf("status %d, found %d, start %zu, period %zu\n", (int)st, (int)period.found, period.start, period.period);
```

```text
status 0, found 0, start 0, period 0
```

- **Method:** It fills the list and looks for the smallest repeat that the octal periodicity theorem proves.

### hex_grundy

**In plain words:** Gives the Grundy value of each heap size in a hexadecimal game. These games also allow a heap to split in three.

- **Call:** `int32_t rm_cgt_hex_grundy(const char *code, uint32_t *out, size_t out_len, rm_cgt_error_detail *detail);` (the C name has the prefix `rm_cgt_`).
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `code` | `const char *` | none | text that starts with `d0.`, where `d0` is one of `0`, `4`, `8` or `c`. Pointer: must not be `NULL`; you own it; read only. | Then come 1 to 32 lowercase hexadecimal digits. The last digit is not 0, except that a single `0` is allowed when `d0` is not `0`. |
| `out` | `uint32_t *` | none | a list to fill. Pointer: must not be `NULL`; you own it; the library writes it. | It can be empty. |
| `out_len` | `size_t` | none | how many entries to compute. | none beyond the type |
| `detail` | `rm_cgt_error_detail *` | none | optional place for the error detail. Pointer: may be `NULL`; you own it. | none beyond the type |

- **Result:** the function returns an `int32_t` status (0 is `RM_CGT_OK`). On success, `out` holds `uint32_t`. Nothing, but `out` is filled.
- **Errors:** The code is not valid (`RM_CGT_INVALID_INPUT` for `code`), or a value reaches 8192 (`RM_CGT_NO_VALUE`). A null pointer where one is required gives `RM_CGT_NULL_POINTER`. The status is `kind + 256 * (position + 1)`, with the 0-based position of the argument in the call. Correct the named input and call again.
- **Example:**

```c
uint32_t out[8] = {0};
int32_t st = rm_cgt_hex_grundy("0.6", out, 8, NULL);
printf("status %d, out", (int)st);
for (int i = 0; i < 8; i++) printf(" %u", (unsigned)out[i]);
printf("\n");
```

```text
status 0, out 0 0 1 2 0 1 2 3
```

- **Method:** It computes each value as the mex of the values of the positions that the code allows.

### birthday

**In plain words:** Tells you on which day a surreal number is made. A small number is made early. Use it to size the list for `sign_expansion`.

- **Call:** `int32_t rm_cgt_birthday(const rm_cgt_dyadic *x, uint64_t *out, rm_cgt_error_detail *detail);` (the C name has the prefix `rm_cgt_`).
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `x` | `const rm_cgt_dyadic *` | none | a dyadic rational `m / 2^k`, with `m` a 64-bit signed whole number and `k` from 0 to 62. Pointer: must not be `NULL`; you own it; read only. | none beyond the type |
| `out` | `uint64_t *` | none | where the result is written. Pointer: must not be `NULL`; you own it; the library writes it. | none beyond the type |
| `detail` | `rm_cgt_error_detail *` | none | optional place for the error detail. Pointer: may be `NULL`; you own it. | none beyond the type |

- **Result:** the function returns an `int32_t` status (0 is `RM_CGT_OK`). On success, `out` holds `uint64_t`. The birthday, a whole number of days. Zero has birthday 0.
- **Errors:** It never fails. A null pointer where one is required gives `RM_CGT_NULL_POINTER`. The status is `kind + 256 * (position + 1)`, with the 0-based position of the argument in the call. Correct the named input and call again.
- **Example:**

```c
rm_cgt_dyadic x = {3, 2};
uint64_t out = 0;
int32_t st = rm_cgt_birthday(&x, &out, NULL);
printf("status %d, out %llu\n", (int)st, (unsigned long long)out);
```

```text
status 0, out 3
```

- **Method:** An integer has its absolute value as birthday; any other number has the floor of its absolute value, plus 1, plus `k`.

### simplest_between

**In plain words:** Finds the simplest surreal number between two bounds. Use it when you know an open range and want the number that is made first.

- **Call:** `int32_t rm_cgt_simplest_between(int32_t has_lo, const rm_cgt_dyadic *lo, int32_t has_hi, const rm_cgt_dyadic *hi, rm_cgt_dyadic *out, rm_cgt_error_detail *detail);` (the C name has the prefix `rm_cgt_`).
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `has_lo` | `int32_t` | none | 1 when the lower bound is present, 0 when it is not. | none beyond the type |
| `lo` | `const rm_cgt_dyadic *` | none | dyadic rationals, or nothing for no bound. Pointer: must not be `NULL`; you own it; read only. | If both exist, `lo` is below `hi`. |
| `has_hi` | `int32_t` | none | 1 when the upper bound is present, 0 when it is not. | none beyond the type |
| `hi` | `const rm_cgt_dyadic *` | none | dyadic rationals, or nothing for no bound. Pointer: must not be `NULL`; you own it; read only. | If both exist, `lo` is below `hi`. |
| `out` | `rm_cgt_dyadic *` | none | where the result is written. Pointer: must not be `NULL`; you own it; the library writes it. | none beyond the type |
| `detail` | `rm_cgt_error_detail *` | none | optional place for the error detail. Pointer: may be `NULL`; you own it. | none beyond the type |

- **Result:** the function returns an `int32_t` status (0 is `RM_CGT_OK`). On success, `out` holds `rm_cgt_dyadic`: `num` (`int64_t`) and `exp` (`uint32_t`); the value is `num / 2^exp`. The number with the smallest birthday that lies strictly between the bounds. With no bounds, the result is 0.
- **Errors:** Both bounds exist and `lo` is not below `hi` (`RM_CGT_INVALID_INPUT` for `hi`). It fails with `RM_CGT_NO_VALUE` when the answer does not fit a dyadic rational. A null pointer where one is required gives `RM_CGT_NULL_POINTER`. The status is `kind + 256 * (position + 1)`, with the 0-based position of the argument in the call. Correct the named input and call again.
- **Example:**

```c
rm_cgt_dyadic lo = {1, 2};
rm_cgt_dyadic hi = {3, 2};
rm_cgt_dyadic out = {0, 0};
int32_t st = rm_cgt_simplest_between(1, &lo, 1, &hi, &out, NULL);
printf("status %d, out %lld/2^%u\n", (int)st, (long long)out.num, (unsigned)out.exp);
```

```text
status 0, out 1/2^1
```

- **Method:** It searches the integers and then the halves, quarters and so on, until a number lies in the range.

### sign_expansion

**In plain words:** Writes a surreal number as a path of up and down steps from 0. Use it to see the number as a list of signs.

- **Call:** `int32_t rm_cgt_sign_expansion(const rm_cgt_dyadic *x, int8_t *out, size_t out_len, size_t *len, rm_cgt_error_detail *detail);` (the C name has the prefix `rm_cgt_`).
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `x` | `const rm_cgt_dyadic *` | none | a dyadic rational. Pointer: must not be `NULL`; you own it; read only. | none beyond the type |
| `out` | `int8_t *` | none | a list of signs to fill. Pointer: must not be `NULL`; you own it; the library writes it. | It needs at least `birthday(x)` places. |
| `out_len` | `size_t` | none | how many entries to compute. | none beyond the type |
| `len` | `size_t *` | none | where the count of entries written is stored. Pointer: must not be `NULL`; you own it; the library writes it. | none beyond the type |
| `detail` | `rm_cgt_error_detail *` | none | optional place for the error detail. Pointer: may be `NULL`; you own it. | none beyond the type |

- **Result:** the function returns an `int32_t` status (0 is `RM_CGT_OK`). On success, `out` holds `int8_t`. The count of signs written. The signs are +1 or -1.
- **Errors:** `out` is too short (`RM_CGT_INVALID_INPUT` for `out`). Nothing is written then. A null pointer where one is required gives `RM_CGT_NULL_POINTER`. The status is `kind + 256 * (position + 1)`, with the 0-based position of the argument in the call. Correct the named input and call again.
- **Example:**

```c
rm_cgt_dyadic x = {3, 2};
int8_t out[8] = {0};
size_t len = 0;
int32_t st = rm_cgt_sign_expansion(&x, out, 8, &len, NULL);
printf("status %d, len %zu, signs", (int)st, len);
for (size_t i = 0; i < len; i++) printf(" %d", (int)out[i]);
printf("\n");
```

```text
status 0, len 3, signs 1 -1 1
```

- **Method:** It walks from 0 to `x` in the tree of surreal numbers and records each step.

### from_sign_expansion

**In plain words:** Turns a path of up and down steps back into a surreal number. Use it to read a list of signs.

- **Call:** `int32_t rm_cgt_from_sign_expansion(const int8_t *signs, size_t signs_len, rm_cgt_dyadic *out, rm_cgt_error_detail *detail);` (the C name has the prefix `rm_cgt_`).
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `signs` | `const int8_t *` | none | a list of +1 and -1 values. Pointer: must not be `NULL`; you own it; read only. | It can have any length. An empty list means 0. |
| `signs_len` | `size_t` | none | how many entries `signs` has. | at most the real length of the array |
| `out` | `rm_cgt_dyadic *` | none | where the result is written. Pointer: must not be `NULL`; you own it; the library writes it. | none beyond the type |
| `detail` | `rm_cgt_error_detail *` | none | optional place for the error detail. Pointer: may be `NULL`; you own it. | none beyond the type |

- **Result:** the function returns an `int32_t` status (0 is `RM_CGT_OK`). On success, `out` holds `rm_cgt_dyadic`: `num` (`int64_t`) and `exp` (`uint32_t`); the value is `num / 2^exp`. The dyadic rational at the end of the path.
- **Errors:** An entry is not +1 or -1 (`RM_CGT_INVALID_INPUT` for `signs`). It fails with `RM_CGT_NO_VALUE` when the result does not fit a dyadic rational. A null pointer where one is required gives `RM_CGT_NULL_POINTER`. The status is `kind + 256 * (position + 1)`, with the 0-based position of the argument in the call. Correct the named input and call again.
- **Example:**

```c
int8_t signs[] = {1, -1, 1};
rm_cgt_dyadic out = {0, 0};
int32_t st = rm_cgt_from_sign_expansion(signs, 3, &out, NULL);
printf("status %d, out %lld/2^%u\n", (int)st, (long long)out.num, (unsigned)out.exp);
```

```text
status 0, out 3/2^2
```

- **Method:** It walks from 0 in the tree of surreal numbers and follows each sign.

### canonical_options

**In plain words:** Gives the left and right options that build a surreal number in its simplest form. Use it to see which two numbers make `x`.

- **Call:** `int32_t rm_cgt_canonical_options(const rm_cgt_dyadic *x, rm_cgt_options *out, rm_cgt_error_detail *detail);` (the C name has the prefix `rm_cgt_`).
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `x` | `const rm_cgt_dyadic *` | none | a dyadic rational. Pointer: must not be `NULL`; you own it; read only. | none beyond the type |
| `out` | `rm_cgt_options *` | none | where the result is written. Pointer: must not be `NULL`; you own it; the library writes it. | none beyond the type |
| `detail` | `rm_cgt_error_detail *` | none | optional place for the error detail. Pointer: may be `NULL`; you own it. | none beyond the type |

- **Result:** the function returns an `int32_t` status (0 is `RM_CGT_OK`). On success, `out` holds `rm_cgt_options`: `has_left` and `has_right` (`int32_t` flags), `left` and `right` (`rm_cgt_dyadic`). A pair. Each side is a number or nothing. Zero has no options. A whole number has only the option toward zero.
- **Errors:** It never fails. A null pointer where one is required gives `RM_CGT_NULL_POINTER`. The status is `kind + 256 * (position + 1)`, with the 0-based position of the argument in the call. Correct the named input and call again.
- **Example:**

```c
rm_cgt_dyadic x = {3, 2};
rm_cgt_options out = {0, 0, {0, 0}, {0, 0}};
int32_t st = rm_cgt_canonical_options(&x, &out, NULL);
printf("status %d, left %d (%lld/2^%u), right %d (%lld/2^%u)\n", (int)st,
       (int)out.has_left, (long long)out.left.num, (unsigned)out.left.exp,
       (int)out.has_right, (long long)out.right.num, (unsigned)out.right.exp);
```

```text
status 0, left 1 (1/2^1), right 1 (1/2^0)
```

- **Method:** For `m / 2^k` with `k` at least 1, the options are `x` minus `1 / 2^k` and `x` plus `1 / 2^k`.

### blue_red_string_value

**In plain words:** Gives the value of a stalk of blue and red edges. Blue edges help the left player. Red edges help the right player.

- **Call:** `int32_t rm_cgt_blue_red_string_value(const uint8_t *blue, size_t blue_len, rm_cgt_dyadic *out, rm_cgt_error_detail *detail);` (the C name has the prefix `rm_cgt_`).
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `blue` | `const uint8_t *` | none | a list of true or false values, from the ground up. Pointer: must not be `NULL`; you own it; read only. | True is a blue edge. False is a red edge. The list can be empty. |
| `blue_len` | `size_t` | none | how many entries `blue` has. | at most the real length of the array |
| `out` | `rm_cgt_dyadic *` | none | where the result is written. Pointer: must not be `NULL`; you own it; the library writes it. | none beyond the type |
| `detail` | `rm_cgt_error_detail *` | none | optional place for the error detail. Pointer: may be `NULL`; you own it. | none beyond the type |

- **Result:** the function returns an `int32_t` status (0 is `RM_CGT_OK`). On success, `out` holds `rm_cgt_dyadic`: `num` (`int64_t`) and `exp` (`uint32_t`); the value is `num / 2^exp`. The exact value, a dyadic rational. An empty list gives 0.
- **Errors:** The value does not fit a dyadic rational (`RM_CGT_NO_VALUE`). A null pointer where one is required gives `RM_CGT_NULL_POINTER`. The status is `kind + 256 * (position + 1)`, with the 0-based position of the argument in the call. Correct the named input and call again.
- **Example:**

```c
uint8_t blue[] = {1, 0, 1};
rm_cgt_dyadic out = {0, 0};
int32_t st = rm_cgt_blue_red_string_value(blue, 3, &out, NULL);
printf("status %d, out %lld/2^%u\n", (int)st, (long long)out.num, (unsigned)out.exp);
```

```text
status 0, out 3/2^2
```

- **Method:** It uses Berlekamp's rule: the first run of one colour counts whole, and each later edge counts half as much as the one before.

### green_tree_value

**In plain words:** Gives the nimber of a green tree. Both players may cut any edge of a green tree. Use it to find who wins.

- **Call:** `int32_t rm_cgt_green_tree_value(const uint32_t *parent, size_t parent_len, uint64_t *out, rm_cgt_error_detail *detail);` (the C name has the prefix `rm_cgt_`).
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `parent` | `const uint32_t *` | none | a list with one entry for each edge. Pointer: must not be `NULL`; you own it; read only. | Vertex 0 is the ground. Entry `i - 1` is the parent of vertex `i`, and it must be below `i`. There are at most 256 edges. |
| `parent_len` | `size_t` | none | how many entries `parent` has. | at most the real length of the array |
| `out` | `uint64_t *` | none | where the result is written. Pointer: must not be `NULL`; you own it; the library writes it. | none beyond the type |
| `detail` | `rm_cgt_error_detail *` | none | optional place for the error detail. Pointer: may be `NULL`; you own it. | none beyond the type |

- **Result:** the function returns an `int32_t` status (0 is `RM_CGT_OK`). On success, `out` holds `uint64_t`. The nimber of the tree. An empty list gives 0.
- **Errors:** A parent index is not below its vertex, or there are more than 256 edges (`RM_CGT_INVALID_INPUT` for `parent`). It fails with `RM_CGT_NO_VALUE` when a value does not fit. A null pointer where one is required gives `RM_CGT_NULL_POINTER`. The status is `kind + 256 * (position + 1)`, with the 0-based position of the argument in the call. Correct the named input and call again.
- **Example:**

```c
uint32_t parent[] = {0, 0, 1};
uint64_t out = 0;
int32_t st = rm_cgt_green_tree_value(parent, 3, &out, NULL);
printf("status %d, out %llu\n", (int)st, (unsigned long long)out);
```

```text
status 0, out 3
```

- **Method:** It uses the colon principle: the value of a vertex is the nim sum of the values of its children, each plus 1.

### green_graph_value

**In plain words:** Gives the nimber of a green drawing that may have loops and cycles. Use it when the picture is not a tree.

- **Call:** `int32_t rm_cgt_green_graph_value(const uint32_t *edges, size_t edges_len, uint64_t *out, rm_cgt_error_detail *detail);` (the C name has the prefix `rm_cgt_`).
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `edges` | `const uint32_t *` | none | a list of pairs of vertex labels, from 0 to 256. Pointer: must not be `NULL`; you own it; read only. | Label 0 is the ground. There are at most 256 edges. |
| `edges_len` | `size_t` | none | how many entries `edges` has. | at most the real length of the array |
| `out` | `uint64_t *` | none | where the result is written. Pointer: must not be `NULL`; you own it; the library writes it. | none beyond the type |
| `detail` | `rm_cgt_error_detail *` | none | optional place for the error detail. Pointer: may be `NULL`; you own it. | none beyond the type |

- **Result:** the function returns an `int32_t` status (0 is `RM_CGT_OK`). On success, `out` holds `uint64_t`. The nimber of the drawing. An empty list gives 0.
- **Errors:** There are more than 256 edges or a label is above 256 (`RM_CGT_INVALID_INPUT` for `edges`). It fails with `RM_CGT_NO_VALUE` on overflow. A null pointer where one is required gives `RM_CGT_NULL_POINTER`. The status is `kind + 256 * (position + 1)`, with the 0-based position of the argument in the call. Correct the named input and call again.
- **Example:**

```c
uint32_t edges[] = {0, 1, 1, 2};
uint64_t out = 0;
int32_t st = rm_cgt_green_graph_value(edges, 4, &out, NULL);
printf("status %d, out %llu\n", (int)st, (unsigned long long)out);
```

```text
status 0, out 2
```

- **Method:** It finds the bridges of the drawing, fuses the other parts, and uses the colon principle.

### wythoff_pair

**In plain words:** Gives the `k`-th losing position of Wythoff's game. Use it to list all losing positions in order.

- **Call:** `int32_t rm_cgt_wythoff_pair(uint64_t k, rm_cgt_pair *out, rm_cgt_error_detail *detail);` (the C name has the prefix `rm_cgt_`).
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `k` | `uint64_t` | none | the index of the pair, from 0 to 2^64 - 1. | It has no unit. |
| `out` | `rm_cgt_pair *` | none | where the result is written. Pointer: must not be `NULL`; you own it; the library writes it. | none beyond the type |
| `detail` | `rm_cgt_error_detail *` | none | optional place for the error detail. Pointer: may be `NULL`; you own it. | none beyond the type |

- **Result:** the function returns an `int32_t` status (0 is `RM_CGT_OK`). On success, `out` holds `rm_cgt_pair`: `found` (`int32_t`, 1 when a pair is present), `a` and `b` (`uint64_t`, tokens in each heap). Two heap sizes in tokens, the smaller first. The index 0 gives (0, 0).
- **Errors:** The larger heap does not fit in 64 bits (`RM_CGT_NO_VALUE`). A null pointer where one is required gives `RM_CGT_NULL_POINTER`. The status is `kind + 256 * (position + 1)`, with the 0-based position of the argument in the call. Correct the named input and call again.
- **Example:**

```c
rm_cgt_pair out = {0, 0, 0};
int32_t st = rm_cgt_wythoff_pair(10, &out, NULL);
printf("status %d, found %d, a %llu, b %llu\n", (int)st, (int)out.found, (unsigned long long)out.a, (unsigned long long)out.b);
```

```text
status 0, found 1, a 16, b 26
```

- **Method:** The smaller heap is `k` times the golden ratio, rounded down. The larger heap is the smaller one plus `k`.

### is_wythoff_p_position

**In plain words:** Tells you if the player to move loses at Wythoff's game. Use it to check a position.

- **Call:** `int32_t rm_cgt_is_wythoff_p_position(uint64_t a, uint64_t b, int32_t *out, rm_cgt_error_detail *detail);` (the C name has the prefix `rm_cgt_`).
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `a` | `uint64_t` | tokens | the two heap sizes in tokens, each from 0 to 2^64 - 1. | The order does not matter. |
| `b` | `uint64_t` | tokens | the two heap sizes in tokens, each from 0 to 2^64 - 1. | The order does not matter. |
| `out` | `int32_t *` | none | where the result is written. Pointer: must not be `NULL`; you own it; the library writes it. | none beyond the type |
| `detail` | `rm_cgt_error_detail *` | none | optional place for the error detail. Pointer: may be `NULL`; you own it. | none beyond the type |

- **Result:** the function returns an `int32_t` status (0 is `RM_CGT_OK`). On success, `out` holds `int32_t`. True when the player to move loses. The position (0, 0) gives true.
- **Errors:** It never fails. A null pointer where one is required gives `RM_CGT_NULL_POINTER`. The status is `kind + 256 * (position + 1)`, with the 0-based position of the argument in the call. Correct the named input and call again.
- **Example:**

```c
int32_t out = 0;
int32_t st = rm_cgt_is_wythoff_p_position(16, 26, &out, NULL);
printf("status %d, out %d\n", (int)st, (int)out);
```

```text
status 0, out 1
```

- **Method:** It checks if the pair is one of the pairs from `wythoff_pair`.

### wythoff_winning_move

**In plain words:** Tells you what heap sizes to leave so that you win at Wythoff's game. A move takes tokens from one heap, or the same number from both.

- **Call:** `int32_t rm_cgt_wythoff_winning_move(uint64_t a, uint64_t b, rm_cgt_pair *out, rm_cgt_error_detail *detail);` (the C name has the prefix `rm_cgt_`).
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `a` | `uint64_t` | tokens | the two heap sizes in tokens, each from 0 to 2^64 - 1. | none beyond the type |
| `b` | `uint64_t` | tokens | the two heap sizes in tokens, each from 0 to 2^64 - 1. | none beyond the type |
| `out` | `rm_cgt_pair *` | none | where the result is written. Pointer: must not be `NULL`; you own it; the library writes it. | none beyond the type |
| `detail` | `rm_cgt_error_detail *` | none | optional place for the error detail. Pointer: may be `NULL`; you own it. | none beyond the type |

- **Result:** the function returns an `int32_t` status (0 is `RM_CGT_OK`). On success, `out` holds `rm_cgt_pair`: `found` (`int32_t`, 1 when a pair is present), `a` and `b` (`uint64_t`, tokens in each heap). The new heap sizes, in the same order as the input. The result is nothing when the position is already losing.
- **Errors:** It never fails. A null pointer where one is required gives `RM_CGT_NULL_POINTER`. The status is `kind + 256 * (position + 1)`, with the 0-based position of the argument in the call. Correct the named input and call again.
- **Example:**

```c
rm_cgt_pair out = {0, 0, 0};
int32_t st = rm_cgt_wythoff_winning_move(10, 12, &out, NULL);
printf("status %d, found %d, a %llu, b %llu\n", (int)st, (int)out.found, (unsigned long long)out.a, (unsigned long long)out.b);
```

```text
status 0, found 1, a 10, b 6
```

- **Method:** It finds a losing position that one move can reach, and it keeps the most tokens.

### thermograph_of_number

**In plain words:** Builds the thermograph of a surreal number. Use it as a base to build the thermograph of a game.

- **Call:** `int32_t rm_cgt_thermograph_of_number(const rm_cgt_dyadic *x, rm_cgt_thermograph *out, rm_cgt_error_detail *detail);` (the C name has the prefix `rm_cgt_`).
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `x` | `const rm_cgt_dyadic *` | none | a dyadic rational. Pointer: must not be `NULL`; you own it; read only. | none beyond the type |
| `out` | `rm_cgt_thermograph *` | none | where the result is written. Pointer: must not be `NULL`; you own it; the library writes it. | none beyond the type |
| `detail` | `rm_cgt_error_detail *` | none | optional place for the error detail. Pointer: may be `NULL`; you own it. | none beyond the type |

- **Result:** the function returns an `int32_t` status (0 is `RM_CGT_OK`). On success, `out` holds `rm_cgt_thermograph`: `mast` and `temperature` (`rm_cgt_dyadic`), `left_len` and `right_len` (`size_t`), `left` and `right` (arrays of 32 `[temperature, value]` pairs of `rm_cgt_dyadic`; unused entries are zero). A `Thermograph`. A whole number has temperature -1. Another number `m / 2^k` has temperature -1 / 2^k.
- **Errors:** A coordinate does not fit a dyadic rational, or a wall needs more than 32 points (`RM_CGT_NO_VALUE`). A null pointer where one is required gives `RM_CGT_NULL_POINTER`. The status is `kind + 256 * (position + 1)`, with the 0-based position of the argument in the call. Correct the named input and call again.
- **Example:**

```c
rm_cgt_dyadic x = {3, 2};
rm_cgt_thermograph t;
int32_t st = rm_cgt_thermograph_of_number(&x, &t, NULL);
printf("status %d, mast %lld/2^%u, temperature %lld/2^%u\n", (int)st,
       (long long)t.mast.num, (unsigned)t.mast.exp,
       (long long)t.temperature.num, (unsigned)t.temperature.exp);
```

```text
status 0, mast 3/2^2, temperature -1/2^2
```

- **Method:** It builds two vertical walls at the value of the number.


## Errors

Success is 0. A failure with an argument has the status `kind + 256 * (position + 1)`. The `position` is the 0-based position of the argument in the C parameter list. Inputs, lengths and outputs all count. Without an argument, the status is the kind alone.

| Constant | Kind | Name | When |
| -------- | ---- | ---- | ---- |
| `RM_CGT_OK` | 0 | `ok` | The call worked. |
| `RM_CGT_INVALID_INPUT` | 1 | `invalid_input` | An input is wrong. Correct the input. |
| `RM_CGT_NO_VALUE` | 2 | `no_value` | The input is valid, but the exact result does not fit the result type. |
| `RM_CGT_NULL_POINTER` | 3 | `null_pointer` | A required pointer is `NULL`. |
| `RM_CGT_PANIC` | 4 | `panic` | A fault inside the library was caught. |
| `RM_CGT_UNKNOWN_ERROR` | 5 | `unknown_error` | A kind that this version does not know. |

How to read an error:

- `int32_t rm_cgt_error_kind(int32_t code)` returns the kind (the low byte, `code & 255`).
- `const char *rm_cgt_error_kind_name(int32_t code)` takes the full code and returns the name, or `"unknown"`. The strings are static. Do not free or change them.
- `code / 256 - 1` is the argument position, only for a code that has an argument.
- A non-null `detail` receives the full code, the core field name (`field`) and a sentence (`reason`). On success the whole struct is zero. `NULL` is allowed.
- `const char *rm_cgt_version(void)` returns the library version.

## Number types

The shared [number-form index](number-forms.tsv) marks every added form as `-`:
these functions use exact integers, nimbers and dyadic fractions. There are no
`_f32`, `_ratio` or `_i64` exports and no `rm_ratio` input type. The generated
[C coverage report](c-number-forms.tsv) gives the reason for each function,
including functions with lists or structures. The library allocates no memory.

C silently converts an `int64_t` to `double`, even above `2^53`. Keep integer
arguments in their declared integer types. For example, `9007199254740993`
remains exact as a heap size or as the numerator of `rm_cgt_dyadic` with
exponent zero. `rm_cgt_nim_square(2, &out, NULL)` succeeds with `out = 3`;
the dyadic `{3, 1}` means `3/2`. There is no rounded ratio input to reject,
no ratio denominator that can be zero, and no conversion to the range of `float`.

| C type | Meaning |
| ------ | ------- |
| `uint64_t` | A nimber, a heap size or an index: 0 to 2^64 - 1. |
| `uint32_t` | A small count or a vertex number. |
| `size_t`, `int32_t` | A length or an index; a flag or status (0 or 1 for a flag). |
| `rm_cgt_dyadic` | `num / 2^exp`: `int64_t num` and `uint32_t exp` (at most 62). Results are in lowest terms. |
| `rm_cgt_u128` | A 128-bit nimber: `lo` and `hi`, the low and high 64 bits. |
| `rm_cgt_pair`, `rm_cgt_nim_move`, `rm_cgt_period`, `rm_cgt_options`, `rm_cgt_thermograph` | Result structs with a `found` flag or `has_*` flags. A missing optional result is a success with the flag 0 and zero fields. |
| `const char *` | Text: zero-terminated UTF-8. |

There are no `_f32` functions: the library uses integers, nimbers and dyadic fractions, so there is no single-precision form. Pointers are not null, except `detail`. Arrays of length 0 still need a non-null pointer. You own all memory. The library allocates nothing and keeps no pointer after the call.

## Accuracy

Every result is exact. The tests call each function from C and compare every output field with the Rust core and with stored reference results. The comparison is equality, with no tolerance. The largest error is 0.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-cgt/blob/main/CHANGELOG.d/).

- **Unreleased:** the C library `capi/` has 36 functions (all except `thermograph`), status codes and error details. The header is `capi/include/ricemath_cgt.h`. It declares 39 exports: the 36 functions and 3 helpers (`rm_cgt_error_kind`, `rm_cgt_error_kind_name` and `rm_cgt_version`).
- **0.1.1 (2026-12-08):** the Rust crate `ricemath-cgt`.
- **0.1.0 (2026-12-07):** the first release of the Rust crate.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-cgt/issues).

## Technical notes

`capi/` is a thin C99 layer over 36 Rust functions, with the same exact results.
It builds static and shared libraries and allocates nothing.
There are no `_f32` functions: computation uses integers, nimbers and dyadic
rationals. `unsafe` is confined to the C boundary; the core forbids it.
`thermograph(left: &[Thermograph], right: &[Thermograph])` is skipped for
The thermograph export is not yet in the C layer: the core type has private
fields and no public constructor from wall data. The existing `rm_cgt_thermograph` struct is an
output mirror, not a core input type; its C layout cannot be reinterpreted as
the Rust type. Exporting this function requires a public core constructor
before the C layer can validate and convert option arrays and call the core.
Changing the core is outside this row. `thermograph_of_number` remains available,
and fixture rows for `thermograph` remain counted as skipped by the C replay.

### Build checks

For a `no_std` firmware target, the gate builds only the static library:

```sh
cargo rustc --offline --locked -j 2 --release -p ricemath-cgt-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
```

Install that Rust target before building. Link only one Rust static library into
a firmware image. With `std`, a caught panic returns `RM_CGT_PANIC`. The bare-metal
`no_std` build has no unwinding; its panic handler loops.

### Arguments and outputs

Arguments follow the Rust function's order, then the outputs. Every computing
function returns an `int32_t` status and takes a final `rm_cgt_error_detail *detail`;
`NULL` is allowed for this detail pointer. The three query functions below have
no detail argument. A slice becomes a pointer and a `size_t` element count.
An optional bound becomes an `int32_t` flag (0 or 1) and a dyadic pointer.
That pointer must be nonnull even when the flag is 0.

All other pointers must be nonnull, including arrays of length 0. They must be
aligned and valid for the requested access and length (at most `isize::MAX`
bytes). An output must not overlap any other argument. These validity and
overlap requirements are the caller's responsibility; only null is checked.
The `code` string is zero-terminated UTF-8. `blue` contains bytes 0 (Red/Right)
and 1 (Blue/Left), ordered from the ground upward. Signs are `int8_t` +1 or -1.

Scalar and struct outputs are written only on success. An output array may hold
partial values after `RM_CGT_NO_VALUE`. A missing optional result is successful:
its flag is 0 and its other fields are zero. Boolean results are 0 or 1.
The output length selects the Grundy prefix, starting at heap size 0.
The limits and validation rules of the [Rust API](https://github.com/ricemath/ricemath-cgt/blob/main/README.md) apply here too.

Lengths and indices count elements and are zero-based where they identify an
entry. Graph `edges_len` counts endpoints, must be even and at most 512;
labels are at most 256, with vertex 0 as ground. Loops and parallel edges
are allowed; floating components contribute nothing.
`parent[i - 1]` is the parent of vertex `i`, with ground vertex 0.

### Structs

Use the generated declarations rather than duplicating ABI layouts:

| C struct (table shorthand) | Fields in declaration order | Meaning |
|---|---|---|
| `rm_cgt_dyadic` (`D`) | `int64_t num; uint32_t exp;` | `num / 2^exp`; results in lowest terms, `exp <= 62` |
| `rm_cgt_pair` (`Pair`) | `int32_t found; uint64_t a, b;` | Pair present when `found == 1` |
| `rm_cgt_nim_move` (`Move`) | `int32_t found; size_t heap; uint64_t size;` | Move present, heap index, tokens left |
| `rm_cgt_period` (`Period`) | `int32_t found; size_t start, period;` | Period present, first periodic heap size, length |
| `rm_cgt_options` (`Options`) | `int32_t has_left, has_right; rm_cgt_dyadic left, right;` | Independent presence flags and values |
| `rm_cgt_thermograph` (`Graph`) | `rm_cgt_dyadic mast, temperature; size_t left_len, right_len; rm_cgt_dyadic left[32][2], right[32][2];` | Each wall entry is `[temperature, value]`; unused entries are zero |
| `rm_cgt_error_detail` | See layout below | Caller-owned code, field and reason |

`RM_CGT_MAX_POINTS` is 32, the capacity of each wall.

### Status codes and error details

Success is 0. A failure with an argument is
`kind + 256 * (position + 1)`, where `position` is its 0-based position in the
C parameter list. Inputs, lengths and outputs all count. Without an associated
argument, the status is the kind alone.

| Constant | Kind | Name |
|---|---|---|
| `RM_CGT_OK` | 0 | `ok` |
| `RM_CGT_INVALID_INPUT` | 1 | `invalid_input` |
| `RM_CGT_NO_VALUE` | 2 | `no_value` |
| `RM_CGT_NULL_POINTER` | 3 | `null_pointer` |
| `RM_CGT_PANIC` | 4 | `panic` |
| `RM_CGT_UNKNOWN_ERROR` | 5 | `unknown_error` |

For example, equal bounds of 3 in `rm_cgt_simplest_between` give 1025:
`1 + 256 * (3 + 1)`. The offending C argument is `hi`, at position 3 after
`has_lo`, `lo`, `has_hi`. `rm_cgt_error_kind(1025)` returns 1 (the low byte,
`code & 255`); `rm_cgt_error_kind_name(1025)` takes the full code and returns
`"invalid_input"`. Decode the position with `code / 256 - 1` only for a code
that includes an argument. A bad dyadic exponent uses the position of its
containing dyadic pointer; the detail field remains the core name `exp`.

`int32_t rm_cgt_error_kind(int32_t code)` extracts the kind.
`const char *rm_cgt_error_kind_name(int32_t code)` names it (`"unknown"` for an
unrecognized kind). `const char *rm_cgt_version(void)` returns the crate version.
Returned strings are static and must not be freed or modified.
The library keeps no stored error state, so a code stays correct when a task
moves to another thread.

A nonnull `detail` receives the full code, core field name and reason, including
core error texts. The field identifies the core name; the code identifies the C
argument. Text fields are zero-terminated UTF-8, truncated at a character boundary
to leave room for the terminator. On success the entire detail is zero.
Use one detail struct for each call in progress; it must be aligned, writable,
and must not overlap any other argument. Null is allowed and does not itself
cause a null-pointer error.

`rm_cgt_error_detail` is 208 bytes on every supported target, with these offsets:

| Field | C type | Byte offset |
|---|---|---|
| `code` | `int32_t` | 0 |
| `set` | `uint32_t` | 4 |
| `expected` | `uint64_t` | 8 |
| `found` | `uint64_t` | 16 |
| `index` | `uint64_t` | 24 |
| `expected_value` | `double` | 32 |
| `found_value` | `double` | 40 |
| `field` | `char[32]` | 48 |
| `reason` | `char[128]` | 80 |

Numeric fields are valid only when their bit is present in `set`:
`RM_CGT_DETAIL_EXPECTED` = 1, `RM_CGT_DETAIL_FOUND` = 2,
`RM_CGT_DETAIL_INDEX` = 4, `RM_CGT_DETAIL_EXPECTED_VALUE` = 8,
`RM_CGT_DETAIL_FOUND_VALUE` = 16. This library's errors hold no numbers:
`set` and the five numeric payload fields are always 0. The reserved `double` fields
do not change the exact arithmetic API.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
