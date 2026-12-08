Previously not caught: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:516`, `u128_of` | `\|` to `^` | `u128::from(hi) << 64` has set bits only in positions 64–127 and `u128::from(lo)` has set bits only in positions 0–63, so the operands share no set bit and OR equals XOR for every input. |

No test can tell the mutant from the real code. The new tests in
`capi/tests/mutants_19_u128_of.rs` call the exported product with one factor
that has bits only in the low half and one that has bits only in the high
half (both orders), and the exported inverse with two zero halves (the error
path). They compare the output halves with the core crate result (the
expected halves come from a byte split, not from the join formula) and check
the exact code, kind and kind name. They support the equivalence record; they
do not claim to kill the mutant.

## Timeout analysis

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:99`, `copy_text` | `-=` to `/=` | The `while !text.is_char_boundary(end)` loop has no counter limit: the real code ends because `end` decreases by one each pass and a UTF-8 boundary is at most three bytes back, but `end /= 1` keeps `end` unchanged, so a start inside a character loops with no limit. |

The existing unit test `copy_text_zero_short_and_exact_capacity` in the
`#[cfg(test)]` module of `capi/src/lib.rs` copies a multi-byte character into
a short buffer, so its start index is inside a character and the mutant does
not stop; the harness reports it as TIMEOUT, which counts as a detection. The
changed line can make the loop run with no limit; the code is not changed in
this row. No fault in the real code was found.
