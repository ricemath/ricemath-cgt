# ricemath-cgt

`ricemath-cgt` calculates exact results of combinatorial game theory in Rust.
It is for game developers, engineers and scientists.
It calculates nimber arithmetic, Sprague-Grundy values, Bouton's nim, Moore's Nim_k, Wythoff's game, Hackenbush, finite-birthday surreal numbers and thermographs.
Every result comes from exact integer arithmetic, so the results are the same on every platform.

- `no_std`: disable the default `std` feature.
- No allocation: caller-provided buffers hold the output.
- No unsafe code: the crate forbids it.
- No dependencies.
- Exact values only: integers, nimbers and the dyadic type `Dyadic`. There is no `f32` or `f64` API.

## Install

```sh
cargo add ricemath-cgt
```

Or add this line to the `[dependencies]` table of `Cargo.toml`:

```toml
ricemath-cgt = "0.1"
```

For `no_std`, disable the default `std` feature: `ricemath-cgt = { version = "0.1", default-features = false }`.
Caller-provided buffers work in both modes.
The package name is `ricemath-cgt`. Rust code imports `ricemath_cgt`.

For JavaScript (Node 22 or later), run `npm install @ricemath/cgt`. See [docs/wasm.md](docs/wasm.md).

## Example

This example finds a winning move in normal-play nim:

```rust
use ricemath_cgt::nim_winning_move;
let mut heaps = [1_u64, 2];
let winning_move = nim_winning_move(&heaps);
assert_eq!(winning_move, Some((1, 1)));
if let Some((index, remaining)) = winning_move {
    heaps[index] = remaining;
}
let nim_sum = heaps.iter().fold(0, |sum, heap| sum ^ heap);
assert_eq!(nim_sum, 0);
assert_eq!(nim_winning_move(&heaps), None);
```

The tuple holds the heap index and its new token count. `None` means that no winning move exists.
The same block runs as a test in [tests/doc_examples.rs](tests/doc_examples.rs).

## What you can calculate

- [Multiply, invert and take square roots of nimbers](docs/guide/nimber-arithmetic.md): field operations, trace and multiplicative order.
- [Find winning nim moves and test nim variants](docs/guide/nim-winning-moves.md): normal play, Bouton's misere rule and Moore's Nim_k.
- [Compute subtraction-game Grundy values and periods](docs/guide/subtraction-game-grundy-values.md): mex recurrence and window cycle detection.
- [Compute octal-game Grundy values and certified periods](docs/guide/octal-game-grundy-values.md): Kayles, Dawson's Kayles and the Guy-Smith periodicity theorem.
- [Work with finite-birthday surreal numbers](docs/guide/surreal-numbers.md): dyadic rationals, birthdays, sign expansions and canonical options.
- [Evaluate Hackenbush strings and trees](docs/guide/hackenbush-values.md): Berlekamp's Blue-Red rule and the Green-tree colon principle.
- [Find Wythoff P-positions and winning moves](docs/guide/wythoff-winning-moves.md): complementary Beatty sequences with integer square roots.
- [Construct thermographs from game options](docs/guide/thermograph-mean-and-temperature.md): exact mast (mean), temperature and walls.

The [guide index](docs/guide/index.md) maps each question to a function.

## Functions

