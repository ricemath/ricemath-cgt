# ricemath-cgt

Combinatorial game theory in Rust with exact results: the field of nimbers below `2^64` (product,
inverse, square root, trace, order), nim and its variants (the winning move, misere nim, Moore's
`Nim_k`), Grundy values of subtraction and octal games with their proven periods, Wythoff's game,
Blue-Red and Green Hackenbush, surreal numbers with a finite birthday (dyadic rationals: birthday,
simplest number, sign expansion, canonical form) and thermographs of short games built from numbers.
`no_std`, no allocation, no dependency, no unsafe code, no floating point; an overflow is an error,
never a wrong value.

## Status: started, nothing published

The repository is seeded: the exact type `Dyadic`, the nim product and its powers, the oracle
fixtures of every planned function and the gate. The SkyBuild factory writes the other functions row
by row (`PLAN.md`). Nothing is on crates.io; the crate has `publish = false`.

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

The release row fills this table (function, what it gives, stated range, fixture rows equal).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
