# ricemath-cgt

Compute exact combinatorial game theory results in Rust for game developers, engineers and scientists: nimber arithmetic, Sprague-Grundy values, Bouton's nim, Moore's Nim_k, Wythoff's game, Hackenbush, finite-birthday surreal numbers and thermographs.

## What you can compute

- [Multiply, invert and take square roots of nimbers](docs/guide/nimber-arithmetic.md): field operations, trace and multiplicative order.
- [Find winning nim moves and test nim variants](docs/guide/nim-winning-moves.md): normal play, Bouton's misere rule and Moore's Nim_k.
- [Compute subtraction-game Grundy values and periods](docs/guide/subtraction-game-grundy-values.md): mex recurrence and window cycle detection.
- [Compute octal-game Grundy values and certified periods](docs/guide/octal-game-grundy-values.md): Kayles, Dawson's Kayles and the Guy-Smith periodicity theorem.
- [Work with finite-birthday surreal numbers](docs/guide/surreal-numbers.md): dyadic rationals, birthdays, sign expansions and canonical options.
- [Evaluate Hackenbush strings and trees](docs/guide/hackenbush-values.md): Berlekamp's Blue-Red rule and the Green-tree colon principle.
- [Find Wythoff P-positions and winning moves](docs/guide/wythoff-winning-moves.md): complementary Beatty sequences computed with integer square roots.
- [Construct thermographs from game options](docs/guide/thermograph-mean-and-temperature.md): exact mast (mean), temperature and walls.

See the [guide index](docs/guide/index.md) for a question-to-function map.

## Install and find a winning nim move

The package is `ricemath-cgt`; Rust imports use `ricemath_cgt`.
Version 0.1.0 is prepared for release, but nothing is published and `publish = false` remains set.
After the owner publishes it, add this dependency to `Cargo.toml`:

```toml
[dependencies]
ricemath-cgt = "0.1.0"
```

For a local checkout now, use `ricemath-cgt = { path = "../ricemath-cgt-rust" }`,
replacing the path with the checkout location. This quick start finds a normal-play move:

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

The tuple contains the heap index and its new token count. `None` means no winning move.
The same block runs in [tests/doc_examples.rs](tests/doc_examples.rs).

## Find a public function

