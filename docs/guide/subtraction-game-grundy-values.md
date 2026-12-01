# Compute subtraction-game Grundy values and periods

Sprague-Grundy values (nim-values, Grundy numbers) of a subtraction game follow the mex recurrence `G(n) = mex { G(n - s) : s in set, s <= n }`; `subtraction_grundy` computes them and `subtraction_period` finds the preperiod and period of the sequence by Brent's cycle detection method.
A move takes `s` tokens from one heap, with `s` in the subtraction set. Grundy values are dimensionless; a value of 0 marks a P-position (the player to move loses).

## Compute Grundy values and the period in Rust

```rust
use ricemath_cgt::{subtraction_grundy, subtraction_period};
let set = [1_u32, 2, 3];
let mut out = [0_u32; 8];
subtraction_grundy(&set, &mut out).unwrap();
let (preperiod, period) = subtraction_period(&set).unwrap();
println!("G(0..8) = {out:?}");
println!("preperiod = {preperiod}, period = {period}");
assert_eq!(out, [0, 1, 2, 3, 0, 1, 2, 3]);
assert_eq!((preperiod, period), (0, 4));
```

## Inputs

| Input | Used by | Unit | Valid range | Outside the range |
|---|---|---|---|---|
| `set: &[u32]` | both | tokens taken per move | not empty, strictly increasing, each in `1..=64` | `InvalidInput` named `set` |
| `out: &mut [u32]` | `subtraction_grundy` | indexed by heap size in tokens | any length; the length selects the heap sizes `0..len` | an empty buffer is valid |

`subtraction_period` returns `(mu, lambda)` in heap sizes: the smallest period `lambda >= 1`, then the smallest start `mu`, with `G(n + lambda) = G(n)` for every `n >= mu`.

## Handle invalid sets and long searches

`InvalidInput` reports a bad set. `NoValue` reports a period search that exceeds `2^24` steps without a cycle.

```rust
use ricemath_cgt::{subtraction_period, Error};
match subtraction_period(&[2, 1]) {
    Ok((mu, lambda)) => println!("preperiod {mu}, period {lambda}"),
    Err(error) => println!("{error}"),
}
for set in [&[][..], &[2, 1], &[0], &[65]] {
    assert!(matches!(
        subtraction_period(set),
        Err(Error::InvalidInput { name: "set", .. })
    ));
}
```

## Accuracy

Results are exact; the tests compare for equality. Rows from [the validation report](../validation-report.json):

| Function | Fixture rows | Error rows among them |
|---|---|---|
| `subtraction_grundy` | 34 | 5 |
| `subtraction_period` | 33 | 5 |

The [specification](../../spec/subtraction.yaml) describes a separate check without mex (brute force P-positions with an added nim heap) and Floyd's cycle method for the period.
No independent combinatorial game library checked the results.

## Pitfalls

- Write the set in increasing order without repeats. The crate does not sort it.
- `out[n]` belongs to a heap of `n` tokens, so a buffer of length 8 ends at heap size 7.
- Values are for one heap. For a sum of heaps, combine their Grundy values with XOR (`^`).
- The period is measured in heap sizes, not in moves.
- There is no `f32` or `f64` API. Use integer token counts.

## Related

- Specification: [subtraction.yaml](../../spec/subtraction.yaml).
- [Compute octal-game Grundy values](octal-game-grundy-values.md).
- [Find winning nim moves](nim-winning-moves.md).
