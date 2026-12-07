Previously not caught: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:516`, `u128_of` | `\|` to `^` | `u128::from(hi) << 64` has bits only in positions 64–127 and `u128::from(lo)` has bits only in positions 0–63, so the two operands share no set bit and OR equals XOR for every input. |

No test can tell the mutant from the real code. The new tests in
`capi/tests/mutants_18_u128_of.rs` call the exported square, power, inverse
and product functions with values that have bits on both sides of `2^64` and
at `u128::MAX`. They compare both output halves with the core crate result
(the halves come from a byte split, not from the join formula) and check the
exact code, kind and kind name. They support the equivalence record; they do
not claim to kill the mutant.

## Timeout analysis

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:99`, `copy_text` | `-=` to `/=` | The `while !text.is_char_boundary(end)` loop has no counter limit: the real code ends because `end` decreases by one each pass and a UTF-8 boundary is at most three bytes back, but `end /= 1` keeps `end` unchanged, so a start inside a character loops with no limit. |

The existing unit test `copy_text_zero_short_and_exact_capacity` in the
`#[cfg(test)]` module of `capi/src/lib.rs` copies a multi-byte character into
a short buffer, so its start index is inside the character and the mutant
does not stop; the test harness reports it as TIMEOUT, which counts as a
detection. The changed line can make the loop run with no limit; the code is
not changed in this row. No fault in the real code was found.

## Validation

The offline `cargo-mutants 27.1.0` scan of `capi/src/lib.rs` (two jobs, to
obey the repository CPU limit) tested 77 mutants: 60 caught, 15 unviable,
1 missed (the equivalent mutant above) and 1 timeout (the `copy_text` mutant
above), with an automatic test timeout of 178 seconds. The three new tests
pass in about 1 second in total.
