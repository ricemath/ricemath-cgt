# Work with finite-birthday surreal numbers

Conway's surreal numbers with a finite birthday are the dyadic rationals `m / 2^k`; this crate computes their birthday, sign expansion, canonical left and right options and the simplest number between two bounds, exactly.
Values are dimensionless `Dyadic` numbers; birthdays count days.

## Compute birthday, sign expansion and simplest number in Rust

```rust
use ricemath_cgt::{Dyadic, Error, birthday, canonical_options};
use ricemath_cgt::{from_sign_expansion, sign_expansion, simplest_between};
let x = Dyadic::new(3, 2).unwrap();
let mut buffer = [0_i8; 8];
let length = sign_expansion(x, &mut buffer).unwrap();
let signs = &buffer[..length];
let (left, right) = canonical_options(x);
println!("x = {x}, birthday = {}, signs = {signs:?}", birthday(x));
println!("options: {left:?}, {right:?}");
assert_eq!((birthday(x), from_sign_expansion(signs)), (3, Ok(x)));
assert_eq!(signs, [1, -1, 1]);
assert_eq!((left, right), (Dyadic::new(1, 1).ok(), Some(Dyadic::ONE)));
let reversed = simplest_between(Some(x), left);
assert!(matches!(
    reversed,
    Err(Error::InvalidInput { name: "hi", .. })
));
let simplest = simplest_between(left, Some(x)).unwrap();
println!("simplest between 1/2 and {x}: {simplest}");
assert_eq!(Ok(simplest), Dyadic::new(5, 3));
let error = from_sign_expansion(&[0]);
assert!(matches!(
    error,
    Err(Error::InvalidInput { name: "signs", .. })
));
```

## Inputs

| Input (dimensionless) | Used by | Valid range | Outside the range |
|---|---|---|---|
| `x: Dyadic` | `birthday`, `sign_expansion`, `canonical_options` | `m / 2^k`, `m` an `i64`, `k <= 62` | `Dyadic::new` returns `InvalidInput` named `exp` |
| `lo`, `hi: Option<Dyadic>` | `simplest_between` | `lo < hi`; `None` means no bound; both are strict | `lo >= hi` gives `InvalidInput` named `hi` |
| `out: &mut [i8]` | `sign_expansion` | at least `birthday(x)` entries | `InvalidInput` named `out`; nothing is written |
| `signs: &[i8]` | `from_sign_expansion` | each +1 or -1; the empty slice gives 0 | `InvalidInput` named `signs` |

## Handle errors

Match on the `Result` or use `?`.
`NoValue` reports a result that does not fit `Dyadic`, from `simplest_between` or `from_sign_expansion`.

## Accuracy

Results are exact; the tests compare for equality. Fixture rows in [the validation report](../validation-report.json): `birthday` 68, `simplest_between` 88 (5 error rows), `sign_expansion` 130 (65), `from_sign_expansion` 72 (3), `canonical_options` 68.
The [specification](../../spec/surreal.yaml) describes a separate table of every number born by day 9. No independent combinatorial game library checked the results.

## Pitfalls

- Only dyadic rationals are supported: `1/3` is not a `Dyadic`.
- The second argument of `Dyadic::new` is the exponent `k`, not the denominator: `(3, 2)` is `3/4`.
- A large integer has a large birthday and needs an equally long sign buffer.
- There is no `f32` or `f64` conversion. Build values from integers or from text such as `"3/4"`.

## Related

Specifications [surreal.yaml](../../spec/surreal.yaml), [hackenbush.yaml](../../spec/hackenbush.yaml), [thermograph.yaml](../../spec/thermograph.yaml); [multiply and invert nimbers](nimber-arithmetic.md).
