Previously not caught: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:516`, `u128_of` | `\|` to `^` | Widening each `u64` to `u128` and shifting only the high half by 64 places its bits in positions 64–127 while the low half occupies positions 0–63, so the operands have no common set bits and OR equals XOR for every input. |

No test can distinguish this equivalent mutant. The test
`mixed_halves_and_boundaries_square_like_core` in
`capi/tests/mutants_16_u128_of.rs` checks zero, full halves, matching and
complementary patterns, and the bits on either side of the half boundary
through the exported square function. It compares every output bit with the
core result and checks the exact success code, kind, kind name, and cleared
error detail. Its byte-based input reconstruction does not repeat `u128_of`.

## Timeout analysis

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:99`, `copy_text` | `-=` to `/=` | The original loop decreases the index to a UTF-8 boundary within at most three iterations, while the mutant divides by one and leaves a nonboundary index unchanged with no independent loop limit. |

For example, a two-byte buffer and the string `é` start at byte index 1,
inside the character. The original reaches index 0 and writes a terminated
empty string; the mutant stays at index 1 forever. Existing tests already
exercise this case. This is a mutation-induced unbounded loop. Production
code is unchanged; no production defect was found.

## Validation

Validation results will be recorded after the scans and gate complete.
The scans use two workers to obey the repository CPU limit.
