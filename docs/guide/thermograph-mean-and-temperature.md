# Construct thermographs from game options

Compute a game's exact thermograph mast (mean), temperature and walls using the scaffold construction for short games built from numbers.
Values and temperatures are dimensionless game quantities, not physical temperatures.

## Build a switch and read its walls in Rust

```rust
use ricemath_cgt::{Dyadic, Error, thermograph, thermograph_of_number};
let left = thermograph_of_number(Dyadic::ONE).unwrap();
let right = thermograph_of_number(Dyadic::from_int(-1)).unwrap();
let game = thermograph(&[left], &[right]).unwrap();
assert_eq!(game.mast(), Dyadic::ZERO);
assert_eq!(game.temperature(), Dyadic::ONE);
assert_eq!(left.temperature(), Dyadic::from_int(-1));
for wall in [game.left_wall(), game.right_wall()] {
    assert_eq!(wall.last(), Some(&[game.temperature(), game.mast()]));
}
let error = thermograph(&[], &[right]);
assert!(matches!(
    error,
    Err(Error::InvalidInput { name: "left", .. })
));
println!(
    "mean = {}, temperature = {}",
    game.mast(),
    game.temperature()
);
```

## Inputs

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `x: Dyadic` | number value | `i64` numerator, exponent at most 62 | unrepresentable intermediate coordinates give `NoValue` |
| `left, right: &[Thermograph]` | option thermographs | both nonempty | `InvalidInput` named `left`, then `right` |

## Read temperatures and plot walls

Conway's thermograph construction uses the maximum of right option walls minus temperature for the left scaffold, and the minimum of left option walls plus temperature for the right scaffold.
The walls meet at the temperature; above it both stay at the mast.
Wall slices contain `[temperature, value]` points from `t = -1` to the meeting, including changes of slope. Interpolate linearly between points.
A number `m / 2^k` in lowest terms has temperature `-1/2^k`; integers have temperature `-1`.

## Handle unsupported forms and limits

`NoValue` reports overflow, a wall exceeding 32 points, or exhaustion of the internal 1024-entry time buffer.
A hidden-number form whose left scaffold is below its right scaffold at `t = -1`, such as `{-5 | 5}`, also gives `NoValue`.
Use `thermograph_of_number` for the known number instead. This API does not simplify arbitrary game forms.

## Accuracy

Results are exact. [The validation report](../validation-report.json) records 16 number rows and 30 option-construction rows (5 errors).
The [specification](../../spec/thermograph.yaml) checks breakpoints against pointwise wall evaluation and algebraic properties.
These routes validate the scaffold definition. No independent game engine checked the cooling definition; see [PLAN.md](../../PLAN.md).

## Pitfalls

- Negative number temperatures are valid; do not clamp them to zero.
- Wall coordinates need not be equally spaced, and the two walls can have different breakpoints.
- General short-game canonical forms and sums are outside this release's scope.

## Related

[Finite-birthday surreal numbers](surreal-numbers.md); [Hackenbush values](hackenbush-values.md); [guide index](index.md).
