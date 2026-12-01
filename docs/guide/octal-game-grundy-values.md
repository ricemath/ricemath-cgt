# Compute octal-game Grundy values and certified periods

Grundy values (Sprague-Grundy nim-values) of octal games such as Kayles (`0.77`) and Dawson's Kayles (`0.07`) are computed by `octal_grundy`, and `octal_period` reports a period that the Guy-Smith octal periodicity theorem proves from the computed values.
Heap sizes count tokens; Grundy values are dimensionless.

## Compute Kayles values and their period in Rust

```rust
use ricemath_cgt::{octal_grundy, octal_period};
let mut first = [0_u32; 4];
octal_grundy("0.77", &mut first).unwrap();
let mut out = [0_u32; 200];
let certificate = octal_period("0.77", &mut out).unwrap();
println!("Kayles G(0..4) = {first:?}");
println!("(start, period) = {certificate:?}");
assert_eq!(first, [0, 1, 2, 3]);
assert_eq!(certificate, Some((71, 12)));
```

## Read the octal code

The code is `0.d1d2...dt`. Digit `dj` says how a move may take `j` tokens from a heap of `n >= j`:
bit 1 allows it when it takes the whole heap, bit 2 when it leaves one heap, and bit 4 when it leaves two nonempty heaps.

## Inputs

| Input | Used by | Unit | Valid range | Outside the range |
|---|---|---|---|---|
| `code: &str` | both | move rules | `0.` then 1 to 32 octal digits, the last one not 0 | `InvalidInput` named `code` |
| `out: &mut [u32]` | both | indexed by heap size in tokens | any length; an empty buffer is valid | a short buffer can give `None` from `octal_period` |

`octal_period` fills `out`, then returns `Some((start, period))` for the smallest period, then the smallest start, with `2 * start + period + t <= out.len()`, where `t` is the number of digits.

## Handle a missing certificate and invalid codes

`None` means the computed prefix holds no certificate. It does not mean the game has no period: try a longer buffer.
`NoValue` reports a Grundy value of 8192 or more, or an arithmetic overflow.

```rust
use ricemath_cgt::{octal_period, Error};
let mut short = [0_u32; 20];
match octal_period("0.77", &mut short) {
    Ok(Some((start, period))) => println!("start {start}, period {period}"),
    Ok(None) => println!("no certificate in {} values", short.len()),
    Err(error) => println!("{error}"),
}
assert_eq!(octal_period("0.77", &mut short), Ok(None));
assert!(matches!(
    octal_period("0.70", &mut short),
    Err(Error::InvalidInput { name: "code", .. })
));
```

## Accuracy

Results are exact; the tests compare for equality. Rows from [the validation report](../validation-report.json):

| Function | Fixture rows | Error rows among them |
|---|---|---|
| `octal_grundy` | 55 | 6 |
| `octal_period` | 31 | 6 |

The [specification](../../spec/octal.yaml) describes a brute force mex check over multisets of heaps for `n < 24`, and a check that the period holds in a sequence three times as long.
No independent combinatorial game library checked the results.

## Pitfalls

- Pass the code as text with the `0.` prefix; `"77"` is invalid.
- A trailing zero digit is invalid.
- The cost grows as `n^2 t` for `n = out.len()` and `t` digits.
- Values are for one heap. Combine several heaps with XOR (`^`).
- There is no `f32` or `f64` API. The code is not a decimal number.

## Related

- Specification: [octal.yaml](../../spec/octal.yaml).
- [Compute subtraction-game Grundy values](subtraction-game-grundy-values.md).
- [Find winning nim moves](nim-winning-moves.md).
