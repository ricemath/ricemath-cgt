# Evaluate Hackenbush strings and trees

Compute exact Blue-Red Hackenbush string values with Berlekamp's rule and Green Hackenbush tree nimbers with the colon principle.
Values are dimensionless; edge counts and parent indices are integers.

## Evaluate a string and a tree in Rust

```rust
use ricemath_cgt::{Dyadic, Error, blue_red_string_value, green_tree_value};
let value = blue_red_string_value(&[true, false]).unwrap();
assert_eq!(Ok(value), Dyadic::new(1, 1));
assert_eq!(green_tree_value(&[0, 1]), Ok(2));
assert_eq!(green_tree_value(&[0, 0]), Ok(0));
assert_eq!(blue_red_string_value(&[]), Ok(Dyadic::ZERO));
assert_eq!(green_tree_value(&[]), Ok(0));
let error = green_tree_value(&[1]);
assert!(matches!(
    error,
    Err(Error::InvalidInput { name: "parent", .. })
));
println!("Blue-Red value: {value}");
```

## Inputs

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `blue: &[bool]` | edge colours, ground upward | `true` is Blue/Left; `false` is Red/Right; empty is valid | unrepresentable value gives `NoValue` |
| `parent: &[u32]` | vertex indices | at most 256 edges; vertex `i` has parent `parent[i - 1] < i`; ground is vertex zero | `InvalidInput` named `parent` |

## Handle limits

Both functions return `Result`. Blue-Red results must fit `Dyadic`: an `i64` numerator and an exponent at most 62 in lowest terms.
Green trees use the nim sum of each child's value plus one. The parent array describes a rooted tree, not a general graph.

## Accuracy

Results are exact. [The validation report](../validation-report.json) records 45 Blue-Red rows (2 errors) and 33 Green-tree rows (3 errors).
The [specification](../../spec/hackenbush.yaml) checks string prefixes by the simplicity rule and small trees by brute force over grounded edge sets.
No independent game library checked these results.

## Pitfalls

- List string edges from the ground upward; reversing them changes the game.
- Green nimbers combine with XOR, not ordinary addition.
- General Green graphs and the fusion principle are outside this release's scope.

## Related

[Finite-birthday surreal numbers](surreal-numbers.md); [nimber arithmetic](nimber-arithmetic.md); [guide index](index.md).
