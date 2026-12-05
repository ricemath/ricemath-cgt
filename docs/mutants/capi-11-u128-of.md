Previously not caught: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:516`, `u128_of` | `\|` to `^` | The widened high `u64` shifted left by 64 occupies only bits 64 through 127, while the widened low `u64` occupies only bits 0 through 63, so OR and XOR agree for every input. |

No test can kill this equivalent mutant. The new test
`every_input_bit_and_full_width_boundaries_match_core_product` in
`capi/tests/mutants_11_u128_of.rs` checks every input bit in both operand
positions, zero and the full-width maximum through the exported product.
It compares both output halves with the core result and checks the exact
success code, kind, kind name and every cleared detail field.

## Timeout analysis

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:99`, `copy_text` | `-=` to `/=` | The original loop reaches a UTF-8 boundary within three decrements, but division by one leaves a nonboundary index unchanged and the mutated loop has no independent iteration limit. |

For example, copying `é` into a two-byte buffer starts at byte 1 inside
the character; the original reaches byte 0, whereas the mutant stays at byte 1.
The existing `copy_text_zero_short_and_exact_capacity` test already exercises
this input. This is a mutation-induced infinite loop, not a production defect.
Production code is unchanged.

## Validation

Both full scans used `cargo-mutants 27.1.0`, offline, with `--no-shuffle`
and two workers instead of four to obey the repository CPU limit. Each tested
77 mutants: 60 caught, 15 unviable, one missed and one timeout. The only
`MISSED` entry was the equivalent OR-to-XOR mutant above; the only `TIMEOUT`
entry was division by one in `copy_text`. The automatic timeout was 112 seconds
in the first scan and 241 seconds in the second. Both returned status 3.

`cargo test --offline --locked --workspace -j 2` passed, including doctests.
The new test took 0.30 seconds in its focused run and 0.17 seconds in the
workspace run. Focused Clippy passed with warnings denied.

The first gate run passed Rust, C and Go checks, then stopped at Perl because
the environment's `find` wrapper truncated filenames. The second invocation
uses an exported shell function calling `/usr/bin/find` to preserve complete
filename lists, with no gate or production code changes.

The second gate run passed all checks through XLL lint, including Rust, C,
Go, Perl, WebAssembly, Python, MATLAB/Octave and Excel checks. The final XLL
UDF harness could not start: Wine failed to create its server directory under
read-only `/run/user/1000`, despite the gate setting a writable runtime
directory in `target/xll/runtime`. The gate returned status 1 and did not print
`GATE GREEN`. A direct native Wine retry could not run because the native
binary was absent at `/usr/lib/wine/wine64`. The XLL runtime harness remains
unverified in this environment; no checks were skipped or weakened.