All functions below are re-exported by [src/lib.rs](src/lib.rs).
They return exact values. None uses physical units: heap sizes count tokens, indices count
entries, periods count heap sizes, birthdays count days, and game values and temperatures
are dimensionless. A nimber is a field element, not an ordinary integer product.
`P` means a losing position for the player to move under the specified play convention.
Rows returning a fallible value use `Result<_, Error>`; see the error rules below.

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| [`nim_product`](spec/nim.yaml) | Product nimber `u64` (dimensionless) | `a`, `b`: nimbers | Conway nim multiplication by half splitting; Lenstra is cited. |
| [`nim_square`](spec/nim.yaml) | Square nimber `u64` (dimensionless) | `a`: nimber | Nim product of `a` with itself. |
| [`nim_power`](spec/nim.yaml) | Power nimber `u64` (dimensionless) | `a`: nimber; `e`: integer exponent | Square and multiply; exponent zero gives one, including for zero. |
| [`nim_inverse`](spec/nim.yaml) | Inverse nimber `u64` (dimensionless) | `a`: nonzero nimber | Zero is invalid. |
| [`nim_sqrt`](spec/nimfield.yaml) | Square-root nimber `u64` (dimensionless) | `a`: nimber | Inverts nim squaring. |
| [`nim_trace`](spec/nimfield.yaml) | GF(2) element `u64` (zero or one) | `a`: nimber | Field trace from the field of `2^64` nimbers. |
| [`nim_order`](spec/nimfield.yaml) | Multiplicative order `u64` (count) | `a`: nonzero nimber | Smallest positive exponent giving one. |
| [`nim_winning_move`](spec/nimpos.yaml) | Optional `(usize, u64)` (heap index, tokens left) | `heaps`: token counts | Normal play; chooses the first heap that works. |
| [`misere_nim_is_p_position`](spec/nimpos.yaml) | P-position flag `bool` (unitless) | `heaps`: token counts | Bouton's rule; taking the last token loses. |
| [`moore_nim_is_p_position`](spec/nimpos.yaml) | P-position flag `bool` (unitless) | `heaps`: token counts; `k`: heap count | Moore's Nim_k; `k` must be positive. |
| [`subtraction_grundy`](spec/subtraction.yaml) | Fills `out` with `u32` nimbers (dimensionless) | `set`: allowed token counts; `out`: heap-size-indexed buffer | Sprague-Grundy mex recurrence; no allocation. |
| [`subtraction_period`](spec/subtraction.yaml) | `(usize, usize)` (preperiod, period in heap sizes) | `set`: allowed token counts | Exact window cycle detection by Brent's method. |
| [`octal_grundy`](spec/octal.yaml) | Fills `out` with `u32` nimbers (dimensionless) | `code`: octal move rules; `out`: heap-size-indexed buffer | One-heap Grundy values. |
| [`octal_period`](spec/octal.yaml) | Optional `(usize, usize)` (start, period in heap sizes) | `code`: octal rules; `out`: heap-size-indexed buffer | Fills `out`; `None` means no certificate in this prefix. |
| [`birthday`](spec/surreal.yaml) | Birthday `u64` (days) | `x`: dimensionless `Dyadic` | Finite-birthday surreal number. |
| [`simplest_between`](spec/surreal.yaml) | Simplest `Dyadic` (dimensionless) | `lo`, `hi`: optional dimensionless bounds | Strictly between bounds; `None` means unbounded. |
| [`sign_expansion`](spec/surreal.yaml) | Written length `usize` (sign count) | `x`: dimensionless `Dyadic`; `out`: sign buffer | Writes signs as `i8` values, each +1 or -1. |
| [`from_sign_expansion`](spec/surreal.yaml) | `Dyadic` (dimensionless) | `signs`: sequence of +1 and -1 | Inverse sign expansion. |
| [`canonical_options`](spec/surreal.yaml) | Two optional `Dyadic` values (dimensionless) | `x`: dimensionless `Dyadic` | Left and right options of the canonical number form. |
| [`blue_red_string_value`](spec/hackenbush.yaml) | `Dyadic` game value (dimensionless) | `blue`: edge colours, ground upward | Berlekamp's rule; true is Blue/Left, false is Red/Right. |
| [`green_tree_value`](spec/hackenbush.yaml) | Tree nimber `u64` (dimensionless) | `parent`: vertex indices | Colon principle; ground is vertex zero. |
| [`wythoff_pair`](spec/wythoff.yaml) | `(u64, u64)` P-position (tokens per heap) | `k`: pair index | Integer evaluation of the golden-ratio Beatty sequences. |
| [`is_wythoff_p_position`](spec/wythoff.yaml) | P-position flag `bool` (unitless) | `a`, `b`: token counts | Either heap order is accepted. |
| [`wythoff_winning_move`](spec/wythoff.yaml) | Optional `(u64, u64)` (tokens left per heap) | `a`, `b`: token counts | Keeps most tokens, then the larger first heap; preserves heap order. |
| [`thermograph_of_number`](spec/thermograph.yaml) | `Thermograph` (dimensionless game values and temperatures) | `x`: dimensionless `Dyadic` | Number mast, temperature and walls. |
| [`thermograph`](spec/thermograph.yaml) | `Thermograph` (dimensionless game values and temperatures) | `left`, `right`: option thermographs | Scaffold construction for temperatures `t >= -1`. |

The root also exports `Dyadic`, `Error`, `Thermograph`, `MAX_POINTS` and `VERSION`.
`Thermograph` exposes `mast()`, `temperature()`, `left_wall()` and `right_wall()`.

Function counts. The table above lists the 26 functions of the original release 0.1.0; they are re-exported at the crate root.
The current crate has 37 specified functions (`spec/`, all implemented): the 26 root functions and 11 module functions that are not re-exported at the root:
`nimfield::{nim_discrete_log, nim_is_primitive, nim_product_128, nim_square_128, nim_power_128, nim_inverse_128}`,
`nimpos::{staircase_nim_winning_move, lasker_nim_grundy, lasker_nim_is_p_position}`, `octal::hex_grundy` and `hackenbush::green_graph_value`.
These module functions cover hexadecimal games, Green Hackenbush on general graphs, the nim discrete logarithm and nimbers below `2^128`.
The "Later, not in 0.1" list of [PLAN.md](PLAN.md) still names these subjects; that PLAN wording is reported to the owner and is not changed here.

Hidden-number limitation. As PLAN.md adjustment 3 states, `thermograph` builds scaffolds for temperatures `t >= -1` only.
A form whose scaffolds do not meet at `t = -1` hides a number (for example `{-5 | 5} = 0` or `{1 | 5} = 2`) and gives `NoValue`; it does not return the mast of the hidden number.

## Handle errors and exact inputs

