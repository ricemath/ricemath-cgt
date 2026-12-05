Previously not caught: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:516`, `u128_of` | `\|` to `^` | The widened low half sets only bits 0 through 63 and the high half shifted by 64 sets only bits 64 through 127, so the operands are disjoint and OR equals XOR for every input. |

The test `square_matches_core_for_each_bit_and_boundary` in
`capi/tests/mutants_15_u128_of.rs` covers every input bit and the half
boundary against the core result.

## Timeout analysis

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:99`, `copy_text` | `-=` to `/=` | No limit: dividing by one leaves a non-boundary index unchanged, so the `while` loop never ends. |

For `copy_text(&mut [0; 2], "é")` the start index is 1, inside the character; the
original reaches 0, the mutant stays at 1. Mutation-induced only; production code is unchanged.
