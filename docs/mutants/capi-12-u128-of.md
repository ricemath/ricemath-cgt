Previously not caught: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:516`, `u128_of` | `\|` to `^` | Widening the high `u64` and shifting it left by 64 occupies only bits 64 through 127, while widening the low `u64` occupies only bits 0 through 63, so OR and XOR agree for every input. |

No test can distinguish this equivalent mutant. The new
`exponent_carry_between_halves_matches_core_power` test in
`capi/tests/mutants_12_u128_of.rs` checks exponents immediately below, at and
above `2^64`, with a base using both halves, through the exported C function.
It compares both output halves with the core result and verifies the exact
success code, kind, kind name and all cleared detail fields.

## Timeout analysis

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:99`, `copy_text` | `-=` to `/=` | The original loop reaches a UTF-8 character boundary within three decrements, but division by one leaves a nonboundary index unchanged and the mutated loop has no independent iteration limit. |

For example, copying `é` into a two-byte buffer starts at index 1 inside the
character; the original reaches index 0 and the mutant stays at index 1 forever.
The existing `copy_text_zero_short_and_exact_capacity` test exercises this input.
This is mutation-induced nontermination; no production defect was found and
production code is unchanged.

## Validation

Both full scans used cargo-mutants 27.1.0 offline with `--no-shuffle`
and two workers instead of four to honor the repository CPU limit. Each tested
77 mutants: 60 caught, 15 unviable, one missed and one timeout (exit status 3).
The only `MISSED` entry was the equivalent OR-to-XOR mutation above; the only
`TIMEOUT` entry was division by one in `copy_text`. The automatic test limits
were 129 seconds and 210 seconds respectively.
The first gate passed Rust, C and Go checks, then stopped at Perl because the
environment's `find` wrapper returned truncated filenames. A second invocation,
after both scans, uses a process-local shell function calling `/usr/bin/find`
to preserve filenames; the gate itself is unchanged.

The second gate passed every stage through XLL lint, including Rust, C, Go,
Perl, WebAssembly, Python, MATLAB/Octave and Excel checks. The final XLL UDF
harness could not start: Wine could not create its server directory under
read-only `/run/user/1000`. The gate returned status 1 without `GATE GREEN`.
The XLL runtime harness remains unverified in this environment; no gate checks
were skipped or weakened.

`cargo test --offline --locked --workspace -j 2` passed, including doctests.
The new test took 0.39 seconds in its focused run and 0.50 seconds in the
workspace run. Formatting and focused Clippy with warnings denied passed.
