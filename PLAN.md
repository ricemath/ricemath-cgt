# PLAN: ricemath-cgt

Status 2026-12-01: 0.1.0 ready for the owner's publish. All function rows, the root re-exports
and validation report, and the release dry run are done.
Nothing is published. Plan source: the owner's `ricemathplan` directory
(domains/disc-discrete-esoteric.md row DISC-5; 08-owner-decisions.md; 14-citations-and-validation.md;
29-lint-standard-and-refactory.md).

## Why this crate is worth it (the plan row: "small community, near-zero options outside CGSuite")

1. CGSuite, the reference tool of the field, is GPL Java: it cannot be used in a permissive library and may not be read here.
2. No permissive Rust (or C) library covers nimber fields, octal-game periods, Wythoff, Hackenbush, surreal numbers and thermographs together (crates.io was not searched: no network in the seed session; the plan row states the gap).
3. Puzzle and game developers, teachers and recreational mathematicians need exact, small, embeddable answers: this crate is `no_std`, allocates nothing and has no dependency.
4. Every result is exact (integers, nimbers, dyadic rationals), so every check is an equality against two independent Python routes.
5. The risk is small: size M, short formulas, no float tolerance; the cost is the effort of the rows, and the crate also feeds calculator pages (a nim calculator, octal game tables).

## Scope of release 0.1

- Nimbers below `2^64` (seed `nim`, complete): product, square, power, inverse. Row `nimfield`:
  square root, trace, multiplicative order.
- Nim positions (`nimpos`): the winning move, misere nim (Bouton), Moore's `Nim_k`.
- Subtraction games (`subtraction`): Grundy values and the exact preperiod and period.
- Octal games (`octal`): Grundy values of one heap and the period proven by the octal periodicity
  theorem (a certificate inside the computed values).
- Surreal numbers with a finite birthday (`surreal`): birthday, the simplest number between two
  numbers, sign expansions both ways, the options of the canonical form.
- Hackenbush (`hackenbush`): the value of a Blue-Red string, the nimber of a Green tree.
- Wythoff's game (`wythoff`): the P-position pairs, the P-position test, a winning move.
- Thermographs (`thermograph`): of numbers and of games `{GL | GR}` given by the thermographs of
  their options: mast (mean), temperature, walls as exact points.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; `no_std` with the default
feature `std`; no allocation; no unsafe code; `publish = false` until the owner publishes; no
dependency on another ricemath crate; lint standard v1 from the first commit.

Adjustments to the plan row DISC-5 (2026-12-01):

1. No floating point and no dependency: every function of the row is exact, so the `Float` trait
   and `libm` of the other ricemath seeds are not used (Cargo.toml has no dependency at all).
2. "Surreal numbers (finite birthdays)" are the dyadic rationals: the type `Dyadic` is `m / 2^k`
   with `m` an `i64` and `k <= 62`; a result outside it is `Error::NoValue`.
3. "Thermographs/temperature basics" is the scaffold construction for temperatures `t >= -1`
   (numbers have negative temperatures, `-1/2^k`), from the thermographs of the options. General
   short games (canonical forms, comparison, sums of games, atomic weights) need allocation and
   are later (an `alloc` feature is an owner decision). A form whose scaffolds do not meet at
   `t = -1` (it hides a number, for example `{-5 | 5} = 0`) gives `NoValue`.
4. Added within the plan's subject: Wythoff's game, Hackenbush and nim variants (misere nim,
   `Nim_k`). They are small, exact and classic, and need no other crate.
5. Octal codes are `0.d1...dt` (up to 32 digits); codes with a first digit 4 (split without
   taking) and hexadecimal games are later.

Later, not in 0.1: short games in general (canonical forms, comparison, sums, infinitesimals,
atomic weights) with an `alloc` feature; loopy games; misere quotients; hexadecimal games and
first digit 4; nimber fields above `2^64` and the discrete logarithm; Green Hackenbush on general
graphs (the fusion principle); the Python package (its own repository), calculator pages,
other languages, the platform matrix of the owner decision of 2026-11-28, `thermograph` in the C library (it needs a public constructor).

