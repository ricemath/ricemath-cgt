# @ricemath/cgt, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-cgt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cgt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cgt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cgt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cgt/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cgt/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cgt/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cgt/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cgt/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cgt/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cgt/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cgt/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cgt/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cgt/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cgt/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cgt/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cgt/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-cgt/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-cgt/blob/main/blood/README.md)

`ricemath-cgt` is a library of exact answers for two-player games with no luck. In these games, two players take turns, and the player who cannot move loses. Think of a pile of coins: each player takes some coins in turn, and the one who takes the last coin wins. The library tells you who wins, which move to play, and what value a position has. It never rounds a result. When the library cannot give an exact answer, it says so and does not guess. Game designers, puzzle makers, students and researchers use it. For example, take three piles of 3, 4 and 5 coins. Call `nim_winning_move` with the list `[3, 4, 5]`. It tells you to reduce the first pile to 1 coin, and then the other player is in a losing position.

This package is the JavaScript and TypeScript form of the library. Every number comes from a packaged `.wasm` file (WebAssembly, a compact program format that runs in Node and in browsers). The JavaScript code only moves values in and out of the module. The package has type declarations for TypeScript.

## Install

```sh
npm install @ricemath/cgt
```

- Node 22 or later, or a browser that runs WebAssembly. Any platform that runs these works.
- The package is an ES module only. Use `import`, not `require`.
- The package version is 0.1.1 (npm, 2026-12-12).

Import line:

```js
import { load, CgtError } from '@ricemath/cgt';
```

## Quick start

### Node

A program that gets a result:

```js
import { load } from '@ricemath/cgt';

const m = await load();
console.log(m.f64.nimProduct(2n, 3n)); // 1n
console.log(m.f64.nimSquare(2n)); // 3n
```

A program that shows an error:

```js
import { load, CgtError } from '@ricemath/cgt';

const m = await load();
try {
  m.f64.nimInverse(0n);
} catch (e) {
  if (e instanceof CgtError) {
    console.log(e.code); // invalid_input
    console.log(e.input); // a
    console.log(e.status); // 257
  }
}
```

### Browser

Call `load()` with no argument. Node reads the file `cgt.wasm` next to `cgt.js`. A browser fetches `cgt.wasm` from the URL next to `cgt.js`.

A bundler can move the `.wasm` file. In that case, give `load()` the bytes of the file (an `ArrayBuffer` or a typed array). You can also give it a `WebAssembly.Module`.

```js
import { load } from '@ricemath/cgt';

const bytes = await (await fetch('/assets/cgt.wasm')).arrayBuffer();
const m = await load(bytes);
console.log(m.f64.nimProduct(2n, 3n));
```

## Functions

Each function is a member of `m.f64`. `m.f64.call(name, args)` calls a function by name on raw slots. In the sections below, each example uses the name `f64` for `m.f64` and prints its result with `console.log`.

