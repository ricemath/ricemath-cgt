# Multiply, invert and take square roots of nimbers

Nim multiplication (Conway's nimber product), the nim inverse, nim square root, trace and multiplicative order are computed exactly for nimbers below `2^64`, the field of `2^64` elements, by the `ricemath-cgt` Rust crate.
Nimbers are dimensionless integers stored as `u64`. Nim addition is XOR (`^`). Multiplication uses half splitting; Conway and Lenstra are cited.

## Compute a nim product, inverse and square root in Rust

```rust
use ricemath_cgt::{nim_inverse, nim_order, nim_power, nim_product};
use ricemath_cgt::{nim_sqrt, nim_square, nim_trace};
let (a, b) = (2_u64, 3_u64);
let inverse = nim_inverse(a).unwrap();
println!("{a} x {b} = {}, 1/{a} = {inverse}", nim_product(a, b));
println!("sqrt({b}) = {}, trace = {}", nim_sqrt(b), nim_trace(a));
assert_eq!(nim_product(a, b), 1);
assert_eq!(nim_square(a), 3);
assert_eq!(nim_power(a, 3), 1);
assert_eq!(inverse, 3);
assert_eq!(nim_sqrt(b), 2);
assert_eq!(nim_trace(a), 0);
assert_eq!(nim_order(a), Ok(3));
```

## Inputs

All inputs and results are dimensionless.

| Input | Used by | Unit | Valid range | Outside the range |
|---|---|---|---|---|
| `a` | all seven functions | nimber | every `u64`; nonzero for `nim_inverse` and `nim_order` | zero gives `InvalidInput` named `a` |
| `b` | `nim_product` | nimber | every `u64` | not possible |
| `e` | `nim_power` | integer exponent | every `u64`; `e = 0` gives 1, also for `a = 0` | not possible |

`nim_trace` returns 0 or 1. `nim_order` returns a count: the smallest positive exponent giving 1.

## Handle the zero inverse error

Only `nim_inverse` and `nim_order` return `Result`.

```rust
use ricemath_cgt::{nim_inverse, nim_order, Error};
match nim_inverse(0) {
    Ok(value) => println!("inverse = {value}"),
    Err(error) => println!("{error}"),
}
assert!(matches!(
    nim_inverse(0),
    Err(Error::InvalidInput { name: "a", .. })
));
assert!(matches!(
    nim_order(0),
    Err(Error::InvalidInput { name: "a", .. })
));
```

`Error` is non-exhaustive, so a `match` on its variants needs a wildcard arm.

## Accuracy

Results are exact; the tests compare for equality. Rows from [the validation report](../validation-report.json):

| Function | Fixture rows | Error rows among them |
|---|---|---|
| `nim_product` | 248 | 0 |
| `nim_square` | 49 | 0 |
| `nim_power` | 90 | 0 |
| `nim_inverse` | 49 | 1 |
| `nim_sqrt` | 54 | 0 |
| `nim_trace` | 54 | 0 |
| `nim_order` | 54 | 1 |

The reference values come from Python integers. No independent combinatorial game library checked them. Speed is not measured.

## Pitfalls

- A nim product is not the ordinary integer product: `2 x 3` is 1.
- Add nimbers with `^`, not `+`.
- There is no `f32` or `f64` API. Keep nimbers as `u64`; do not pass them through floating point.
- The exponent of `nim_power` is an ordinary integer, not a nimber.

## Related

- Specifications: [nim.yaml](../../spec/nim.yaml) and [nimfield.yaml](../../spec/nimfield.yaml).
- [Find winning nim moves](nim-winning-moves.md).
- [Compute subtraction-game Grundy values](subtraction-game-grundy-values.md).