`Error` is non-exhaustive and implements `Display` and `core::error::Error`.
`InvalidInput { name, reason }` identifies the first invalid argument, checked in argument order.
`NoValue { reason }` reports a result that does not exist, exceeds a supported bound or overflows.

- Nim inverse and order reject zero as `InvalidInput` named `a`; Moore's Nim_k rejects `k = 0`.
- Subtraction sets must be nonempty, strictly increasing and within `1..=64`; otherwise `InvalidInput` names `set`. Period search is bounded by `2^24` steps and can return `NoValue`.
- Octal codes must be `0.` followed by 1 to 32 octal digits, ending in a nonzero digit; otherwise `InvalidInput` names `code`. Grundy values reaching 8192 give `NoValue`.
- `Dyadic` stores `m / 2^k` in lowest terms, with `m: i64` and `k <= 62`. `Dyadic::new` rejects a larger exponent; arithmetic outside the representation gives `NoValue`. Its `checked_*` methods return `Option`; its `try_*` methods return `Result`.
- Surreal bounds with `lo >= hi` give `InvalidInput` named `hi`; signs other than +1 or -1 name `signs`. A short sign buffer names `out`; unrepresentable results give `NoValue`.
- Green trees allow at most 256 edges and require `parent[i - 1] < i`; otherwise `InvalidInput` names `parent`. Blue-Red values and Wythoff pairs outside their result types give `NoValue`.
- Thermograph option lists must both be nonempty; otherwise `InvalidInput` names `left` or `right`. Hidden-number forms such as `{-5 | 5}` and walls exceeding 32 points give `NoValue`. See [PLAN.md](PLAN.md) for the scaffold limits.

For Grundy functions, the caller's output length selects the computed prefix; an empty output is valid.
Heap lists may be empty and may contain zero-sized heaps. `None` from a move search is an ordinary result.

There is no `f32` or `f64` API. Keep inputs and outputs as integers, nimbers or `Dyadic` values.
The crate has no dependencies, allocates nothing and forbids unsafe code.
For `no_std`, disable the default `std` feature:
`ricemath-cgt = { version = "0.1.0", default-features = false }` after publication;
use `path` instead of `version` for a local checkout. Caller-provided buffers work in either mode.

## Check accuracy and validation

[The validation report](docs/validation-report.json) covers 26 functions: 1961 fixture rows, comprising 1840 successful exact-output rows and 121 error rows.
Route O uses Python integers and fractions; every output field is checked for equality, without floating point tolerance.
Route S uses separate methods such as brute force, independent recurrences and pointwise wall evaluation; [PLAN.md](PLAN.md) describes these checks and route P algebraic properties.
Route X adds 29 mpmath Wythoff-pair checks; other functions use routes S and P instead. S and P counts are not recorded in the report.
Thermographs validate the scaffold definition; no independent game engine checked the cooling definition. Speed and floating point accuracy are not measured.

## C library

The C library header `capi/include/ricemath_cgt.h` declares 39 exports: 36 of the 37 specified functions (all except `thermograph`) and the 3 helpers `rm_cgt_error_kind`, `rm_cgt_error_kind_name` and `rm_cgt_version`. The original C release had 25 functions (the 26 root functions except `thermograph`); the 11 module functions were added later.
`unsafe` is only at the C boundary, and the library is not published.
See [the C API guide](docs/c-api.md) for build, link and call instructions.

A pure Go port of every function is in `go/` (package `cgt`, standard library only); see [docs/go.md](docs/go.md).

A pure-Perl port of every function is in `perl/` (dist `Math::RiceMath::Cgt`, not on CPAN); see [docs/perl.md](docs/perl.md).

- [Excel add-in](docs/excel.md)
- [Excel XLL](docs/excel-xll.md)

## JavaScript and WebAssembly

The WebAssembly module exposes the exact Rust results through an ES module wrapper for Node and browsers.
The package is private and not published; see [docs/wasm.md](docs/wasm.md) for build instructions and a runnable Node example.

## Python

The Python package `pyrmathcgt` uses ctypes over the C library; its PyPI package name is `pyrmathcgt` (platform wheels with the C library inside).
See [docs/python.md](docs/python.md) for setup, the API and a checked example.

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

mpmath 1.3.0 (BSD-3-Clause) supplies route X values only. The specs record `read: none`
with a locator naming the generator routes and documentation; its source was not read.
See [PROVENANCE.md](PROVENANCE.md) and [NOTICE](NOTICE) for the recorded provenance.

Licence: `MIT OR Apache-2.0`, as stated in [Cargo.toml](Cargo.toml).
