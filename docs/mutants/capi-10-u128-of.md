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

Both full scans used `cargo-mutants 27.1.0`, offline, with `--no-shuffle`
and `-j 2` to honor the repository CPU limit instead of the packet's `-j 4`.
Each tested 77 mutants: 60 caught, 15 unviable, one missed and one timeout.
The only `MISSED` entry was the equivalent OR-to-XOR mutant above; the only
`TIMEOUT` entry was the division-assignment mutant above. The automatic test
timeouts were 134 seconds and 226 seconds respectively. Both scans returned
status 3, as expected for these reported outcomes.

`cargo test --offline --locked --workspace -j 2` passed, including all doctests.
The two new tests passed in 0.04 seconds total in the focused run and 0.07
seconds in the workspace run. Focused Clippy passed with warnings denied.

`tools/gate.sh` passed all stages through XLL lint, including Rust, C, Go,
Perl, WebAssembly, Python, MATLAB/Octave and Excel checks. It stopped at the
final XLL UDF harness: Wine could not create its server directory under
read-only `/run/user/1000`. The gate returned status 1 and did not reach
`GATE GREEN`; the XLL runtime harness remains unverified in this environment.

The gate used a process-local shell function calling `/usr/bin/find` to avoid
the environment wrapper's truncated filename lists. A writable build-tree
`XDG_RUNTIME_DIR` and a direct invocation of the native Wine binaries did not
resolve the Wine failure. No gate or production code was changed.
