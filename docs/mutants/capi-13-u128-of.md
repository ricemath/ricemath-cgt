Previously not caught: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:516`, `u128_of` | `\|` to `^` | The widened and shifted high half occupies bits 64 through 127 and the widened low half occupies bits 0 through 63, so the operands never overlap and OR equals XOR for every pair of `u64` inputs. |

No failing test can be written for this equivalent mutant. The new
`square_byte_patterns_and_half_boundaries_match_core` test in
`capi/tests/mutants_13_u128_of.rs` checks zero, values immediately below, at
and above `2^64`, alternating byte patterns, distinct byte lanes and the
full-width maximum through `rm_cgt_nim_square_128`. It compares both output
halves against the core result and checks the exact success code, kind,
kind name and every cleared error-detail field. These are computed test
expectations, not fixture values.

## Timeout analysis

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:99`, `copy_text` | `-=` to `/=` | The original loop reaches a UTF-8 character boundary within at most three decrements, while division by one leaves a nonboundary index unchanged and the mutant has no independent iteration limit. |

For `copy_text(&mut [0; 2], "é")`, the initial index is 1, inside the two-byte
character: the original reaches index 0, whereas the mutant remains at 1
forever. The existing `copy_text_zero_short_and_exact_capacity` unit test
covers this input. Production code is unchanged; this is mutation-induced
nontermination, not a defect found in the original implementation.

## Validation

Both full scans used cargo-mutants 27.1.0 offline with `--no-shuffle` and
two workers instead of four to honor the repository CPU limit. Each tested
77 mutants: 60 caught, 15 unviable, one missed and one timeout (exit status 3).
The only `MISSED` entry was the equivalent OR-to-XOR mutation above; the only
`TIMEOUT` entry was division by one in `copy_text`. The automatic test limits
were 39 seconds and 35 seconds respectively.

The focused test passed in 0.00 seconds, and focused Clippy passed with
warnings denied. The gate is invoked with a process-local shell function
calling `/usr/bin/find` so the environment's output-shortening wrapper does
not truncate filenames; no gate checks are changed or skipped.
