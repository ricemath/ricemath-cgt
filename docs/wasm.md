# WebAssembly module and JavaScript wrapper

## Status

| Part | Content | State |
| ---- | ------- | ----- |
| 1 | The crate `wasm/` (`ricemath-cgt-wasm`): the C ABI and the calls of 37 functions; this document | done |
| 2 | The JavaScript wrapper | done |
| 3 | The gate step: the types check and the fixture replay | done |
| 4 | The document and the example | done |

## Install from npm

Install the package from npm:

```sh
npm install @ricemath/cgt
```

Use Node 22 or later. The package is an ES module. The npm page is https://www.npmjs.com/package/@ricemath/cgt

## Build

Run from the repository root. Installing the target is an owner step:

```sh
rustup target add wasm32-unknown-unknown
```

Build the module with the installed target:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-cgt-wasm
```

The output is `target/wasm32-unknown-unknown/release/ricemath_cgt_wasm.wasm`.
The gate also copies it to `target/wasm/ricemath_cgt_wasm.wasm`.

## npm package

`wasm/js/` is the npm package `@ricemath/cgt` (`npm install @ricemath/cgt`, Node 22 or later).
`wasm/build-npm.sh` builds the module and copies it to `wasm/js/cgt.wasm`, with `LICENSE-MIT`,
`LICENSE-APACHE` and `NOTICE`; these copies are git-ignored. `node --test wasm/tests/package.mjs` packs
the package, installs the tarball offline into a temporary folder and calls `load()` with no argument.
The workflow `.github/workflows/npm.yml` publishes on a tag `npm-v*` with npm trusted publishing (OIDC,
no token secret).

## Use from Node

Use Node 22 or later. From the repository root, run:

```sh
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_cgt_wasm.wasm
```

The example reads the path from `process.argv[2]`, passes the file bytes to `load`,
and calls five members from different modules. Import `load` and `CgtError` from
`./wasm/js/cgt.js` in a script at the repository root. `load` returns a promise;
use its `f64` member for the named calls listed below. Catch `CgtError` to read
`status`, `code`, `input` and `reason`.

## Rules

- Use one instance per thread. Each instance owns mutable argument, result and error storage;
  finish a call and copy its results before starting another call on that instance.
- The module import list is empty: `WebAssembly.Module.imports(module)` returns `[]`.
  The wrapper instantiates it with `{}`; no WASI or other host imports are needed.
- `f64` names the ABI slots, not approximate arithmetic. There is no `f32` API or f32 rounding
  in the module. Applying `Math.fround` in JavaScript can lose integer bits; keep exact results
  as `BigInt` or dyadic objects instead.
- The argument list is limited to 16777216 slots. Integers must fit their
  declared types (`u64`, `i64` or `u128`); use `BigInt` beyond JavaScript's safe integer limit.
  A dyadic has an `i64` numerator and an exponent at most 62. Core function limits still apply.
- A panic traps as a `WebAssembly.RuntimeError`. Ordinary validation failures throw `CgtError`.
- The package `@ricemath/cgt` is on npm. To use the local wrapper files, build from source as above.

## Module ABI

The module is built with `cargo build --release --target wasm32-unknown-unknown -p ricemath-cgt-wasm`.
It has no import. It uses the C library `capi/` for the status codes and the detail record.
Every list is a list of `f64`. A `u64`, an `i64` and each half of a `u128` (low half first) travel as
the bit pattern in an `f64` slot (`f64::from_bits`); the wrapper gives a `BigInt`. A `u32`, a count
and a flag are plain numbers. A dyadic is two slots: the numerator bits (`i64`) and the exponent.

### Exports

| Export | Meaning |
| ------ | ------- |
| `rm_cgt_wasm_args(count) -> u32` | Sizes the argument list to `count` slots and returns its address; 0 above 16777216. |
| `rm_cgt_wasm_call(function) -> i32` | Calls the function number on the argument list; returns the status. |
| `rm_cgt_wasm_result_ptr() -> u32`, `rm_cgt_wasm_result_len() -> u32` | Address and slot count of the result list. |
| `rm_cgt_wasm_error_ptr() -> u32` | Address of the 208-byte error detail record of `docs/c-api.md`. |
| `rm_cgt_wasm_function_count() -> u32` | 37. |
| `rm_cgt_wasm_function_name(function) -> u32` | Address of the terminated name; 0 for an unknown number. |
| `rm_cgt_wasm_status_name(status) -> u32` | Address of the kind name (`ok`, `invalid_input`, `no_value`, `bad_call`, ...). |
| `rm_cgt_wasm_version() -> u32` | Address of the terminated version. |

Call order: `args(count)`, write the slots at the address, `call(function)`, read the status. After
`args` or `call`, read the memory again: it can move. The result list is empty when the status is not 0.

### Status codes

0 is success. A core error gives the code of the C library (`kind + 256 * (position + 1)`; the
position is that of the argument in the parameter list of the C function; `kind` 1 is
`invalid_input`, 2 is `no_value`). `RM_CGT_WASM_BAD_CALL = 100` is a wrong count, an unknown
function number, a value that is not an integer or a flag where one is needed, or a list above
16777216 values; the detail record then has code 100.

### Functions

Notation: `u64` is one bit-pattern slot; `u128` is two; `D` is a dyadic (two slots); `[x...]` is the
rest of the list; `N` is a plain number. `W` is `D` for the mast, `D` for the temperature,
`N` left length, `N` right length, then the left points and the right points, each point `D D`
(time, value).

| No | Function | Arguments | Result |
| -- | -------- | --------- | ------ |
| 0 | `blue_red_string_value` | `[flag...]` | `D` |
| 1 | `green_tree_value` | `[N parent...]` | `u64` |
| 2 | `green_graph_value` | `[N u, N v ...]` | `u64` |
| 3 | `nim_product` | `u64 a, u64 b` | `u64` |
| 4 | `nim_square` | `u64 a` | `u64` |
| 5 | `nim_power` | `u64 a, u64 e` | `u64` |
| 6 | `nim_inverse` | `u64 a` | `u64` |
| 7 | `nim_sqrt` | `u64 a` | `u64` |
| 8 | `nim_trace` | `u64 a` | `u64` |
| 9 | `nim_order` | `u64 a` | `u64` |
| 10 | `nim_discrete_log` | `u64 base, u64 a` | `u64` |
| 11 | `nim_is_primitive` | `u64 a` | flag |
| 12 | `nim_product_128` | `u128 a, u128 b` | `u128` |
| 13 | `nim_square_128` | `u128 a` | `u128` |
| 14 | `nim_power_128` | `u128 a, u128 e` | `u128` |
| 15 | `nim_inverse_128` | `u128 a` | `u128` |
| 16 | `nim_winning_move` | `[u64 heap...]` | `found, heap, u64 size` |
| 17 | `misere_nim_is_p_position` | `[u64 heap...]` | flag |
| 18 | `moore_nim_is_p_position` | `N k, [u64 heap...]` | flag |
| 19 | `staircase_nim_winning_move` | `[u64 coin...]` | `found, step, u64 coins` |
| 20 | `lasker_nim_grundy` | `u64 n` | `u64` |
| 21 | `lasker_nim_is_p_position` | `[u64 heap...]` | flag |
| 22 | `octal_grundy` | `N out_len, [N code point...]` | `out_len` values |
| 23 | `octal_period` | `N out_len, [N code point...]` | `found, start, period`, then `out_len` values |
| 24 | `hex_grundy` | `N out_len, [N code point...]` | `out_len` values |
| 25 | `subtraction_grundy` | `N out_len, [N set...]` | `out_len` values |
| 26 | `subtraction_period` | `[N set...]` | `start, period` |
| 27 | `birthday` | `D x` | `u64` |
| 28 | `simplest_between` | `flag, D lo, flag, D hi` | `D` |
| 29 | `sign_expansion` | `D x, N out_len` | the signs (1 or -1), as many as the birthday |
| 30 | `from_sign_expansion` | `[sign...]` | `D` |
| 31 | `canonical_options` | `D x` | `has_left, has_right, D left, D right` |
| 32 | `thermograph_of_number` | `D x` | `W` |
| 33 | `thermograph` | a game tree | `W` |
| 34 | `wythoff_pair` | `u64 k` | `u64 a, u64 b` |
| 35 | `is_wythoff_p_position` | `u64 a, u64 b` | flag |
| 36 | `wythoff_winning_move` | `u64 a, u64 b` | `found, u64 a, u64 b` |

A game tree is `0 D` (a number) or `1 nl nr` followed by `nl` left trees and `nr` right trees
(depth at most 64). Function numbers follow the table above.

## JavaScript wrapper

The files are `wasm/js/cgt.js` (ES module for Node 22 and browsers, JSDoc types, no import),
`wasm/js/cgt.d.ts` (hand-written declarations) and `wasm/js/package.json` (`@ricemath/cgt`).
The wrapper computes nothing: every number comes from the module.

Exports of `cgt.js`:

- `STATUS`: frozen; the C kinds (`OK` 0, `INVALID_INPUT` 1, `NO_VALUE` 2, `NULL_POINTER` 3, `PANIC` 4,
  `UNKNOWN_ERROR` 5) and `BAD_CALL: 100`.
- `CgtError extends Error`: `status` (full code), `code` (kind name), `input` (the `field` of the detail
  record), `reason`.
- `load(source)`: `source` is an `ArrayBuffer`, a typed array or a `WebAssembly.Module`. With no
  argument, `load()` loads `cgt.wasm` next to `cgt.js` (Node reads the file, a browser fetches it). It returns a
  promise of exactly `version`, `exports`, `functionNames` and `f64`. A function number is the index of
  its name in `functionNames`; the wrapper has no table of numbers.

`f64.call(name, args)` calls a function by name on raw slots (a number, or a `BigInt` written as a bit
pattern) and returns a copy of the result list as a `Float64Array`. An unknown name throws a
`CgtError` of status 100 and makes no call. The views of the memory are made after each export call.
Each function also has one member of `f64`, made from one table:

| Member | Function | Arguments |
| ------ | -------- | --------- |
| `blueRedStringValue` | `blue_red_string_value` | `blue` |
| `greenTreeValue` | `green_tree_value` | `parent` |
| `greenGraphValue` | `green_graph_value` | `edges` |
| `nimProduct` | `nim_product` | `a`, `b` |
| `nimSquare` | `nim_square` | `a` |
| `nimPower` | `nim_power` | `a`, `e` |
| `nimInverse` | `nim_inverse` | `a` |
| `nimSqrt` | `nim_sqrt` | `a` |
| `nimTrace` | `nim_trace` | `a` |
| `nimOrder` | `nim_order` | `a` |
| `nimDiscreteLog` | `nim_discrete_log` | `base`, `a` |
| `nimIsPrimitive` | `nim_is_primitive` | `a` |
| `nimProduct128` | `nim_product_128` | `a`, `b` |
| `nimSquare128` | `nim_square_128` | `a` |
| `nimPower128` | `nim_power_128` | `a`, `e` |
| `nimInverse128` | `nim_inverse_128` | `a` |
| `nimWinningMove` | `nim_winning_move` | `heaps` |
| `misereNimIsPPosition` | `misere_nim_is_p_position` | `heaps` |
| `mooreNimIsPPosition` | `moore_nim_is_p_position` | `k`, `heaps` |
| `staircaseNimWinningMove` | `staircase_nim_winning_move` | `coins` |
| `laskerNimGrundy` | `lasker_nim_grundy` | `n` |
| `laskerNimIsPPosition` | `lasker_nim_is_p_position` | `heaps` |
| `octalGrundy` | `octal_grundy` | `outLen`, `code` |
| `octalPeriod` | `octal_period` | `outLen`, `code` |
| `hexGrundy` | `hex_grundy` | `outLen`, `code` |
| `subtractionGrundy` | `subtraction_grundy` | `outLen`, `set` |
| `subtractionPeriod` | `subtraction_period` | `set` |
| `birthday` | `birthday` | `x` |
| `simplestBetween` | `simplest_between` | `lo`, `hi` |
| `signExpansion` | `sign_expansion` | `x`, `outLen` |
| `fromSignExpansion` | `from_sign_expansion` | `signs` |
| `canonicalOptions` | `canonical_options` | `x` |
| `thermographOfNumber` | `thermograph_of_number` | `x` |
| `thermograph` | `thermograph` | `game` |
| `wythoffPair` | `wythoff_pair` | `k` |
| `isWythoffPPosition` | `is_wythoff_p_position` | `a`, `b` |
| `wythoffWinningMove` | `wythoff_winning_move` | `a`, `b` |

A `u64` is a `BigInt` (or a safe integer in an argument), a `u128` is a `BigInt`, a dyadic is
`{ numerator, exponent }`, a game is `{ number: dyadic }` or `{ left: [...], right: [...] }`. A result
struct is a frozen object; a thermograph has `mast`, `temperature`, `left_wall` and `right_wall`.

```js
import { readFileSync } from 'node:fs';
import { load, CgtError } from './wasm/js/cgt.js';