[src/lib.rs](src/lib.rs) re-exports all functions of this table. They return exact values.
No function uses physical units. Heap sizes count tokens, and indices count entries.
Periods count heap sizes, and birthdays count days. Game values and temperatures are dimensionless.
A nimber is a field element, not an ordinary integer product.
`P` means a losing position for the player to move under the given play convention.
A fallible function returns `Result<_, Error>`. The error rules are below.

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| [`nim_product`](spec/nim.yaml) | Product nimber `u64` (dimensionless) | `a`, `b`: nimbers | Conway nim multiplication by half splitting; Lenstra is cited. |
| [`nim_square`](spec/nim.yaml) | Square nimber `u64` (dimensionless) | `a`: nimber | Nim product of `a` with itself. |
| [`nim_power`](spec/nim.yaml) | Power nimber `u64` (dimensionless) | `a`: nimber; `e`: integer exponent | Square and multiply; exponent zero gives one, also for zero. |
| [`nim_inverse`](spec/nim.yaml) | Inverse nimber `u64` (dimensionless) | `a`: nonzero nimber | Zero is invalid. |
| [`nim_sqrt`](spec/nimfield.yaml) | Square-root nimber `u64` (dimensionless) | `a`: nimber | Inverts nim squaring. |
| [`nim_trace`](spec/nimfield.yaml) | GF(2) element `u64` (zero or one) | `a`: nimber | Field trace from the field of `2^64` nimbers. |
| [`nim_order`](spec/nimfield.yaml) | Multiplicative order `u64` (count) | `a`: nonzero nimber | Smallest positive exponent that gives one. |
| [`nim_winning_move`](spec/nimpos.yaml) | Optional `(usize, u64)` (heap index, tokens left) | `heaps`: token counts | Normal play; chooses the first heap that works. |
| [`misere_nim_is_p_position`](spec/nimpos.yaml) | P-position flag `bool` (unitless) | `heaps`: token counts | Bouton's rule; the player who takes the last token loses. |
| [`moore_nim_is_p_position`](spec/nimpos.yaml) | P-position flag `bool` (unitless) | `heaps`: token counts; `k`: heap count | Moore's Nim_k; `k` must be positive. |
| [`subtraction_grundy`](spec/subtraction.yaml) | Fills `out` with `u32` nimbers (dimensionless) | `set`: allowed token counts; `out`: heap-size-indexed buffer | Sprague-Grundy mex recurrence; no allocation. |
| [`subtraction_period`](spec/subtraction.yaml) | `(usize, usize)` (preperiod, period in heap sizes) | `set`: allowed token counts | Exact window cycle detection by Brent's method. |
| [`octal_grundy`](spec/octal.yaml) | Fills `out` with `u32` nimbers (dimensionless) | `code`: octal move rules; `out`: heap-size-indexed buffer | One-heap Grundy values. |
| [`octal_period`](spec/octal.yaml) | Optional `(usize, usize)` (start, period in heap sizes) | `code`: octal rules; `out`: heap-size-indexed buffer | Fills `out`; `None` means no certificate in this prefix. |
| [`birthday`](spec/surreal.yaml) | Birthday `u64` (days) | `x`: dimensionless `Dyadic` | Finite-birthday surreal number. |
| [`simplest_between`](spec/surreal.yaml) | Simplest `Dyadic` (dimensionless) | `lo`, `hi`: optional dimensionless bounds | Strictly between the bounds; `None` means unbounded. |
| [`sign_expansion`](spec/surreal.yaml) | Written length `usize` (sign count) | `x`: dimensionless `Dyadic`; `out`: sign buffer | Writes signs as `i8` values, each +1 or -1. |
| [`from_sign_expansion`](spec/surreal.yaml) | `Dyadic` (dimensionless) | `signs`: sequence of +1 and -1 | Inverse sign expansion. |
| [`canonical_options`](spec/surreal.yaml) | Two optional `Dyadic` values (dimensionless) | `x`: dimensionless `Dyadic` | Left and right options of the canonical number form. |
| [`blue_red_string_value`](spec/hackenbush.yaml) | `Dyadic` game value (dimensionless) | `blue`: edge colours, ground upward | Berlekamp's rule; true is Blue/Left, false is Red/Right. |
| [`green_tree_value`](spec/hackenbush.yaml) | Tree nimber `u64` (dimensionless) | `parent`: vertex indices | Colon principle; the ground is vertex zero. |
| [`wythoff_pair`](spec/wythoff.yaml) | `(u64, u64)` P-position (tokens per heap) | `k`: pair index | Integer evaluation of the golden-ratio Beatty sequences. |
| [`is_wythoff_p_position`](spec/wythoff.yaml) | P-position flag `bool` (unitless) | `a`, `b`: token counts | Both heap orders are accepted. |
| [`wythoff_winning_move`](spec/wythoff.yaml) | Optional `(u64, u64)` (tokens left per heap) | `a`, `b`: token counts | Keeps most tokens, then the larger first heap; keeps the heap order. |
| [`thermograph_of_number`](spec/thermograph.yaml) | `Thermograph` (dimensionless game values and temperatures) | `x`: dimensionless `Dyadic` | Number mast, temperature and walls. |
| [`thermograph`](spec/thermograph.yaml) | `Thermograph` (dimensionless game values and temperatures) | `left`, `right`: option thermographs | Scaffold construction for temperatures `t >= -1`. |

The crate root also exports `Dyadic`, `Error`, `Thermograph`, `MAX_POINTS` and `VERSION`.
`Thermograph` has the methods `mast()`, `temperature()`, `left_wall()` and `right_wall()`.

The table above lists the 26 functions of the original release 0.1.0. The crate root re-exports them.
The crate has 37 specified functions (`spec/`, all implemented).
They are the 26 root functions and 11 module functions that the root does not re-export:
`nimfield::{nim_discrete_log, nim_is_primitive, nim_product_128, nim_square_128, nim_power_128, nim_inverse_128}`,
`nimpos::{staircase_nim_winning_move, lasker_nim_grundy, lasker_nim_is_p_position}`, `octal::hex_grundy` and `hackenbush::green_graph_value`.
These module functions cover hexadecimal games, Green Hackenbush on general graphs, the nim discrete logarithm and nimbers below `2^128`.
The "Later, not in 0.1" list of [PLAN.md](PLAN.md) still names these subjects.

Hidden numbers: as PLAN.md adjustment 3 states, `thermograph` builds scaffolds for temperatures `t >= -1` only.
A form whose scaffolds do not meet at `t = -1` hides a number, for example `{-5 | 5} = 0` or `{1 | 5} = 2`.
Such a form gives `NoValue`. It does not return the mast of the hidden number.

## Errors and exact inputs

`Error` is non-exhaustive. It implements `Display` and `core::error::Error`.
`InvalidInput { name, reason }` names the first invalid argument, in argument order.
`NoValue { reason }` tells that a result does not exist, is larger than a supported bound or overflows.

