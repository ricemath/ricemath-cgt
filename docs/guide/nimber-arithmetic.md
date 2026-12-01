# Multiply, invert and take square roots of nimbers

The `ricemath-cgt` Rust crate computes the nim product (Conway's nimber multiplication), nim inverse, square root, trace and multiplicative order exactly, for nimbers below `2^64`.
Nimbers are dimensionless integers in a `u64`. Nim addition is XOR (`^`). Multiplication uses half splitting; Conway and Lenstra are cited.

## Compute a nim product, inverse and square root in Rust

```rust
use ricemath_cgt::{Error, nim_inverse, nim_order, nim_power};
use ricemath_cgt::{nim_product, nim_sqrt, nim_square, nim_trace};
let (a, b) = (2_u64, 3_u64);
let inverse = nim_inverse(a).unwrap();
println!("{a} x {b} = {}, 1/{a} = {inverse}", nim_product(a, b));
println!("sqrt({b}) = {}, trace = {}", nim_sqrt(b), nim_trace(a));
assert_eq!((nim_product(a, b), inverse, nim_sqrt(b)), (1, 3, 2));
assert_eq!((nim_square(a), nim_power(a, 3), nim_trace(a)), (3, 1, 0));
assert_eq!(nim_order(a), Ok(3));
for error in [nim_inverse(0).err(), nim_order(0).err()] {
    assert!(matches!(error, Some(Error::InvalidInput { name: "a", .. })));
}
```

## Inputs

| Input (dimensionless) | Used by | Valid range | Outside the range |
|---|---|---|---|
| nimber `a` | all seven functions | every `u64`; nonzero for `nim_inverse`, `nim_order` | zero gives `InvalidInput` named `a` |
| nimber `b` | `nim_product` | every `u64` | not possible |
| integer exponent `e` | `nim_power` | every `u64`; `e = 0` gives 1, also for `a = 0` | not possible |

`nim_trace` returns 0 or 1. `nim_order` returns the smallest positive exponent giving 1.

## Handle the zero inverse error

Only `nim_inverse` and `nim_order` return `Result`; match on it or use `?`.
`Error` is non-exhaustive, so a `match` on its variants needs a wildcard arm.

## Accuracy

Results are exact; the tests compare for equality. Fixture rows in [the validation report](../validation-report.json): `nim_product` 248, `nim_square` 49, `nim_power` 90, `nim_inverse` 49 (1 error row), `nim_sqrt` 54, `nim_trace` 54, `nim_order` 54 (1 error row).
The reference values come from Python integers. No independent combinatorial game library checked them. Speed is not measured.

## Pitfalls

- A nim product is not the ordinary integer product: `2 x 3` is 1.
- Add nimbers with `^`, not `+`. The exponent of `nim_power` is an ordinary integer.
- There is no `f32` or `f64` API. Do not pass nimbers through floating point.

## Related

Specifications [nim.yaml](../../spec/nim.yaml), [nimfield.yaml](../../spec/nimfield.yaml); [find winning nim moves](nim-winning-moves.md); [subtraction-game Grundy values](subtraction-game-grundy-values.md).
