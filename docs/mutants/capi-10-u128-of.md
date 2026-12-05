Previously not caught: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:516`, `u128_of` | `\|` to `^` | The shifted high `u64` occupies bits 64 through 127 and the widened low `u64` occupies bits 0 through 63, so their set bits never overlap and OR equals XOR for every input. |

No test can distinguish the equivalent mutant. Existing C tests cover both
halves and their boundaries; `highest_exponent_bit_matches_core_power` in
`capi/tests/mutants_10_u128_of.rs` additionally compares the top exponent bit
against the core result and checks the success code, kind, name, output bits
and cleared caller-owned detail.

## Timeout analysis

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:99`, `copy_text` | `-=` to `/=` | The original loop decreases `end` to a UTF-8 boundary in at most three decrements, but dividing by one leaves a nonboundary index unchanged and the mutant has no independent iteration limit. |

For example, a 30-byte ASCII prefix followed by a three-byte character in the
32-byte field starts at byte 31 inside that character. The original loop reaches
byte 30; the mutant remains at byte 31 forever. This is a mutation-induced
nontermination, not a defect in the production code. Production code is unchanged.

`error_text_truncates_three_and_four_byte_characters` exercises this path via
`fault_of(...).detail()`, checking both fixed text capacities and every trailing
zero byte, including the final terminator. Existing tests already exercise the
two-byte case and zero, short and exact-capacity buffers.

## Validation

Validation results will be recorded after both mutation scans and the gate finish.
