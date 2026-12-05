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

Both full scans used cargo-mutants 27.1.0 offline with the requested
`--no-shuffle -j 4` arguments and `CARGO_BUILD_JOBS=2`. Each tested 77
mutants and exited 3. The first reported 60 caught, 15 unviable, one missed
and one timeout; the second reported 55 caught, 20 unviable, one missed
and one timeout. Both scans reported exactly the equivalent `u128_of`
mutation as `MISSED` and the division-by-one `copy_text` mutation as
`TIMEOUT`. Their automatic test limits were 35 and 76 seconds.

The focused test passed in 0.21 seconds. Workspace tests, doctests,
formatting and workspace Clippy with warnings denied passed in the gate.
The first gate attempt stopped during Go race-test compilation because its
temporary directory exceeded a disk quota. A retry used a checkout-local
`TMPDIR`; the environment's output-shortening `find` wrapper then corrupted
the Perl filename list. The final run also used a process-local shell
function calling `/usr/bin/find`, preserving every gate check.

The final run passed Rust, C, Go, Perl, WebAssembly, Python, MATLAB/Octave,
Excel, and XLL build/lint checks. Its XLL runtime harness could not start:
Wine's server attempted to create its directory under `/run/user/1000/wine`
on a read-only filesystem. The gate exited 1 without `GATE GREEN`; the
XLL runtime test remains unverified in this environment. No gate checks
were changed or skipped. Production source files are unchanged.
