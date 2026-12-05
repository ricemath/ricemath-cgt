Previously not caught: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:516`, `u128_of` | `\|` to `^` | The shifted `u64` high half occupies bits 64 through 127 and the widened `u64` low half occupies bits 0 through 63, so the operands have no common set bit and OR equals XOR for every input. |

No test can distinguish this equivalent mutant. Existing tests in
`capi/tests/mutants_7_u128_of.rs` and `capi/tests/mutants_8_u128_of.rs`
exercise the exported functions against core results, including half boundaries;
this row adds no redundant test and changes no production code.

## Timeout analysis

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:99`, `copy_text` | `-=` to `/=` | The original loop decreases `end` to a UTF-8 boundary in at most three decrements, while dividing by one leaves a nonboundary index unchanged and gives the mutated loop no terminating bound. |

For example, a string of sixteen repeated two-byte characters copied to the
32-byte field starts with `end = 31`, inside the last character. The original
loop reaches byte 30; the mutated loop stays at byte 31 forever. The loop has
no independent iteration limit. This is a defect introduced by the mutation,
not a defect in the production code; production code is unchanged.

## Validation

The first full scan with `cargo-mutants 27.1.0` tested 77 mutants:
60 caught, 15 unviable, one missed and one timeout. The only `MISSED` entry
was the equivalent `u128_of` OR-to-XOR mutant above. The only `TIMEOUT`
entry was the unbounded `copy_text` division-assignment mutant above; the
scan automatically selected a 70-second test timeout and returned status 3.
All 30 existing C API tests passed, including boundary and threaded replay tests.

The second full scan produced the same totals and the same two reported
locations, with a 63-second automatic timeout. It also returned status 3.

`cargo test --offline --locked --workspace -j 2` passed. No new tests
were added, because the only survivor is equivalent.

The first gate attempt stopped when the environment wrapper for `find`
shortened a filename list used by the Perl checks. The second attempt used
a process-local shell function calling `/usr/bin/find`, without changing
repository tooling. It passed the Rust, C, Go, Perl, WebAssembly, Python,
MATLAB/Octave and Excel checks, plus the XLL cross build and lint checks.
The final XLL UDF harness could not run: Wine tried to create server state
under read-only `/run/user/1001`. The gate returned status 1 and did not
reach `GATE GREEN`; the Wine harness remains unverified in this environment.
