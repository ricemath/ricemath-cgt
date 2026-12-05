Previously not caught: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:516`, `u128_of` | `\|` to `^` | Widening a `u64` low half sets only bits 0 through 63 and widening then shifting the high half by 64 sets only bits 64 through 127, so the operands are disjoint and OR equals XOR for every input. |

No test can distinguish this equivalent mutant. The test
`product_preserves_each_input_bit_and_half_boundaries` in
`capi/tests/mutants_14_u128_of.rs` exercises each of the 128 input bits in
each product operand, zero, the values immediately below and above `2^64`,
and the full-width maximum. It compares both output halves to the core
result and checks the exact success code, kind, kind name, and every
cleared error-detail field. Expectations are computed, not fixture values.

## Timeout analysis

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:99`, `copy_text` | `-=` to `/=` | The original index decreases to a UTF-8 character boundary within at most three steps, but division by one leaves a nonboundary index unchanged and the mutant has no independent iteration limit. |

For `copy_text(&mut [0; 2], "é")`, the initial index is 1, inside the
character: the original reaches 0, while the mutant stays at 1 forever.
The existing `copy_text_zero_short_and_exact_capacity` unit test already
covers this case. This is mutation-induced nontermination; no defect in
the original implementation was found. Production code is unchanged.

## Validation

Validation results will be recorded after both mutation scans and the gate.
