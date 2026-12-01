# Find Wythoff P-positions and winning moves

Find losing two-heap positions and winning moves in Wythoff's game using complementary Beatty sequences and exact integer square roots.
Heap sizes count tokens; a P-position loses for the player to move under normal play.

## Find a reachable P-position in Rust

```rust
use ricemath_cgt::{Error, is_wythoff_p_position, wythoff_pair, wythoff_winning_move};
let pair = wythoff_pair(1).unwrap();
assert_eq!(pair, (1, 2));
assert!(is_wythoff_p_position(pair.0, pair.1));
assert!(is_wythoff_p_position(pair.1, pair.0));
assert_eq!(wythoff_winning_move(pair.0, pair.1), None);
assert_eq!(wythoff_winning_move(2, 2), Some((2, 1)));
assert_eq!(wythoff_pair(0), Ok((0, 0)));
assert!(matches!(wythoff_pair(u64::MAX), Err(Error::NoValue { .. })));
println!("Wythoff pair: {pair:?}");
```

## Inputs

| Input | Unit | Valid range | Outside the result range |
|---|---|---|---|
| `k: u64` | P-position pair index | every `u64` | `wythoff_pair` returns `NoValue` if the pair exceeds `u64` |
| `a, b: u64` | tokens in each heap | every `u64`, in either order | position test and move search are infallible |

## Interpret the move

A legal move removes tokens from one heap or the same positive number from both heaps.
`wythoff_winning_move` returns the new heap sizes in the original heap order.
It selects the reachable P-position with the most tokens left, then the larger first heap.
`None` means the input is already a P-position, including the empty position.

## Accuracy

Results are exact. [The validation report](../validation-report.json) records 32 pair rows (3 errors), 206 position-test rows and 206 move rows.
The [specification](../../spec/wythoff.yaml) uses integer square roots, a brute force table below 48, and 29 mpmath pair checks at 60 digits.
The mpmath checks compare integer outputs for equality; they do not give a floating point API.

## Pitfalls

- Ordinary nim XOR does not decide Wythoff positions: equal removals from both heaps are also legal.
- Do not round a floating point golden ratio to generate large pairs. Use `wythoff_pair`.
- A returned tuple contains remaining tokens, not tokens to remove.

## Related

[Normal and misere nim moves](nim-winning-moves.md); [guide index](index.md).