## Design points

| # | Point |
|---|---|
| C1 | Exact only: integers, nimbers (`u64`), booleans and `Dyadic`. No floating point. |
| C2 | `Error` (one `#[non_exhaustive]` enum, `Display`, `core::error::Error`): `InvalidInput { name, reason }`, `NoValue { reason }`. Inputs are checked first, in the order of the arguments; the name is the argument name. |
| C3 | `Dyadic`: `num: i64`, `exp: u32 <= 62`, lowest terms (odd numerator or `exp = 0`), `Copy`, `Ord`, `Hash`; `new`, `from_int`, `numerator`, `exponent`, `is_integer`, `floor`, `checked_add/sub/neg/half` (`Option`), `try_add/sub/neg/half` (`Result`, `NoValue`), `Display` (`n` or `n/d`) and `FromStr` (`n` or `n/d`, `d` a power of two). Intermediate values are `i128`. |
| C4 | The nim product: the half split with three half-size products (module doc of `src/nim.rs`); the inverse `a^(2^64 - 2)`. |
| C5 | Outputs into caller slices (`out: &mut [u32]`, `out: &mut [i8]`) with `InvalidInput "out"` when too short; fixed stack arrays inside (Green trees at most 256 edges, octal mex bit set of 8192 bits, subtraction windows of 64 values). |
| C6 | Thermograph: walls are piecewise linear on `[-1, T]`, given by their points (ends and slope changes only); `LS(t) = max (RW(GL)(t) - t)`, `RS(t) = min (LW(GR)(t) + t)`, `T` the smallest `t >= -1` with `LS <= RS`; at most 32 points per wall. The crossings are halves of dyadic differences, so the result is exact. |
| C7 | Deterministic choices where a game has more than one answer: the nim move cuts the first heap that works; the Wythoff move keeps the most tokens, then the larger first heap; periods are the smallest period, then the smallest start. |
| C8 | One public module per row, declared in the seed. A stub holds only its doc (row, signatures, input rules, method). Only the seed functions are re-exported at the crate root now; the report row adds the others, so no function row edits `src/lib.rs`. |

## Fixture format: exact values

One file, `tests/fixtures/exact.tsv` (1961 rows; 26 functions), written by
`tools/oracle/gen_fixtures.py` with the MANIFEST (the same scheme as `exact.tsv` of
ricemath-graph-invariants, without a float file: no result here is a float):

- Columns `function case args error o x`. `args` are the arguments with `;` between them; a list
  has `,` between its values (`empty` for none); a dyadic is `n` or `n/d`; `none` is no bound or
  no option; a game is a number or `{a,b|c}`.
- `o` are the output fields as text with `;` between them, in the `Display` form of the crate
  (integers, `true`/`false`, dyadics `n/d`, lists with `,`, `none`); a thermograph is
  `mast;temperature;left wall;right wall` with the points `t:v` and `,` between them.
- The check is equality of every field with `o`, and with `x` where the row has one (the Wythoff
  pairs, mpmath). Error rows (`NoValue`, `InvalidInput:<name>`) have `-` in `o` and `x`.

`tests/common/mod.rs` has the parsers, the formatters and one replay helper (`replay`).

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded: the formulas are written
from the definitions (`PROVENANCE.md`). Each spec cites its books and papers with `read: none` and the
locator `missing`. No code of CGSuite (GPL) was read.