- Nim inverse and order reject zero as `InvalidInput` named `a`. Moore's Nim_k rejects `k = 0`.
- A subtraction set must be nonempty, strictly increasing and in `1..=64`. If not, `InvalidInput` names `set`. The period search stops after `2^24` steps and can return `NoValue`.
- An octal code must be `0.` and then 1 to 32 octal digits, with a nonzero last digit. If not, `InvalidInput` names `code`. A Grundy value of 8192 gives `NoValue`.
- `Dyadic` stores `m / 2^k` in lowest terms, with `m: i64` and `k <= 62`. `Dyadic::new` rejects a larger exponent. Arithmetic outside the representation gives `NoValue`. The `checked_*` methods return `Option`, and the `try_*` methods return `Result`.
- Surreal bounds with `lo >= hi` give `InvalidInput` named `hi`. A sign that is not +1 or -1 names `signs`. A short sign buffer names `out`. A result that the type cannot hold gives `NoValue`.
- A Green tree has at most 256 edges and needs `parent[i - 1] < i`. If not, `InvalidInput` names `parent`. Blue-Red values and Wythoff pairs outside their result types give `NoValue`.
- Both thermograph option lists must be nonempty. If not, `InvalidInput` names `left` or `right`. Hidden-number forms such as `{-5 | 5}` and walls with more than 32 points give `NoValue`. [PLAN.md](PLAN.md) gives the scaffold limits.

For Grundy functions, the length of the output buffer sets the calculated prefix. An empty output is valid.
A heap list can be empty and can contain heaps of size zero. `None` from a move search is a usual result.

## Accuracy and validation

[The validation report](docs/validation-report.json) covers 26 functions with 1961 fixture rows: 1840 exact-output rows and 121 error rows.
Route O uses Python integers and fractions. The test checks every output field for equality, with no floating point tolerance.
Route S uses separate methods, for example brute force, independent recurrences and pointwise wall evaluation.
[PLAN.md](PLAN.md) describes these checks and the algebraic properties of route P.
Route X adds 29 mpmath checks of Wythoff pairs. The other functions use routes S and P. The report does not record the S and P counts.
The thermograph tests check the scaffold definition. No independent game engine checked the cooling definition.
Speed and floating point accuracy are not measured.

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python (package `pyrmathcgt`). Status: partial. See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a binding over the C library for C. Status: partial. See [docs/c-api.md](docs/c-api.md).
The header `capi/include/ricemath_cgt.h` declares 39 exports: 36 of the 37 specified functions (all but `thermograph`) and the 3 helpers `rm_cgt_error_kind`, `rm_cgt_error_kind_name` and `rm_cgt_version`. The original C release had 25 functions (the 26 root functions except `thermograph`).

### WebAssembly and JavaScript

The repository of this crate also contains a binding over this Rust library for WebAssembly and JavaScript (an ES module for Node and browsers). Status: complete, published on npm. Install it from npm with `npm install @ricemath/cgt`. See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go (package `cgt`, standard library only). Status: complete, not yet published. Install it with `go get ricemath.com/cgt@latest`. The documentation is at https://pkg.go.dev/ricemath.com/cgt. See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a complete port for Perl (dist `Math::RiceMath::Cgt`). Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains a binding over the WebAssembly module for Excel (37 Office.js custom functions). Status: complete, not yet published. See [docs/excel.md](docs/excel.md).

- [Excel add-in](docs/excel.md)

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for Excel (XLL for 64-bit Excel for Windows). Status: partial. See [docs/excel-xll.md](docs/excel-xll.md).

### Python

The Python package `pyrmathcgt` uses ctypes over the C library; its PyPI package name is `pyrmathcgt` (platform wheels with the C library inside).
See [docs/python.md](docs/python.md) for setup, the API and a checked example.

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave. Status: partial. See [matlab/](matlab/).

## Citations and licence

The [specifications](spec/) record these sources as `read: none`, with locator `missing`:

- Berlekamp, Conway and Guy, *Winning Ways for your Mathematical Plays*: game theory, Berlekamp's rule and the colon principle.
- Conway, *On Numbers and Games*: nimbers, surreal numbers and thermographs.
- Siegel, *Combinatorial Game Theory*: games, periods, Hackenbush and thermographs.
- Bouton, *Nim, a game with a complete mathematical theory*: normal and misere nim.
- Moore, *A generalization of the game called nim*: Nim_k.
- Wythoff, *A modification of the game of nim*: two-heap P-positions.
- Guy and Smith, *The G-values of various games*: octal periodicity.
- Lenstra, *Nim multiplication*: nimber arithmetic.

mpmath 1.3.0 (BSD-3-Clause) supplies route X values only. The specs record `read: none`,
with a locator that names the generator routes and documentation. Its source was not read.
[PROVENANCE.md](PROVENANCE.md) and [NOTICE](NOTICE) record the provenance.

Licence: `MIT OR Apache-2.0`, as stated in [Cargo.toml](Cargo.toml).
