Previously not caught: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:516`, `u128_of` | `\|` to `^` | `u128::from(hi) << 64` has only upper-half bits and `u128::from(lo)` has only lower-half bits, so their intersection is zero and OR equals XOR for every pair of `u64` inputs. |

The equivalent mutation cannot be killed by a test. In
`capi/tests/mutants_8_u128_of.rs`,
`half_boundaries_match_core_through_exported_product` checks the exported
product against the core at zero, the largest lower half, the first upper-half
bit and the largest 128-bit input; it also passes with XOR.

## Timeout analysis

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:99`, `copy_text` | `-=` to `/=` | The original loop decreases `end` until a UTF-8 boundary (at most three decrements for a valid string), but division by one leaves a nonboundary index unchanged, so the mutated loop has no iteration limit and can run forever. |

For example, copying a string of repeated two-byte characters into the 32-byte
field starts at byte 31, inside a character. The original loop reaches byte 30;
the mutated loop stays at byte 31. No production code is changed by this row.

## Validation

The initial full scan with `cargo-mutants 27.1.0` tested 77 mutations:
60 caught, 15 unviable, one missed (`u128_of`, OR to XOR) and one timeout
(`copy_text`, subtraction assignment to division assignment).
The scan uses `-j 2` to follow the repository's CPU limit.

The second full scan, including the new boundary test, produced the same totals:
77 tested, 60 caught, 15 unviable, one missed and one timeout. Its only `MISSED`
entry was the equivalent OR-to-XOR mutation above; its only `TIMEOUT` entry was
the unbounded division-assignment loop above. Both scans returned status 3
because of those reported outcomes.

The focused test, workspace tests, formatting and Clippy passed; the new test
finished in 0.00 seconds. The full project gate passed through XLL build and
lint checks, but the final Wine harness could not start: Wine tried to create
server state under read-only `/run/user/1000`, despite the gate's writable
`XDG_RUNTIME_DIR`. Therefore this environment did not produce `GATE GREEN`.
The gate was run with system `find` selected through an exported shell function
because the environment's output wrapper corrupts NUL-separated file lists.