| Route | What | Where |
|---|---|---|
| O | The definition or standard method in Python integers and fractions (the half split nim product, the mex recursions, Bouton, Moore, Berlekamp, the colon principle, `isqrt` Wythoff pairs, the breakpoint thermograph) | `tools/oracle/formulas.py`, the `o` column |
| S | A second method sharing no code with O: the bitwise nim product from the Fermat 2-powers and Conway's mex table (`a, b < 32`); brute force P/N labels over every nim position (at most 4 heaps, 16 tokens); the Grundy value as the nim heap that makes a brute force P-position (no mex); Floyd's cycle method on windows; brute force mex over every multiset of octal heaps (n < 24); the day-by-day table of surreal numbers (day 9); the game value of each Hackenbush prefix by the simplicity rule; brute force Green Hackenbush over edge sets (at most 14 edges); a brute force Wythoff table (heaps below 48); a pointwise thermograph on the grid `-1 + i / 2^16`. 1767 checks; the generator stops on any difference | the generator only |
| X | mpmath 1.3.0 `floor(k phi)` at 60 digits for the Wythoff pairs (29 rows). No other library on the machine has a function of this crate (CGSuite is GPL and is not used): route S and P take its place | the `x` column |
| P | Laws and closed forms in the test files: field laws of the nimbers, subfields, Fermat 2-powers; nim move gives nim sum 0; known periods (Kayles 12); inverses (sign expansions); symmetry (colour swap, negation); mean and temperature of switches | the test files |

Hard cases in the fixtures: the nimbers 0, 1, `2^63`, `u64::MAX` and the Fermat 2-powers; the
inverse and the order of 0; `0^0`; the empty heap list; `k = 0` of `Nim_k`; subtraction sets with a
preperiod (`{3,17,40,63}`: 215 and 80), the largest element 64 and every element 1 to 64; Kayles
(period 12 from 71) and a short sequence without a certificate; bad octal codes; dyadics with
`k = 62`, `i64::MIN` and `i64::MAX`; simplest numbers and sign expansions that leave the type; a 64
edge Blue-Red string; a 256 edge Green stalk and 257 edges; Wythoff pairs at the `u64` limit; heaps
near `u64::MAX`; thermographs with `T = -1`, a hidden number (`{-5 | 5}`, `{{1|0} | {1|0}}`), empty
option lists, numbers `m / 2^10` and `i64::MIN`.

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. If a row cannot meet a
fixture row with a method that follows the stub doc, the author does not change the fixture and
writes in the commit message: the function, the fixture rows (case, args), the value found and the
method used. The owner then decides on a new generator run.

## Rows

| Row (key tail) | Content | Depends on | Status |
|---|---|---|---|
| seed | Shared API, `Dyadic`, `nim` (4 functions), oracle, fixtures, stubs, specs, lint standard v1, gate | - | done |
| NIM-FIELD-FUNCTIONS | `nimfield`: 3 functions | - | done |
| NIM-POSITIONS | `nimpos`: 3 functions | - | done |
| SUBTRACTION-GAMES | `subtraction`: 2 functions | - | done |
| OCTAL-GAMES | `octal`: 2 functions | - | done |
| SURREAL-NUMBERS | `surreal`: 5 functions | - | done |
| HACKENBUSH | `hackenbush`: 2 functions | - | done |
| WYTHOFF | `wythoff`: 3 functions | - | done |
| THERMOGRAPHS | `thermograph`: the type `Thermograph` and 2 functions | - | done |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above | done |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row | done |
| C-LIBRARY-1 to -7 | C library `capi/`: 25 functions (not `thermograph`), error details, generated header, C smoke test, fixture replay, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN | done |
| CGT-WASM-1 to -4 | WebAssembly module, private JavaScript wrapper, type checks, fixture replay and checked Node example in docs/wasm.md | C-LIBRARY-1 to -7 | done |
| CGT-PYTHON-1 to -4 | Local ctypes package, exact fixture replay, thread test and checked example in docs/python.md; not published | C-LIBRARY-1 to -7 | done |

Each function row edits only its own module file and spec file and creates its own test file, so the
eight rows run in parallel with disjoint file sets. They call only the public API, the seed
functions and the crate-internal helpers of the seed.

## Not measured or not done in the seed

- All 26 functions are implemented and replayed against the fixtures;
  `tests/replay_guard.rs` also proves that the helper rejects wrong results.
- The thermograph definition is the scaffold construction of design point C6, checked by two
  routes that implement the same definition (breakpoints and pointwise). No independent game
  engine checked it against the cooling definition of the books (not read; no CGSuite).
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- Speed is not measured. The octal functions are O(n^2 t); the nim inverse makes 128 products.
