# Find winning nim moves and test nim variants

To win at nim, take the nim sum (XOR, Grundy sum) of the heap sizes and cut a heap so that the sum becomes zero: `nim_winning_move` does this, and two more functions test P-positions in misere nim (Bouton's rule) and Moore's Nim_k.
Heap sizes count tokens. A P-position is a losing position for the player to move.

## Find the winning move and test variants in Rust

```rust
use ricemath_cgt::{Error, misere_nim_is_p_position};
use ricemath_cgt::{moore_nim_is_p_position, nim_winning_move};
let winning_move = nim_winning_move(&[3, 4, 5]);
println!("normal play move (index, tokens left): {winning_move:?}");
assert_eq!(winning_move, Some((0, 1)));
assert_eq!(nim_winning_move(&[1, 2, 3]), None);
let misere = misere_nim_is_p_position(&[1, 1, 1]);
let moore = moore_nim_is_p_position(&[1, 1, 1], 2).unwrap();
println!("misere P: {misere}, Nim_2 P: {moore}");
assert!(misere && moore);
let error = moore_nim_is_p_position(&[1], 0);
assert!(matches!(error, Err(Error::InvalidInput { name: "k", .. })));
```

The move `(0, 1)` means: reduce the heap at index 0 (3 tokens) until 1 token is left.

## Inputs

| Input | Used by | Unit | Valid range | Outside the range |
|---|---|---|---|---|
| `heaps: &[u64]` | all three functions | tokens per heap | any list, empty and zero-sized heaps included | not possible |
| `k: u32` | `moore_nim_is_p_position` | heap count | `k >= 1` | zero gives `InvalidInput` named `k` |

- Normal play (taking the last token wins): P exactly when the nim sum is 0. The move cuts the first heap `h` with `h ^ s < h` to `h ^ s`, where `s` is the nim sum.
- Misere play (taking the last token loses), Bouton: if all heaps are at most 1, P exactly when the number of 1-heaps is odd; otherwise P exactly when the nim sum is 0.
- Moore's Nim_k: P exactly when each binary column sum is divisible by `k + 1`. Nim_1 is nim.

## Handle no move and invalid k

`None` from `nim_winning_move` is an ordinary result, not an error: there is no winning move.
For `k = 0`, correct the input; the Moore test returns `InvalidInput`.

## Accuracy

Results are exact; the tests compare for equality. Fixture rows in [the validation report](../validation-report.json): `nim_winning_move` 41, `misere_nim_is_p_position` 41, `moore_nim_is_p_position` 134 (11 error rows).
The [specification](../../spec/nimpos.yaml) also lists brute force P/N labels of every position with at most 4 heaps and at most 16 tokens, in normal and misere play and for `k` = 1, 2, 3.
No independent combinatorial game library checked the results.

## Pitfalls

- The returned number is the tokens left in the heap, not the tokens to take.
- The index starts at 0. Only the first heap that works is returned, though others may work too.
- The misere and Moore tests return a flag, not a move. Do not apply the normal-play move to misere play.
- There is no `f32` or `f64` API. Count tokens in `u64`.

## Related

Specification [nimpos.yaml](../../spec/nimpos.yaml); [multiply and invert nimbers](nimber-arithmetic.md); [subtraction-game](subtraction-game-grundy-values.md) and [octal-game](octal-game-grundy-values.md) Grundy values.
