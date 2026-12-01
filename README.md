# ricemath-cgt

Combinatorial game theory in Rust with exact results: the field of nimbers below `2^64` (product,
inverse, square root, trace, order), nim and its variants (the winning move, misere nim, Moore's
`Nim_k`), Grundy values of subtraction and octal games with their proven periods, Wythoff's game,
Blue-Red and Green Hackenbush, surreal numbers with a finite birthday (dyadic rationals: birthday,
simplest number, sign expansion, canonical form) and thermographs of short games built from numbers.
`no_std`, no allocation, no dependency, no unsafe code, no floating point; an overflow is an error,
never a wrong value.

## Status: 0.1.0 ready for the owner's publish

All 26 functions are implemented, re-exported at the crate root and checked by the gate.
The release dry run is complete; nothing is published. The crate keeps `publish = false`.
See [`docs/release-checklist-0.1.md`](docs/release-checklist-0.1.md) for the owner steps.

Every value is checked for equality against an exact Python oracle and a second independent method
(brute force over game positions, the mex definition, other recurrences, a pointwise evaluation).

```rust
use ricemath_cgt::{Dyadic, nim_inverse, nim_product};

assert_eq!(nim_product(16, 16), 24); // F (x) F = 3F/2 for a Fermat 2-power F
assert_eq!(nim_inverse(2), Ok(3)); // 2 (x) 3 = 1
let x: Dyadic = "5/8".parse().unwrap();
assert_eq!((x.numerator(), x.exponent()), (5, 3));
```

## Functions

Ranges follow [`spec/`](spec/). `Dyadic` is `m / 2^k`, with `m: i64` and `k <= 62`.
Counts come from [`docs/validation-report.json`](docs/validation-report.json):
fixture rows equal counts successful exact output rows (`o_rows`); error rows count checked errors.
Their sum is the total replayed rows. `wythoff_pair` also has 29 matching route X rows.

| Function | What it gives | Stated range | Fixture rows equal | Error rows |
|---|---|---|---:|---:|
| [`blue_red_string_value`](spec/hackenbush.yaml) | Blue-Red Hackenbush string value | Strings whose value fits `Dyadic`; else `NoValue` | 43 | 2 |
| [`green_tree_value`](spec/hackenbush.yaml) | Green Hackenbush tree nimber | At most 256 edges, `parent[i - 1] < i`; else `InvalidInput parent` | 30 | 3 |
| [`nim_product`](spec/nim.yaml) | Nim product | Every `u64` | 248 | 0 |
| [`nim_square`](spec/nim.yaml) | Nim square | Every `u64` | 49 | 0 |
| [`nim_power`](spec/nim.yaml) | Nim power | Every `u64`; exponent 0 gives 1, including `0^0` | 90 | 0 |
| [`nim_inverse`](spec/nim.yaml) | Multiplicative inverse | Nonzero `u64`; 0 is `InvalidInput a` | 48 | 1 |
| [`nim_sqrt`](spec/nimfield.yaml) | Nim square root | Every `u64` | 54 | 0 |
| [`nim_trace`](spec/nimfield.yaml) | Trace to GF(2) | Every `u64` | 54 | 0 |
| [`nim_order`](spec/nimfield.yaml) | Multiplicative order | Nonzero `u64`; 0 is `InvalidInput a` | 53 | 1 |
| [`nim_winning_move`](spec/nimpos.yaml) | First winning nim move, if any | Any heap list | 41 | 0 |
| [`misere_nim_is_p_position`](spec/nimpos.yaml) | Misere nim P-position test | Any heap list | 41 | 0 |
| [`moore_nim_is_p_position`](spec/nimpos.yaml) | Moore Nim_k P-position test | Any heap list; `k > 0`, else `InvalidInput k` | 123 | 11 |
| [`octal_grundy`](spec/octal.yaml) | Single-heap Grundy values | Code `0.d1..dt`, 1..=32 digits, last digit nonzero; Grundy value >= 8192 is `NoValue` | 49 | 6 |
| [`octal_period`](spec/octal.yaml) | Theorem-certified period, if found | Same code and Grundy bounds; invalid code is `InvalidInput code` | 25 | 6 |
| [`subtraction_grundy`](spec/subtraction.yaml) | Grundy values into a caller buffer | Nonempty, strictly increasing set in 1..=64; else `InvalidInput set` | 29 | 5 |
| [`subtraction_period`](spec/subtraction.yaml) | Exact preperiod and period | Same set rule; more than `2^24` steps without a cycle is `NoValue` | 28 | 5 |
| [`birthday`](spec/surreal.yaml) | Finite surreal birthday | Every `Dyadic` | 68 | 0 |
| [`simplest_between`](spec/surreal.yaml) | Simplest number between optional bounds | `Dyadic` bounds; `lo >= hi` is `InvalidInput hi`; unrepresentable result is `NoValue` | 83 | 5 |
| [`sign_expansion`](spec/surreal.yaml) | Sign expansion into a caller buffer | Every `Dyadic`; short buffer is `InvalidInput out` | 65 | 65 |
| [`from_sign_expansion`](spec/surreal.yaml) | Dyadic value of a sign expansion | Only +1 and -1, else `InvalidInput signs`; unrepresentable result is `NoValue` | 69 | 3 |
| [`canonical_options`](spec/surreal.yaml) | Canonical left and right options | Every `Dyadic` | 68 | 0 |
| [`thermograph_of_number`](spec/thermograph.yaml) | Number mast, temperature and walls | `Dyadic` input; at most 32 points per wall | 16 | 0 |
| [`thermograph`](spec/thermograph.yaml) | Mast, temperature and walls from options | Both option lists nonempty; `NoValue` if `LS(-1) < RS(-1)` or a wall needs >32 points | 25 | 5 |
| [`wythoff_pair`](spec/wythoff.yaml) | Wythoff P-position pair | Every `u64` index; pair above `u64::MAX` is `NoValue` | 29 | 3 |
| [`is_wythoff_p_position`](spec/wythoff.yaml) | Wythoff P-position test | Every pair of `u64` heaps | 206 | 0 |
| [`wythoff_winning_move`](spec/wythoff.yaml) | Winning move retaining most tokens, if any | Every pair of `u64` heaps | 206 | 0 |

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
