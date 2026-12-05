Not caught before this row: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:516`, `u128_of` | `\|` to `^` | Converting `hi: u64` to `u128` and shifting left by 64 leaves its low 64 bits zero, while converting `lo: u64` leaves its high 64 bits zero, so the operands are disjoint and OR and XOR produce the same value for every input. |

The equivalent mutant cannot be killed by a test. The supporting tests in
`capi/tests/mutants_7_u128_of.rs` compare the exported C square for every input
bit and the exported C product at half boundaries and equal populated halves
with the core crate, including exact output halves and cleared error details.

## Timeout analysis

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:99`, `copy_text` | `end -= 1` to `end /= 1` | No limit stops the mutated loop when truncation splits a UTF-8 character, because division by one leaves `end` unchanged and the boundary condition remains false. |

For example, `copy_text` with a two-byte output buffer and text `é` starts
with `end = 1`, inside the two-byte character. The original loop decrements
to zero and terminates; the mutant repeats forever. The existing unit test
`tests::copy_text_zero_short_and_exact_capacity` exercises this exact case.
The original loop is bounded by its initial `end`, since each iteration
decrements it and zero is always a character boundary. No production code
change is needed or made in this row.

## Validation

Both full runs with cargo-mutants 27.1.0 tested 77 mutants each: 60 caught,
15 unviable, one missed (the equivalent `u128_of` mutation above), and one
timeout (the `copy_text` mutation above). The mutation runner reports a
nonzero exit status for these documented outcomes.

`cargo test --offline --locked --workspace -j 2` passed. The two new tests
passed in 0.12 seconds total in the focused run and 0.10 seconds total in
the workspace run. Focused clippy with `-D warnings` also passed.

The full gate was attempted. An environment `find` shim truncates its
null-delimited filenames, so the unchanged gate was rerun with an exported
`find` function calling `/usr/bin/find`. That run passed through Excel tests,
XLL cross compilation and XLL lint, but the Wine harness could not create
its server directory under read-only `/run/user/1001`. Setting
`XDG_RUNTIME_DIR` and `TMPDIR` inside `target/` did not resolve that failure.
The gate did not reach `GATE GREEN`; no protected file was changed to bypass
the check.
