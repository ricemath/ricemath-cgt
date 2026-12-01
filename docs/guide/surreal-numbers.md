# Work with finite-birthday surreal numbers

Conway's surreal numbers with a finite birthday are the dyadic rationals `m / 2^k`; this crate computes their birthday, sign expansion, canonical left and right options and the simplest number between two bounds, exactly.
Values are dimensionless `Dyadic` numbers; birthdays count days.

## Compute birthday, sign expansion and simplest number in Rust

```rust
use ricemath_cgt::{birthday, canonical_options, from_sign_expansion};
use ricemath_cgt::{sign_expansion, simplest_between, Dyadic};
let x = Dyadic::new(3, 2).unwrap();
let mut buffer = [0_i8; 8];
let length = sign_expansion(x, &mut buffer).unwrap();
let signs = &buffer[..length];
let (left, right) = canonical_options(x);
println!("x = {x}, birthday = {}, signs = {signs:?}", birthday(x));
println!("options: {left:?}, {right:?}");
assert_eq!(birthday(x), 3);
assert_eq!(signs, [1, -1, 1]);
assert_eq!(from_sign_expansion(signs), Ok(x));
assert_eq!((left, right), (Dyadic::new(1, 1).ok(), Some(Dyadic::ONE)));
let lo = Dyadic::new(5, 4).unwrap();
let hi = Dyadic::new(1, 1).unwrap();
let simplest = simplest_between(Some(lo), Some(hi)).unwrap();
println!("simplest between {lo} and {hi}: {simplest}");
assert_eq!(Ok(simplest), Dyadic::new(3, 3));
```

## Inputs

| Input | Used by | Unit | Valid range | Outside the range |
|---|---|---|---|---|
| `x: Dyadic` | `birthday`, `sign_expansion`, `canonical_options` | dimensionless | `m / 2^k`, `m` an `i64`, `k <= 62` | `Dyadic::new` returns `InvalidInput` named `exp` |
| `lo`, `hi: Option<Dyadic>` | `simplest_between` | dimensionless | `lo < hi`; `None` means no bound; both bounds are strict | `lo >= hi` gives `InvalidInput` named `hi` |
| `out: &mut [i8]` | `sign_expansion` | signs | at least `birthday(x)` entries | `InvalidInput` named `out`; nothing is written |
| `signs: &[i8]` | `from_sign_expansion` | signs | each +1 or -1; the empty slice gives 0 | `InvalidInput` named `signs` |

## Handle errors

`NoValue` reports a result that does not fit `Dyadic`, from `simplest_between` or `from_sign_expansion`.

```rust
use ricemath_cgt::{from_sign_expansion, simplest_between, Dyadic, Error};
match simplest_between(Some(Dyadic::ONE), Some(Dyadic::ZERO)) {
    Ok(value) => println!("{value}"),
    Err(error) => println!("{error}"),
}
assert!(matches!(
    simplest_between(Some(Dyadic::ONE), Some(Dyadic::ZERO)),
    Err(Error::InvalidInput { name: "hi", .. })
));
assert!(matches!(
    from_sign_expansion(&[0]),
    Err(Error::InvalidInput { name: "signs", .. })
));
```

## Accuracy

Results are exact; the tests compare for equality. Rows from [the validation report](../validation-report.json):

| Function | Fixture rows | Error rows among them |
|---|---|---|
| `birthday` | 68 | 0 |
| `simplest_between` | 88 | 5 |
| `sign_expansion` | 130 | 65 |
| `from_sign_expansion` | 72 | 3 |
| `canonical_options` | 68 | 0 |

The [specification](../../spec/surreal.yaml) describes a separate table of every number born by day 9. No independent combinatorial game library checked the results.

## Pitfalls

- Only dyadic rationals are supported: `1/3` is not a `Dyadic`.
- The second argument of `Dyadic::new` is the exponent `k`, not the denominator: `(3, 2)` is `3/4`.
- A large integer has a large birthday and needs an equally long sign buffer.
- There is no `f32` or `f64` conversion. Build values from integers or from text such as `"3/4"`.

## Related

- Specifications: [surreal.yaml](../../spec/surreal.yaml); game values of [Hackenbush](../../spec/hackenbush.yaml) and [thermographs](../../spec/thermograph.yaml).
- [Multiply and invert nimbers](nimber-arithmetic.md).