const m = await load(readFileSync('target/wasm32-unknown-unknown/release/ricemath_cgt_wasm.wasm'));
console.log(m.f64.nimProduct(12345n, 6789n));
try {
  m.f64.nimInverse(0n);
} catch (e) {
  if (e instanceof CgtError) console.log(e.status, e.code, e.input);
}
```

## Tests and proof of equal bits

The final WebAssembly gate step builds the release module, copies it to `target/wasm/`,
then runs `wasm/tests/check-types.mjs` and `wasm/tests/replay.mjs` with Node's standard library.
If Node or the `wasm32-unknown-unknown` Rust target is absent, the step prints `SKIPPED:`.

The native example `wasm/examples/fixture_results.rs` includes all six fixture files directly.
It calls the same numbered ABI dispatcher as the module and checks each fixture's error column.
An unexpected success, core error, or `BadCall` stops the example with a diagnostic and exit 1.
The files contain 1961, 45, 53, 128, 49 and 95 rows respectively: 2331 rows in total.
The latter two nim tables include one more row each than the task packet counts.

Each tab-separated record has the format
`R <function number> <function name> <case> <argument bits> <result bits> <status> <detail field>`.
Argument and result lists contain comma-separated, lowercase, 16-digit hexadecimal slot bits;
`-` denotes an empty list or detail field. The final line is `END <count>`.
This stream can also be consumed by other language replays.

The Node replay rejects module imports, mismatched counts, missing function numbers, and
any difference in result length, slot bits, status or detail field. It passes input bits as
`BigInt` values and inspects output storage as `BigUint64Array`, preserving NaN payloads.
It prints at most 20 row differences and checks three named members against raw `call`.
The type check compares source exports, runtime exports, declaration value exports and every
`Functions` member, and verifies a private package with no dependencies.

Run the checks through `nice -n 10 tools/gate.sh`. Success prints `types check:` and
`wasm replay: 2331 fixture rows with equal bits`; the gate's last line is `GATE GREEN`.

## Example

[`wasm/js/example.mjs`](../wasm/js/example.mjs) prints exact results for nimber multiplication,
a Blue-Red string, a surreal birthday, a subtraction game and a Wythoff pair, followed by an
invalid-input error. All printed numbers and error fields come from the module.
The gate runs this script and compares its output with the block below.

<!-- expected output of wasm/js/example.mjs -->
```text
nimProduct: 1
blueRedStringValue: numerator=1 exponent=1
birthday: 3
subtractionGrundy: 0,1,2,3,0,1,2,3
wythoffPair: 16,26
error: status=257 code=invalid_input input=a reason=the nimber 0 has no inverse
```
