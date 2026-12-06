Previously not caught: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:516`, `u128_of` | `\|` to `^` | Converting the two `u64` inputs to `u128` and shifting the high half by 64 leaves its bits in positions 64–127 and the low half's bits in positions 0–63, so their intersection is zero and OR equals XOR for every input. |

No test can distinguish the equivalent mutation. The test
`mixed_half_products_match_core_and_clear_detail` in
`capi/tests/mutants_17_u128_of.rs` checks mixed halves through the exported
product function, including values around `2^64`, zero and `u128::MAX`.
Expected results come from the core crate; byte-based splitting avoids
repeating the join formula. It checks both output halves, exact success code,
kind, kind name, and every cleared error-detail field. It supplements the
existing boundary tests; it does not claim to kill the equivalent mutation.

## Timeout analysis

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:99`, `copy_text` | `-=` to `/=` | The original decreases `end` to a UTF-8 boundary within at most three iterations, but division by one leaves a nonboundary index unchanged and there is no independent iteration limit. |

For a two-byte output and input `é`, the initial `end` is 1, inside the
character. The original reaches 0; the mutant stays at 1 forever. The existing
unit test `copy_text_zero_short_and_exact_capacity` exercises this input.
The mutation therefore introduces an unbounded loop. Production code is
unchanged, and no defect in the original code was found.

## Validation

The first full offline scan with `cargo-mutants 27.1.0` tested 77 mutants:
60 caught, 15 unviable, one missed (the equivalent mutation above), and one
timeout (`copy_text` division by one). It returned status 3 after five minutes,
with an automatically selected 130-second test timeout. Two workers were used
to obey the repository CPU limit.

The new test passed in 0.00 seconds. Focused Clippy with warnings denied and
`cargo fmt --all --check` passed.

The second full scan produced the same counts and the same two findings,
returning status 3 after five minutes with a 141-second test timeout.

`cargo test --offline --locked --workspace -j 2` passed, including doctests.
The project gate passed all stages through XLL compilation and lint, including
Rust, C, Go, Perl, WebAssembly, Python, MATLAB/Octave and Excel checks.
It exited 1 at the final XLL Wine harness: Wine could not create
`/run/user/1000/wine/server-fc02-136f0109` on the read-only filesystem.
The gate's writable `XDG_RUNTIME_DIR`, an additional writable `TMPDIR`, and
the native Wine loader/server did not resolve the environment restriction.
The XLL runtime harness remains unverified, and the gate did not reach
`GATE GREEN`. No check was skipped or weakened. An exported shell function
used `/usr/bin/find` to preserve NUL-delimited paths instead of the installed
output-truncating wrapper; repository validation code was unchanged.
