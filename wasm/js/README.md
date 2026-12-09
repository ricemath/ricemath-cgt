# @ricemath/cgt

This package calculates combinatorial game theory results: nimbers, impartial games, dyadic numbers, thermographs and Wythoff's game. Every number comes from the packaged `.wasm` file. The JavaScript code only moves values in and out of the module.

## Install

```sh
npm install @ricemath/cgt
```

Use Node 22 or later. The package is an ES module only.

## Example (Node)

```js
import { load, CgtError } from '@ricemath/cgt';

const m = await load();
console.log(m.f64.nimProduct(2n, 3n)); // 1n
console.log(m.f64.nimSquare(2n)); // 3n
try {
  m.f64.nimInverse(0n);
} catch (e) {
  if (e instanceof CgtError) console.log(e.code); // invalid_input
}
```

## Example (browser)

Call `load()` with no argument. Node reads the file `cgt.wasm` next to `cgt.js`. A browser fetches `cgt.wasm` from the URL next to `cgt.js`.

A bundler can move the `.wasm` file. In that case, give `load()` the bytes of the file (an `ArrayBuffer` or a typed array). You can also give it a `WebAssembly.Module`.

```js
import { load } from '@ricemath/cgt';

const bytes = await (await fetch('/assets/cgt.wasm')).arrayBuffer();
const m = await load(bytes);
```

## Functions

Each function is a member of `m.f64`. `m.f64.call(name, args)` calls a function by name on raw slots.

| Function or group | What it does |
| ----------------- | ------------ |
| `blueRedStringValue`, `greenTreeValue`, `greenGraphValue` | Value of a Blue-Red string, a Green tree or a Green graph |
| `nimProduct`, `nimSquare`, `nimPower`, `nimInverse`, `nimSqrt` | Nim arithmetic on 64-bit nimbers |
| `nimTrace`, `nimOrder`, `nimDiscreteLog`, `nimIsPrimitive` | Field facts of nimbers |
| `nimProduct128`, `nimSquare128`, `nimPower128`, `nimInverse128` | Nim arithmetic on 128-bit nimbers |
| `nimWinningMove`, `misereNimIsPPosition`, `mooreNimIsPPosition` | Nim, misere Nim and Moore's Nim |
| `staircaseNimWinningMove` | Winning move of staircase Nim |
| `laskerNimGrundy`, `laskerNimIsPPosition` | Lasker's Nim |
| `octalGrundy`, `octalPeriod`, `hexGrundy` | Grundy values of octal and hexadecimal games |
| `subtractionGrundy`, `subtractionPeriod` | Grundy values and period of subtraction games |
| `birthday`, `simplestBetween`, `signExpansion`, `fromSignExpansion`, `canonicalOptions` | Dyadic numbers as games |
| `thermographOfNumber`, `thermograph` | Thermograph of a number or of a game tree |
| `wythoffPair`, `isWythoffPPosition`, `wythoffWinningMove` | Wythoff's game |
| `load` | Loads the module |
| `STATUS`, `CgtError` | Status codes and the error class |

## Errors

A failed call throws `CgtError`. It has these members: `status` (the full code), `code` (the name of the kind), `input` (the name of the input) and `reason`.

`STATUS` holds the kinds: `OK` 0, `INVALID_INPUT` 1, `NO_VALUE` 2, `NULL_POINTER` 3, `PANIC` 4, `UNKNOWN_ERROR` 5 and `BAD_CALL` 100. `BAD_CALL` is a wrong argument count, an unknown function name or a value of the wrong type. A panic in the module traps as a `WebAssembly.RuntimeError`.

## Numbers and accuracy

A `u64` is a `BigInt`. In an argument, a safe integer is also accepted. A `u128` is a `BigInt`. A dyadic number is `{ numerator, exponent }`. The numerator is an `i64`. The exponent is at most 62.

The name `f64` means the slots of the module interface. It does not mean approximate arithmetic. Results are exact integers, nimbers and dyadic numbers. Keep them as `BigInt` or dyadic objects. `Math.fround` can lose integer bits.

The tests check every output field for equality, with no tolerance. Speed and floating point accuracy are not measured. Use one module instance for each thread.

## Documentation

The full API is in https://github.com/ricemath/ricemath-cgt/blob/HEAD/docs/wasm.md

## Licence

MIT OR Apache-2.0, at your choice. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` in the package.