- [nimProduct](#nimproduct): Multiplies two nimbers by the nimber rules.
- [nimSquare](#nimsquare): Gives the nim product of a nimber with itself.
- [nimPower](#nimpower): Multiplies a nimber by itself `e` times under the nimber rules.
- [nimInverse](#niminverse): Finds the nimber that gives 1 when you multiply it with `a`.
- [nimSqrt](#nimsqrt): Finds the square root of a nimber.
- [nimTrace](#nimtrace): Reduces a nimber to a single bit, 0 or 1.
- [nimOrder](#nimorder): Tells you how many times you must multiply a nimber by itself to get 1.
- [nimDiscreteLog](#nimdiscretelog): Finds the exponent that turns one nimber into another.
- [nimIsPrimitive](#nimisprimitive): Tells you if a nimber makes all other non-zero nimbers when you take its powers.
- [nimProduct128](#nimproduct128): Multiplies two large nimbers by the nimber rules.
- [nimSquare128](#nimsquare128): Gives the nim square of a large nimber.
- [nimPower128](#nimpower128): Raises a large nimber to a power.
- [nimInverse128](#niminverse128): Finds the inverse of a large nimber.
- [nimWinningMove](#nimwinningmove): Tells you which heap to reduce, and to what size, so that you win at nim.
- [misereNimIsPPosition](#miserenimispposition): Tells you if the player to move loses at nim when the last token loses.
- [mooreNimIsPPosition](#moorenimispposition): Tells you if the player to move loses at Moore's nim.
- [staircaseNimWinningMove](#staircasenimwinningmove): Tells you which move wins at staircase nim.
- [laskerNimGrundy](#laskernimgrundy): Gives the Grundy value of one heap in Lasker's nim.
- [laskerNimIsPPosition](#laskernimispposition): Tells you if the player to move loses at Lasker's nim.
- [subtractionGrundy](#subtractiongrundy): Gives the Grundy value of each heap size in a game where a move removes a number of tokens from a fixed list.
- [subtractionPeriod](#subtractionperiod): Tells you when the Grundy values of a subtraction game start to repeat and how long the repeating part is.
- [octalGrundy](#octalgrundy): Gives the Grundy value of each heap size in an octal game.
- [octalPeriod](#octalperiod): Fills in the Grundy values and tells you when they start to repeat, if the list is long enough to prove it.
- [hexGrundy](#hexgrundy): Gives the Grundy value of each heap size in a hexadecimal game.
- [birthday](#birthday): Tells you on which day a surreal number is made.
- [simplestBetween](#simplestbetween): Finds the simplest surreal number between two bounds.
- [signExpansion](#signexpansion): Writes a surreal number as a path of up and down steps from 0.
- [fromSignExpansion](#fromsignexpansion): Turns a path of up and down steps back into a surreal number.
- [canonicalOptions](#canonicaloptions): Gives the left and right options that build a surreal number in its simplest form.
- [blueRedStringValue](#blueredstringvalue): Gives the value of a stalk of blue and red edges.
- [greenTreeValue](#greentreevalue): Gives the nimber of a green tree.
- [greenGraphValue](#greengraphvalue): Gives the nimber of a green drawing that may have loops and cycles.
- [wythoffPair](#wythoffpair): Gives the `k`-th losing position of Wythoff's game.
- [isWythoffPPosition](#iswythoffpposition): Tells you if the player to move loses at Wythoff's game.
- [wythoffWinningMove](#wythoffwinningmove): Tells you what heap sizes to leave so that you win at Wythoff's game.
- [thermographOfNumber](#thermographofnumber): Builds the thermograph of a surreal number.
- [thermograph](#thermograph): Builds the thermograph of a game from the thermographs of its left and right options.
- `load`: loads the module. `STATUS` and `CgtError` hold the status codes and the error class (see Errors).

### nimProduct

**In plain words:** Multiplies two nimbers by the nimber rules. Use it when you work with Grundy values and need the nimber product of two values.

- **Call:** `m.f64.nimProduct(a, b)`, signature `nimProduct(a: U64, b: U64): bigint`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `a` | `U64` (`bigint`, or a safe integer `number`) | none | nimbers, whole numbers from 0 to 2^64 - 1 | They have no unit. |
| `b` | `U64` (`bigint`, or a safe integer `number`) | none | nimbers, whole numbers from 0 to 2^64 - 1 | They have no unit. |

- **Result:** `bigint`. The nim product, a whole number from 0 to 2^64 - 1.
- **Errors:** It never fails. A wrong argument count or a value of the wrong type gives `CgtError` with `code` `bad_call`. Correct the named input and call again.
- **Example:**

```js
console.log(f64.nimProduct(2n, 3n));
```

```text
1n
```

- **Method:** It splits each number in two halves and multiplies the halves with the nimber rules.

### nimSquare

**In plain words:** Gives the nim product of a nimber with itself. Use it when you need `a` times `a` under the nimber rules.

- **Call:** `m.f64.nimSquare(a)`, signature `nimSquare(a: U64): bigint`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `a` | `U64` (`bigint`, or a safe integer `number`) | none | a nimber from 0 to 2^64 - 1 | It has no unit. |

- **Result:** `bigint`. The nim square, a whole number from 0 to 2^64 - 1.
- **Errors:** It never fails. A wrong argument count or a value of the wrong type gives `CgtError` with `code` `bad_call`. Correct the named input and call again.
- **Example:**

```js
console.log(f64.nimSquare(2n));
```

```text
3n
```

- **Method:** It calls the nim product with the same number twice.

### nimPower

**In plain words:** Multiplies a nimber by itself `e` times under the nimber rules. Use it for repeated nimber products.

- **Call:** `m.f64.nimPower(a, e)`, signature `nimPower(a: U64, e: U64): bigint`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `a` | `U64` (`bigint`, or a safe integer `number`) | none | a nimber from 0 to 2^64 - 1 | none beyond the type |
| `e` | `U64` (`bigint`, or a safe integer `number`) | none | the exponent, a whole number from 0 to 2^64 - 1 | Neither has a unit. |

- **Result:** `bigint`. The nim power. An exponent of 0 gives 1, also when `a` is 0.
- **Errors:** It never fails. A wrong argument count or a value of the wrong type gives `CgtError` with `code` `bad_call`. Correct the named input and call again.
- **Example:**

```js
console.log(f64.nimPower(2n, 3n));
```

```text
1n
```

- **Method:** It squares and multiplies along the bits of the exponent.

### nimInverse

**In plain words:** Finds the nimber that gives 1 when you multiply it with `a`. Use it to divide in nimber arithmetic.

- **Call:** `m.f64.nimInverse(a)`, signature `nimInverse(a: U64): bigint`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `a` | `U64` (`bigint`, or a safe integer `number`) | none | a nimber from 1 to 2^64 - 1 | It has no unit. |

- **Result:** `bigint`. The nimber `x` with `a` times `x` equal to 1.
- **Errors:** `a` is 0. The error is `CgtError` with `code` `invalid_input` for `a`. A wrong argument count or a value of the wrong type gives `CgtError` with `code` `bad_call`. Correct the named input and call again.
- **Example:**

```js
console.log(f64.nimInverse(2n));
```

```text
3n
```

- **Method:** It raises `a` to the power 2^64 - 2.

### nimSqrt

**In plain words:** Finds the square root of a nimber. Every nimber has exactly one square root, so you can always ask.

- **Call:** `m.f64.nimSqrt(a)`, signature `nimSqrt(a: U64): bigint`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `a` | `U64` (`bigint`, or a safe integer `number`) | none | a nimber from 0 to 2^64 - 1 | It has no unit. |

- **Result:** `bigint`. The nimber whose nim square is `a`.
- **Errors:** It never fails. A wrong argument count or a value of the wrong type gives `CgtError` with `code` `bad_call`. Correct the named input and call again.
- **Example:**

```js
console.log(f64.nimSqrt(4n));
```

```text
7n
```

- **Method:** It raises `a` to the power 2^63, which undoes squaring.

### nimTrace

**In plain words:** Reduces a nimber to a single bit, 0 or 1. Use it when you study the structure of the nimber field.

- **Call:** `m.f64.nimTrace(a)`, signature `nimTrace(a: U64): bigint`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `a` | `U64` (`bigint`, or a safe integer `number`) | none | a nimber from 0 to 2^64 - 1 | It has no unit. |

- **Result:** `bigint`. 0 or 1, as a whole number.
- **Errors:** It never fails. A wrong argument count or a value of the wrong type gives `CgtError` with `code` `bad_call`. Correct the named input and call again.
- **Example:**

```js
console.log(f64.nimTrace(2n));
```

```text
0n
```

- **Method:** It adds (XOR) the 64 powers `a`, `a` squared, `a` to the power 4, and so on.

### nimOrder

**In plain words:** Tells you how many times you must multiply a nimber by itself to get 1. Use it to learn how large the cycle of a nimber is.

- **Call:** `m.f64.nimOrder(a)`, signature `nimOrder(a: U64): bigint`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `a` | `U64` (`bigint`, or a safe integer `number`) | none | a nimber from 1 to 2^64 - 1 | It has no unit. |

- **Result:** `bigint`. The smallest exponent `e` above 0 with `a` to the power `e` equal to 1.
- **Errors:** `a` is 0. The error is `CgtError` with `code` `invalid_input` for `a`. A wrong argument count or a value of the wrong type gives `CgtError` with `code` `bad_call`. Correct the named input and call again.
- **Example:**

```js
console.log(f64.nimOrder(2n));
```

```text
3n
```

- **Method:** It starts from 2^64 - 1 and removes each prime factor that is not needed.

### nimDiscreteLog

**In plain words:** Finds the exponent that turns one nimber into another. Use it when you know `base` and the target `a`, and you want the power.

- **Call:** `m.f64.nimDiscreteLog(base, a)`, signature `nimDiscreteLog(base: U64, a: U64): bigint`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `base` | `U64` (`bigint`, or a safe integer `number`) | none | a nimber from 1 to 2^64 - 1 | none beyond the type |
| `a` | `U64` (`bigint`, or a safe integer `number`) | none | a nimber from 1 to 2^64 - 1 | Neither has a unit. |

- **Result:** `bigint`. The smallest exponent `e`, 0 or more, with `base` to the power `e` equal to `a`.
- **Errors:** `base` or `a` is 0 (`CgtError` with `code` `invalid_input`), or `a` is not a power of `base` (`CgtError` with `code` `no_value`). A wrong argument count or a value of the wrong type gives `CgtError` with `code` `bad_call`. Correct the named input and call again.
- **Example:**

```js
console.log(f64.nimDiscreteLog(2n, 3n));
```

```text
2n
```

- **Method:** It solves the problem in each small prime part of the group order and joins the parts.

### nimIsPrimitive

**In plain words:** Tells you if a nimber makes all other non-zero nimbers when you take its powers. Use it to find a good base for `nim_discrete_log`.

- **Call:** `m.f64.nimIsPrimitive(a)`, signature `nimIsPrimitive(a: U64): boolean`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `a` | `U64` (`bigint`, or a safe integer `number`) | none | a nimber from 0 to 2^64 - 1 | It has no unit. |

- **Result:** `boolean`. True or false. The number 0 gives false.
- **Errors:** It never fails. A wrong argument count or a value of the wrong type gives `CgtError` with `code` `bad_call`. Correct the named input and call again.
- **Example:**

```js
console.log(f64.nimIsPrimitive(2n));
```

```text
false
```

- **Method:** It checks that the order of `a` is 2^64 - 1.

### nimProduct128

**In plain words:** Multiplies two large nimbers by the nimber rules. Use it when 64 bits are not enough.

- **Call:** `m.f64.nimProduct128(a, b)`, signature `nimProduct128(a: U128, b: U128): bigint`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `a` | `U128` (`bigint`, or a safe integer `number`) | none | nimbers from 0 to 2^128 - 1 | They have no unit. |
| `b` | `U128` (`bigint`, or a safe integer `number`) | none | nimbers from 0 to 2^128 - 1 | They have no unit. |

- **Result:** `bigint`. The nim product, a whole number from 0 to 2^128 - 1.
- **Errors:** It never fails. A wrong argument count or a value of the wrong type gives `CgtError` with `code` `bad_call`. Correct the named input and call again.
- **Example:**

```js
console.log(f64.nimProduct128(2n, 3n));
```

```text
1n
```

- **Method:** It splits each number in two 64-bit halves and uses the nimber rules on the halves.

### nimSquare128

**In plain words:** Gives the nim square of a large nimber. Use it when 64 bits are not enough.

- **Call:** `m.f64.nimSquare128(a)`, signature `nimSquare128(a: U128): bigint`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `a` | `U128` (`bigint`, or a safe integer `number`) | none | a nimber from 0 to 2^128 - 1 | It has no unit. |

- **Result:** `bigint`. The nim square, a whole number from 0 to 2^128 - 1.
- **Errors:** It never fails. A wrong argument count or a value of the wrong type gives `CgtError` with `code` `bad_call`. Correct the named input and call again.
- **Example:**

```js
console.log(f64.nimSquare128(2n));
```

```text
3n
```

- **Method:** It takes the nim product of the number with itself.

### nimPower128

**In plain words:** Raises a large nimber to a power. Use it when 64 bits are not enough.

- **Call:** `m.f64.nimPower128(a, e)`, signature `nimPower128(a: U128, e: U128): bigint`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `a` | `U128` (`bigint`, or a safe integer `number`) | none | a nimber from 0 to 2^128 - 1 | none beyond the type |
| `e` | `U128` (`bigint`, or a safe integer `number`) | none | the exponent, from 0 to 2^128 - 1 | Neither has a unit. |

- **Result:** `bigint`. The nim power. An exponent of 0 gives 1.
- **Errors:** It never fails. A wrong argument count or a value of the wrong type gives `CgtError` with `code` `bad_call`. Correct the named input and call again.
- **Example:**

```js
console.log(f64.nimPower128(2n, 3n));
```

```text
1n
```

- **Method:** It squares and multiplies along the bits of the exponent.

### nimInverse128

**In plain words:** Finds the inverse of a large nimber. Use it to divide when 64 bits are not enough.

- **Call:** `m.f64.nimInverse128(a)`, signature `nimInverse128(a: U128): bigint`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `a` | `U128` (`bigint`, or a safe integer `number`) | none | a nimber from 1 to 2^128 - 1 | It has no unit. |

- **Result:** `bigint`. The nimber that gives 1 when you multiply it with `a`.
- **Errors:** `a` is 0. The error is `CgtError` with `code` `invalid_input` for `a`. A wrong argument count or a value of the wrong type gives `CgtError` with `code` `bad_call`. Correct the named input and call again.
- **Example:**

```js
console.log(f64.nimInverse128(2n));
```

```text
3n
```

- **Method:** It raises `a` to the power 2^128 - 2.

### nimWinningMove

**In plain words:** Tells you which heap to reduce, and to what size, so that you win at nim. Use it when it is your turn and the last token wins.

- **Call:** `m.f64.nimWinningMove(heaps)`, signature `nimWinningMove(heaps: U64[]): HeapMove`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `heaps` | array of `U64` | tokens | a list of heap sizes in tokens | Each size is from 0 to 2^64 - 1. The list can have any length. |

- **Result:** `HeapMove`: `found` (`boolean`), `heap` (`number`, index from 0), `size` (`bigint`, tokens left in that heap). The heap index (from 0) and the new size of that heap, or nothing when you are already in a losing position. The result is not the number of tokens to take.
- **Errors:** It never fails. A wrong argument count or a value of the wrong type gives `CgtError` with `code` `bad_call`. Correct the named input and call again.
- **Example:**

```js
console.log(f64.nimWinningMove([3n, 4n, 5n]));
```

```text
{ found: true, heap: 0, size: 1n }
```

- **Method:** It computes the nim sum and finds the first heap that can be reduced to cancel it.

### misereNimIsPPosition

**In plain words:** Tells you if the player to move loses at nim when the last token loses. Use it for the misere rule.

- **Call:** `m.f64.misereNimIsPPosition(heaps)`, signature `misereNimIsPPosition(heaps: U64[]): boolean`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `heaps` | array of `U64` | tokens | a list of heap sizes in tokens, each from 0 to 2^64 - 1 | The list can have any length. |

- **Result:** `boolean`. True when the player to move loses, and false if not. An empty list gives false.
- **Errors:** It never fails. A wrong argument count or a value of the wrong type gives `CgtError` with `code` `bad_call`. Correct the named input and call again.
- **Example:**

```js
console.log(f64.misereNimIsPPosition([1n, 1n]));
```

```text
false
```

- **Method:** It uses Bouton's rule: when all heaps hold at most 1 token, an odd count of 1-heaps loses; if not, a nim sum of 0 loses.

### mooreNimIsPPosition

**In plain words:** Tells you if the player to move loses at Moore's nim. In this game, a move can take tokens from up to `k` heaps at once.

- **Call:** `m.f64.mooreNimIsPPosition(k, heaps)`, signature `mooreNimIsPPosition(k: number, heaps: U64[]): boolean`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `k` | `number` (integer) | tokens | how many heaps one move may touch, from 1 to 2^32 - 1 | none beyond the type |
| `heaps` | array of `U64` | tokens | a list of heap sizes in tokens, each from 0 to 2^64 - 1 | none beyond the type |

- **Result:** `boolean`. True when the player to move loses. An empty list gives true.
- **Errors:** `k` is 0. The error is `CgtError` with `code` `invalid_input` for `k`. A wrong argument count or a value of the wrong type gives `CgtError` with `code` `bad_call`. Correct the named input and call again.
- **Example:**

```js
console.log(f64.mooreNimIsPPosition(2, [1n, 1n, 1n]));
```

```text
true
```

- **Method:** It counts the 1-bits in each bit place over all heaps and checks that each count divides by `k + 1`.

### staircaseNimWinningMove

**In plain words:** Tells you which move wins at staircase nim. In this game, coins sit on steps, and a move takes coins from a step to the step below.

- **Call:** `m.f64.staircaseNimWinningMove(coins)`, signature `staircaseNimWinningMove(coins: U64[]): StepMove`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `coins` | array of `U64` | tokens | a list of coin counts, each from 0 to 2^64 - 1 | Entry `i` is on step `i + 1`. The list can have any length. |

- **Result:** `StepMove`: `found` (`boolean`), `step` (`number`, index from 0), `coins` (`bigint`, coins moved). The index of the step and the number of coins to move, or nothing when you are in a losing position.
- **Errors:** It never fails. A wrong argument count or a value of the wrong type gives `CgtError` with `code` `bad_call`. Correct the named input and call again.
- **Example:**

```js
console.log(f64.staircaseNimWinningMove([1n, 2n, 3n]));
```

```text
{ found: true, step: 1, coins: 2n }
```

- **Method:** It computes the nim sum of the coin counts on the odd steps and ignores the even steps.

### laskerNimGrundy

**In plain words:** Gives the Grundy value of one heap in Lasker's nim. In this game, a move takes tokens from a heap or splits a heap in two.

- **Call:** `m.f64.laskerNimGrundy(n)`, signature `laskerNimGrundy(n: U64): bigint`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `n` | `U64` (`bigint`, or a safe integer `number`) | tokens | the heap size in tokens, from 0 to 2^64 - 1 | none beyond the type |

- **Result:** `bigint`. The Grundy value. For the size 2^64 - 1 the true value does not fit, and the result is 2^64 - 1.
- **Errors:** It never fails. A wrong argument count or a value of the wrong type gives `CgtError` with `code` `bad_call`. Correct the named input and call again.
- **Example:**

```js
console.log(f64.laskerNimGrundy(5n));
```

```text
5n
```

- **Method:** It uses the size modulo 4: the value is `n` for 1 and 2, `n + 1` for 3, and `n - 1` for 0.

### laskerNimIsPPosition

**In plain words:** Tells you if the player to move loses at Lasker's nim. Use it to check a whole position.

- **Call:** `m.f64.laskerNimIsPPosition(heaps)`, signature `laskerNimIsPPosition(heaps: U64[]): boolean`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `heaps` | array of `U64` | tokens | a list of heap sizes in tokens, each from 0 to 2^64 - 1 | The list can have any length. |

- **Result:** `boolean`. True when the player to move loses. An empty list gives true.
- **Errors:** It never fails. A wrong argument count or a value of the wrong type gives `CgtError` with `code` `bad_call`. Correct the named input and call again.
- **Example:**

```js
console.log(f64.laskerNimIsPPosition([1n, 2n, 3n]));
```

```text
false
```

- **Method:** It checks that the nim sum of the Grundy values of the heaps is 0.

### subtractionGrundy

**In plain words:** Gives the Grundy value of each heap size in a game where a move removes a number of tokens from a fixed list. Use it to find which heap sizes lose.

- **Call:** `m.f64.subtractionGrundy(outLen, set)`, signature `subtractionGrundy(outLen: number, set: number[]): readonly number[]`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `outLen` | `number` (integer) | none | how many entries to compute | none beyond the type |
| `set` | array of `number` | tokens | the allowed numbers of tokens to remove | The list is not empty, its numbers rise in strict order, and each is from 1 to 64. |

- **Result:** array of `number`. Nothing, but `out` is filled. Each value is at most the length of `set`.
- **Errors:** `set` is empty, not in strict order, has a repeat, or has a number outside 1 to 64 (`CgtError` with `code` `invalid_input` for `set`). It also fails with `CgtError` with `code` `no_value` when a value does not fit. A wrong argument count or a value of the wrong type gives `CgtError` with `code` `bad_call`. Correct the named input and call again.
- **Example:**

```js
console.log(f64.subtractionGrundy(8, [1, 2, 3]));
```

```text
[
  0, 1, 2, 3,
  0, 1, 2, 3
]
```

- **Method:** It computes each value as the mex of the values of the heaps that one move reaches.

### subtractionPeriod

**In plain words:** Tells you when the Grundy values of a subtraction game start to repeat and how long the repeating part is. Use it to describe all heap sizes at once.

- **Call:** `m.f64.subtractionPeriod(set)`, signature `subtractionPeriod(set: number[]): Period`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `set` | array of `number` | tokens | the allowed numbers of tokens to remove | The list is not empty, its numbers rise in strict order, and each is from 1 to 64. |

- **Result:** `Period`: `start` (`number`, first heap size of the repeat) and `period` (`number`, length of the repeat). Two whole numbers: where the repeat starts and the length of the repeat, both counted in heap sizes.
- **Errors:** `set` is not valid (`CgtError` with `code` `invalid_input` for `set`). It fails with `CgtError` with `code` `no_value` when the search takes more than 2^24 steps. A wrong argument count or a value of the wrong type gives `CgtError` with `code` `bad_call`. Correct the named input and call again.
- **Example:**

```js
console.log(f64.subtractionPeriod([1, 2, 3]));
```

```text
{ start: 0, period: 4 }
```

- **Method:** It follows the sequence in a window of fixed width until a window repeats.

### octalGrundy

**In plain words:** Gives the Grundy value of each heap size in an octal game. Use it when a rule code such as `0.77` describes the game.

- **Call:** `m.f64.octalGrundy(outLen, code)`, signature `octalGrundy(outLen: number, code: string): readonly number[]`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `outLen` | `number` (integer) | none | how many entries to compute | none beyond the type |
| `code` | `string` | none | text that starts with `0.`, then 1 to 32 digits from 0 to 7 | The last digit is not 0. |

- **Result:** array of `number`. Nothing, but `out` is filled.
- **Errors:** The code has no `0.` start, has a wrong number of digits, has a wrong digit, or ends in 0 (`CgtError` with `code` `invalid_input` for `code`). It fails with `CgtError` with `code` `no_value` when a value reaches 8192. A wrong argument count or a value of the wrong type gives `CgtError` with `code` `bad_call`. Correct the named input and call again.
- **Example:**

```js
console.log(f64.octalGrundy(8, '0.77'));
```

```text
[
  0, 1, 2, 3,
  1, 4, 3, 2
]
```

- **Method:** It computes each value as the mex of the values of the positions that the code allows.

### octalPeriod

**In plain words:** Fills in the Grundy values and tells you when they start to repeat, if the list is long enough to prove it. Use it to find the repeat of an octal game.

- **Call:** `m.f64.octalPeriod(outLen, code)`, signature `octalPeriod(outLen: number, code: string): PeriodValues`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `outLen` | `number` (integer) | none | how many entries to compute | none beyond the type |
| `code` | `string` | none | the same text as for `octal_grundy` | none beyond the type |

- **Result:** `PeriodValues`: `found` (`boolean`), `start` and `period` (`number`, heap sizes), `values` (array of `number`, the Grundy values). The start and the length of the repeat, or nothing when the list is too short to prove a repeat. Nothing does not prove that no repeat exists.
- **Errors:** The code is not valid (`CgtError` with `code` `invalid_input` for `code`), or a value reaches 8192 (`CgtError` with `code` `no_value`). A wrong argument count or a value of the wrong type gives `CgtError` with `code` `bad_call`. Correct the named input and call again.
- **Example:**

```js
console.log(f64.octalPeriod(16, '0.77'));
```

```text
{
  found: false,
  start: 0,
  period: 0,
  values: [
    0, 1, 2, 3, 1, 4,
    3, 2, 1, 4, 2, 6,
    4, 1, 2, 7
  ]
}
```

- **Method:** It fills the list and looks for the smallest repeat that the octal periodicity theorem proves.

### hexGrundy

**In plain words:** Gives the Grundy value of each heap size in a hexadecimal game. These games also allow a heap to split in three.

- **Call:** `m.f64.hexGrundy(outLen, code)`, signature `hexGrundy(outLen: number, code: string): readonly number[]`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `outLen` | `number` (integer) | none | how many entries to compute | none beyond the type |
| `code` | `string` | none | text that starts with `d0.`, where `d0` is one of `0`, `4`, `8` or `c` | Then come 1 to 32 lowercase hexadecimal digits. The last digit is not 0, except that a single `0` is allowed when `d0` is not `0`. |

- **Result:** array of `number`. Nothing, but `out` is filled.
- **Errors:** The code is not valid (`CgtError` with `code` `invalid_input` for `code`), or a value reaches 8192 (`CgtError` with `code` `no_value`). A wrong argument count or a value of the wrong type gives `CgtError` with `code` `bad_call`. Correct the named input and call again.
- **Example:**

```js
console.log(f64.hexGrundy(8, '0.6'));
```

```text
[
  0, 0, 1, 2,
  0, 1, 2, 3
]
```

- **Method:** It computes each value as the mex of the values of the positions that the code allows.

### birthday

**In plain words:** Tells you on which day a surreal number is made. A small number is made early. Use it to size the list for `sign_expansion`.

- **Call:** `m.f64.birthday(x)`, signature `birthday(x: DyadicInput): bigint`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `x` | `DyadicInput` (`{ numerator, exponent }`) | none | a dyadic rational `m / 2^k`, with `m` a 64-bit signed whole number and `k` from 0 to 62 | none beyond the type |

- **Result:** `bigint`. The birthday, a whole number of days. Zero has birthday 0.
- **Errors:** It never fails. A wrong argument count or a value of the wrong type gives `CgtError` with `code` `bad_call`. Correct the named input and call again.
- **Example:**

```js
console.log(f64.birthday({ numerator: 3n, exponent: 2 }));
```

```text
3n
```

- **Method:** An integer has its absolute value as birthday; any other number has the floor of its absolute value, plus 1, plus `k`.

### simplestBetween

**In plain words:** Finds the simplest surreal number between two bounds. Use it when you know an open range and want the number that is made first.

- **Call:** `m.f64.simplestBetween(lo, hi)`, signature `simplestBetween(lo: DyadicInput | null, hi: DyadicInput | null): Dyadic`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `lo` | `DyadicInput` or `null` | none | dyadic rationals, or nothing for no bound | If both exist, `lo` is below `hi`. |
| `hi` | `DyadicInput` or `null` | none | dyadic rationals, or nothing for no bound | If both exist, `lo` is below `hi`. |

- **Result:** `Dyadic`: `numerator` (`bigint`) and `exponent` (`number`); the value is `numerator / 2^exponent`. The number with the smallest birthday that lies strictly between the bounds. With no bounds, the result is 0.
- **Errors:** Both bounds exist and `lo` is not below `hi` (`CgtError` with `code` `invalid_input` for `hi`). It fails with `CgtError` with `code` `no_value` when the answer does not fit a dyadic rational. A wrong argument count or a value of the wrong type gives `CgtError` with `code` `bad_call`. Correct the named input and call again.
- **Example:**

```js
console.log(f64.simplestBetween({ numerator: 1n, exponent: 2 }, { numerator: 3n, exponent: 2 }));
```

```text
{ numerator: 1n, exponent: 1 }
```

- **Method:** It searches the integers and then the halves, quarters and so on, until a number lies in the range.

### signExpansion

**In plain words:** Writes a surreal number as a path of up and down steps from 0. Use it to see the number as a list of signs.

- **Call:** `m.f64.signExpansion(x, outLen)`, signature `signExpansion(x: DyadicInput, outLen: number): readonly number[]`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `x` | `DyadicInput` (`{ numerator, exponent }`) | none | a dyadic rational | none beyond the type |
| `outLen` | `number` (integer) | none | how many entries to compute | none beyond the type |

- **Result:** array of `number`. The count of signs written. The signs are +1 or -1.
- **Errors:** `out` is too short (`CgtError` with `code` `invalid_input` for `out`). Nothing is written then. A wrong argument count or a value of the wrong type gives `CgtError` with `code` `bad_call`. Correct the named input and call again.
- **Example:**

```js
console.log(f64.signExpansion({ numerator: 3n, exponent: 2 }, 8));
```

```text
[ 1, -1, 1 ]
```

- **Method:** It walks from 0 to `x` in the tree of surreal numbers and records each step.

### fromSignExpansion

**In plain words:** Turns a path of up and down steps back into a surreal number. Use it to read a list of signs.

- **Call:** `m.f64.fromSignExpansion(signs)`, signature `fromSignExpansion(signs: number[]): Dyadic`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `signs` | array of `number` | none | a list of +1 and -1 values | It can have any length. An empty list means 0. |

- **Result:** `Dyadic`: `numerator` (`bigint`) and `exponent` (`number`); the value is `numerator / 2^exponent`. The dyadic rational at the end of the path.
- **Errors:** An entry is not +1 or -1 (`CgtError` with `code` `invalid_input` for `signs`). It fails with `CgtError` with `code` `no_value` when the result does not fit a dyadic rational. A wrong argument count or a value of the wrong type gives `CgtError` with `code` `bad_call`. Correct the named input and call again.
- **Example:**

```js
console.log(f64.fromSignExpansion([1, -1, 1]));
```

```text
{ numerator: 3n, exponent: 2 }
```

- **Method:** It walks from 0 in the tree of surreal numbers and follows each sign.

### canonicalOptions

**In plain words:** Gives the left and right options that build a surreal number in its simplest form. Use it to see which two numbers make `x`.

- **Call:** `m.f64.canonicalOptions(x)`, signature `canonicalOptions(x: DyadicInput): Options`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `x` | `DyadicInput` (`{ numerator, exponent }`) | none | a dyadic rational | none beyond the type |

- **Result:** `Options`: `left` and `right`, each a `Dyadic` or `null`. A pair. Each side is a number or nothing. Zero has no options. A whole number has only the option toward zero.
- **Errors:** It never fails. A wrong argument count or a value of the wrong type gives `CgtError` with `code` `bad_call`. Correct the named input and call again.
- **Example:**

```js
console.log(f64.canonicalOptions({ numerator: 3n, exponent: 2 }));
```

```text
{
  left: { numerator: 1n, exponent: 1 },
  right: { numerator: 1n, exponent: 0 }
}
```

- **Method:** For `m / 2^k` with `k` at least 1, the options are `x` minus `1 / 2^k` and `x` plus `1 / 2^k`.

### blueRedStringValue

**In plain words:** Gives the value of a stalk of blue and red edges. Blue edges help the left player. Red edges help the right player.

- **Call:** `m.f64.blueRedStringValue(blue)`, signature `blueRedStringValue(blue: boolean[]): Dyadic`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `blue` | array of `boolean` | none | a list of true or false values, from the ground up | True is a blue edge. False is a red edge. The list can be empty. |

- **Result:** `Dyadic`: `numerator` (`bigint`) and `exponent` (`number`); the value is `numerator / 2^exponent`. The exact value, a dyadic rational. An empty list gives 0.
- **Errors:** The value does not fit a dyadic rational (`CgtError` with `code` `no_value`). A wrong argument count or a value of the wrong type gives `CgtError` with `code` `bad_call`. Correct the named input and call again.
- **Example:**

```js
console.log(f64.blueRedStringValue([true, false, true]));
```

```text
{ numerator: 3n, exponent: 2 }
```

- **Method:** It uses Berlekamp's rule: the first run of one colour counts whole, and each later edge counts half as much as the one before.

### greenTreeValue

**In plain words:** Gives the nimber of a green tree. Both players may cut any edge of a green tree. Use it to find who wins.

- **Call:** `m.f64.greenTreeValue(parent)`, signature `greenTreeValue(parent: number[]): bigint`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `parent` | array of `number` | none | a list with one entry for each edge | Vertex 0 is the ground. Entry `i - 1` is the parent of vertex `i`, and it must be below `i`. There are at most 256 edges. |

- **Result:** `bigint`. The nimber of the tree. An empty list gives 0.
- **Errors:** A parent index is not below its vertex, or there are more than 256 edges (`CgtError` with `code` `invalid_input` for `parent`). It fails with `CgtError` with `code` `no_value` when a value does not fit. A wrong argument count or a value of the wrong type gives `CgtError` with `code` `bad_call`. Correct the named input and call again.
- **Example:**

```js
console.log(f64.greenTreeValue([0, 0, 1]));
```

```text
3n
```

- **Method:** It uses the colon principle: the value of a vertex is the nim sum of the values of its children, each plus 1.

### greenGraphValue

**In plain words:** Gives the nimber of a green drawing that may have loops and cycles. Use it when the picture is not a tree.

- **Call:** `m.f64.greenGraphValue(edges)`, signature `greenGraphValue(edges: [number, number][]): bigint`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `edges` | array of `[number, number]` pairs | none | a list of pairs of vertex labels, from 0 to 256 | Label 0 is the ground. There are at most 256 edges. |

- **Result:** `bigint`. The nimber of the drawing. An empty list gives 0.
- **Errors:** There are more than 256 edges or a label is above 256 (`CgtError` with `code` `invalid_input` for `edges`). It fails with `CgtError` with `code` `no_value` on overflow. A wrong argument count or a value of the wrong type gives `CgtError` with `code` `bad_call`. Correct the named input and call again.
- **Example:**

```js
console.log(f64.greenGraphValue([[0, 1], [1, 2]]));
```

```text
2n
```

- **Method:** It finds the bridges of the drawing, fuses the other parts, and uses the colon principle.

### wythoffPair

**In plain words:** Gives the `k`-th losing position of Wythoff's game. Use it to list all losing positions in order.

- **Call:** `m.f64.wythoffPair(k)`, signature `wythoffPair(k: U64): Pair`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `k` | `U64` (`bigint`, or a safe integer `number`) | none | the index of the pair, from 0 to 2^64 - 1 | It has no unit. |

- **Result:** `Pair`: `a` and `b` (`bigint`, tokens in each heap). Two heap sizes in tokens, the smaller first. The index 0 gives (0, 0).
- **Errors:** The larger heap does not fit in 64 bits (`CgtError` with `code` `no_value`). A wrong argument count or a value of the wrong type gives `CgtError` with `code` `bad_call`. Correct the named input and call again.
- **Example:**

```js
console.log(f64.wythoffPair(10n));
```

```text
{ a: 16n, b: 26n }
```

- **Method:** The smaller heap is `k` times the golden ratio, rounded down. The larger heap is the smaller one plus `k`.

### isWythoffPPosition

**In plain words:** Tells you if the player to move loses at Wythoff's game. Use it to check a position.

- **Call:** `m.f64.isWythoffPPosition(a, b)`, signature `isWythoffPPosition(a: U64, b: U64): boolean`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `a` | `U64` (`bigint`, or a safe integer `number`) | tokens | the two heap sizes in tokens, each from 0 to 2^64 - 1 | The order does not matter. |
| `b` | `U64` (`bigint`, or a safe integer `number`) | tokens | the two heap sizes in tokens, each from 0 to 2^64 - 1 | The order does not matter. |

- **Result:** `boolean`. True when the player to move loses. The position (0, 0) gives true.
- **Errors:** It never fails. A wrong argument count or a value of the wrong type gives `CgtError` with `code` `bad_call`. Correct the named input and call again.
- **Example:**

```js
console.log(f64.isWythoffPPosition(16n, 26n));
```

```text
true
```

- **Method:** It checks if the pair is one of the pairs from `wythoff_pair`.

### wythoffWinningMove

**In plain words:** Tells you what heap sizes to leave so that you win at Wythoff's game. A move takes tokens from one heap, or the same number from both.

- **Call:** `m.f64.wythoffWinningMove(a, b)`, signature `wythoffWinningMove(a: U64, b: U64): PairMove`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `a` | `U64` (`bigint`, or a safe integer `number`) | tokens | the two heap sizes in tokens, each from 0 to 2^64 - 1 | none beyond the type |
| `b` | `U64` (`bigint`, or a safe integer `number`) | tokens | the two heap sizes in tokens, each from 0 to 2^64 - 1 | none beyond the type |

- **Result:** `PairMove`: `found` (`boolean`), `a` and `b` (`bigint`, tokens left in each heap). The new heap sizes, in the same order as the input. The result is nothing when the position is already losing.
- **Errors:** It never fails. A wrong argument count or a value of the wrong type gives `CgtError` with `code` `bad_call`. Correct the named input and call again.
- **Example:**

```js
console.log(f64.wythoffWinningMove(10n, 12n));
```

```text
{ found: true, a: 10n, b: 6n }
```

- **Method:** It finds a losing position that one move can reach, and it keeps the most tokens.

### thermographOfNumber

**In plain words:** Builds the thermograph of a surreal number. Use it as a base to build the thermograph of a game.

- **Call:** `m.f64.thermographOfNumber(x)`, signature `thermographOfNumber(x: DyadicInput): Thermograph`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `x` | `DyadicInput` (`{ numerator, exponent }`) | none | a dyadic rational | none beyond the type |

- **Result:** `Thermograph`: `mast` and `temperature` (`Dyadic`), `left_wall` and `right_wall` (arrays of `[time, value]` pairs of `Dyadic`). A `Thermograph`. A whole number has temperature -1. Another number `m / 2^k` has temperature -1 / 2^k.
- **Errors:** A coordinate does not fit a dyadic rational, or a wall needs more than 32 points (`CgtError` with `code` `no_value`). A wrong argument count or a value of the wrong type gives `CgtError` with `code` `bad_call`. Correct the named input and call again.
- **Example:**

```js
const t = f64.thermographOfNumber({ numerator: 3n, exponent: 2 });
console.log(t.mast, t.temperature);
```

```text
{ numerator: 3n, exponent: 2 } { numerator: -1n, exponent: 2 }
```

- **Method:** It builds two vertical walls at the value of the number.

### thermograph

**In plain words:** Builds the thermograph of a game from the thermographs of its left and right options. Use it to find the mean value and the temperature of a game.

- **Call:** `m.f64.thermograph(game)`, signature `thermograph(game: GameTree): Thermograph`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| ---- | ---- | ---- | ------- | ------ |
| `game` | `GameTree` (see Number types) | none | `left` and `right`: lists of thermographs. Neither list is empty | see the meaning |

- **Result:** `Thermograph`: `mast` and `temperature` (`Dyadic`), `left_wall` and `right_wall` (arrays of `[time, value]` pairs of `Dyadic`). A `Thermograph` with a mast and a temperature.
- **Errors:** A list is empty (`CgtError` with `code` `invalid_input` for `left`, then `right`). It fails with `CgtError` with `code` `no_value` when the game hides a number (for example `{-5 | 5}`), a wall needs more than 32 points, or a value does not fit. A wrong argument count or a value of the wrong type gives `CgtError` with `code` `bad_call`. Correct the named input and call again.
- **Example:**

```js
const t = f64.thermograph({ left: [{ number: { numerator: 1n, exponent: 0 } }], right: [{ number: { numerator: -1n, exponent: 0 } }] });
console.log(t.mast, t.temperature);
```

```text
{ numerator: 0n, exponent: 0 } { numerator: 1n, exponent: 0 }
```

- **Method:** It takes the best left walls and the best right walls of the options and follows them until they meet.

## Errors

A failed call throws `CgtError` (a subclass of `Error`). It has these members:

- `status`: the full status code, a number.
- `code`: the name of the kind, a string.
- `input`: the name of the input that caused the error.
- `reason`: a sentence that says what is wrong.

`STATUS` holds the kinds:

| Name | Value | When |
| ---- | ----- | ---- |
| `OK` | 0 | The call worked. It is never thrown. |
| `INVALID_INPUT` | 1 | An input is wrong. `input` names it. Correct the input. |
| `NO_VALUE` | 2 | The input is valid, but the exact result does not fit the result type. Use smaller inputs. |
| `NULL_POINTER` | 3 | A null pointer reached the module. This is a fault of the package. |
| `PANIC` | 4 | A fault inside the module. |
| `UNKNOWN_ERROR` | 5 | A kind that this version does not know. |
| `BAD_CALL` | 100 | A wrong argument count, an unknown function name, or a value of the wrong type. |

A panic in the module traps as a `WebAssembly.RuntimeError`, not as a `CgtError`.

## Number types

- `U64`: a `bigint` from 0 to 2^64 - 1. In an argument, a safe integer `number` is also accepted.
- `U128`: a `bigint` from 0 to 2^128 - 1. A safe integer `number` is also accepted.
- `Dyadic`: `{ numerator, exponent }`, the value `numerator / 2^exponent`. The numerator is an `i64` (a `bigint`). The exponent is a `number` from 0 to 62. Results are in lowest terms.
- `DyadicInput`: the same, with a `bigint` or a safe integer as numerator.
- `GameTree`: `{ number: DyadicInput }` for a number, or `{ left?: GameTree[], right?: GameTree[] }` for a game with options.
- A `number` for an index, a length or a count is a plain integer.

The name `f64` means the slots of the module interface. It does not mean approximate arithmetic. Results are exact integers, nimbers and dyadic numbers. Keep them as `bigint` or dyadic objects. `Math.fround` can lose integer bits.

All functions use only their existing exact forms. The shared [number-form list](https://github.com/ricemath/ricemath-cgt/blob/main/docs/number-forms.tsv) marks every added form with `-`: there are no `nameF32`, `nameRatio` or separate integer wrappers. These games use whole counts, nimbers and exact dyadic values, not approximate or measured real parameters. This also applies to functions that take lists, graphs or game trees. A fraction uses `{ numerator, exponent }` with a power-of-two denominator; `{ num, den }` is not an input form.

For example, after `const { f64 } = await load()`, whole numbers and dyadic values stay exact:

```js
console.log(f64.nimProduct(2, 3));
console.log(f64.nimProduct(9007199254740993n, 1n));
console.log(f64.fromSignExpansion([1, -1]));
```

```text
1n
9007199254740993n
{ numerator: 1n, exponent: 1 }
```

Use `bigint` for a whole number above `Number.MAX_SAFE_INTEGER` (2^53 - 1). For a `U64` input, an unsafe `number`, a fraction object (including one with denominator 0), or a number above the range of `f32` gives `CgtError` with code `bad_call`. An integer supplied as `bigint` can exceed the range of `f32` and still be exact if it fits the input type. No rounded ratio form exists.

## Accuracy

Every result is exact. The tests compare every output field of every function with stored reference results, one by one. The comparison is equality, with no tolerance. The largest error is 0. Speed and floating point accuracy are not measured. Use one module instance for each thread.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-cgt/blob/main/CHANGELOG.d/).

- **Unreleased:** the functions `nimDiscreteLog`, `nimIsPrimitive`, `nimProduct128`, `nimSquare128`, `nimPower128`, `nimInverse128`, `staircaseNimWinningMove`, `laskerNimGrundy`, `laskerNimIsPPosition`, `hexGrundy` and `greenGraphValue` are in the source of the package. The Rust list of changes shows them as unreleased. A game that hides a number, such as `{-5 | 5}`, gives `no_value` in `thermograph`.
- **0.1.1 (2026-12-12):** the package `@ricemath/cgt` is on npm. It has the same functions as the Rust crate 0.1.1.
- **0.1.0 (2026-12-07):** the Rust crate was released. It had no JavaScript package yet.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-cgt/issues).

## Technical notes

- The module is built from the Rust code of the library. A function number is the index of the function in the module. `m.functionNames` lists the names, `m.exports` holds the raw exports, and `m.version` is the library version.
- Each value moves as a 64-bit slot (the `f64` name). A `bigint` is written as a bit pattern, so no integer bit is lost.
- The package has one example, `wasm/js/example.mjs`, and the type declarations `wasm/js/cgt.d.ts` (written by hand and checked by `wasm/tests/check-types.mjs`).
- The tests replay the stored results through `wasm/js/cgt.js` and compare each output field for equality. They also run each example of this page.
- Full details are in [docs/wasm.md](https://github.com/ricemath/ricemath-cgt/blob/main/docs/wasm.md). The licence is MIT OR Apache-2.0, at your choice. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` in the package.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
