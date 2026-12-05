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

Both full scans used `cargo-mutants 27.1.0`, offline, with `--no-shuffle`
and two workers to obey the repository CPU limit. Each tested 77 mutants:
60 caught, 15 unviable, one missed and one timeout. The only `MISSED` entry
was the equivalent OR-to-XOR mutation above; the only `TIMEOUT` entry was
division by one in `copy_text`. Both scans selected a 143-second test timeout
and returned status 3; the first took six minutes and the second five minutes.

`cargo test --offline --locked --workspace -j 2` passed, including doctests.
The new test passed in 0.01 seconds in the focused run and below the displayed
0.01-second resolution in the workspace run. Focused Clippy passed with
warnings denied. Production sources were not edited.

The first gate run passed Rust, C and Go checks, then stopped in the Perl
checks because the environment's `find` wrapper returned a truncated filename.
A retry uses an exported shell function calling `/usr/bin/find` with the
original arguments; no gate check or repository source is changed.
The retry passed all checks through XLL compilation and lint, including Perl,
WebAssembly, Python, MATLAB/Octave and Excel tests. The final XLL UDF harness
could not start because Wine could not create its server directory under
read-only `/run/user/1000`. The retry exited 1 without `GATE GREEN`.
The XLL runtime harness remains unverified in this environment; no check was
skipped or weakened.
