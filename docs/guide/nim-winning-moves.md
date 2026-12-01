# Find winning nim moves and test nim variants

To find a winning move in the game of nim, take the nim sum (XOR, Grundy sum) of the heap sizes and cut a heap so that the sum becomes zero: `nim_winning_move` does this, and two more functions test P-positions in misere nim (Bouton's rule) and Moore's Nim_k.
Heap sizes count tokens. A P-position is a losing position for the player to move.

## Find the winning move and test variants in Rust

```rust
use ricemath_cgt::{misere_nim_is_p_position, moore_nim_is_p_position};
use ricemath_cgt::nim_winning_move;
let heaps = [3_u64, 4, 5];
let winning_move = nim_winning_move(&heaps);
println!("normal play move (index, tokens left): {winning_move:?}");
assert_eq!(winning_move, Some((0, 1)));
let misere = misere_nim_is_p_position(&[1, 1, 1]);
let moore = moore_nim_is_p_position(&[1, 1, 1], 2).unwrap();
println!("misere P: {misere}, Nim_2 P: {moore}");
assert!(misere);
assert!(moore);
```

The move `(0, 1)` means: reduce the heap at index 0 (3 tokens) until 1 token is left.

## Inputs

| Input | Used by | Unit | Valid range | Outside the range |
|---|---|---|---|---|
| `heaps: &[u64]` | all three functions | tokens per heap | any list, empty and zero-sized heaps included | not possible |
| `k: u32` | `moore_nim_is_p_position` | heap count | `k >= 1` | zero gives `InvalidInput` named `k` |

The rules:

- Normal play (taking the last token wins): P exactly when the nim sum is 0. The move cuts the first heap `h` with `h ^ s < h` to `h ^ s`, where `s` is the nim sum.
- Misere play (taking the last token loses), Bouton: if all heaps are at most 1, P exactly when the number of 1-heaps is odd; otherwise P exactly when the nim sum is 0.
- Moore's Nim_k: P exactly when each binary column sum is divisible by `k + 1`. Nim_1 is nim.

## Handle no move and invalid k

`None` from `nim_winning_move` is an ordinary result: there is no winning move. It is not an error.

```rust
use ricemath_cgt::{moore_nim_is_p_position, nim_winning_move, Error};
match nim_winning_move(&[1, 2, 3]) {
    Some((index, left)) => println!("cut heap {index} to {left}"),
    None => println!("no winning move"),
}
assert_eq!(nim_winning_move(&[1, 2, 3]), None);
assert!(matches!(
    moore_nim_is_p_position(&[1], 0),
    Err(Error::InvalidInput { name: "k", .. })
));
```

## Accuracy

Results are exact; the tests compare for equality. Rows from [the validation report](../validation-report.json):

| Function | Fixture rows | Error rows among them |
|---|---|---|
| `nim_winning_move` | 41 | 0 |
| `misere_nim_is_p_position` | 41 | 0 |
| `moore_nim_is_p_position` | 134 | 11 |

The [specification](../../spec/nimpos.yaml) also lists brute force P/N labels of every position with at most 4 heaps and at most 16 tokens, in normal and misere play and for `k` = 1, 2, 3.
No independent combinatorial game library checked the results.

## Pitfalls

- The returned number is the tokens left in the heap, not the tokens to take.
- The index starts at 0. Only the first heap that works is returned, though others may work too.
- `misere_nim_is_p_position` and `moore_nim_is_p_position` return a flag, not a move.
- Do not apply the normal-play move to misere play.
- There is no `f32` or `f64` API. Count tokens in `u64`.

## Related

- Specification: [nimpos.yaml](../../spec/nimpos.yaml).
- [Multiply and invert nimbers](nimber-arithmetic.md).
- [Compute subtraction-game Grundy values](subtraction-game-grundy-values.md).
- [Compute octal-game Grundy values](octal-game-grundy-values.md).
