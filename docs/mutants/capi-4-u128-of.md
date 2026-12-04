Previously uncaught: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:516`, `u128_of` | `\|` to `^` | Widening `hi: u64` and shifting it left 64 occupies only bits 64–127, while widening `lo: u64` occupies only bits 0–63, so their bitwise intersection is zero and OR equals XOR for all inputs. |

This proof includes zero, the half boundary and maximum values in either half.
All four exported 128-bit arithmetic functions receive identical core inputs
under this mutation, so no test can distinguish their return codes, output
bits or error details. No new test is added for the equivalent survivor.

| Timeout location | Mutation | Termination assessment |
|---|---|---|
| `capi/src/lib.rs:99`, `copy_text` | `end -= 1` to `end /= 1` | There is no iteration limit, and division by one preserves an offset inside a UTF-8 character, so the changed loop can run forever. |

For example, copying `"é"` into a two-byte buffer starts at `end = 1`, which
is not a character boundary; the mutation leaves that value unchanged.
The original loop decreases `end` until a boundary is reached, with at most
three decrements for valid UTF-8. Production code remains unchanged.

Existing observable checks:

- Given values at zero, the half boundary, the top bit and the maximum,
  when the C 128-bit arithmetic exports run, then output halves agree with
  the core crate: `capi/tests/mutants_1_green_graph.rs`,
  `u128_inputs_preserve_both_halves_through_c_exports`.
- Given zero, one-byte, short UTF-8 and exact-capacity buffers, when
  `copy_text` runs, then the copied bytes preserve UTF-8 and the final nul:
  `capi/src/lib.rs`, `tests::copy_text_zero_short_and_exact_capacity`.

Validation uses cargo-mutants 27.1.0 with the requested offline package,
file, ordering and output directory, using `-j 2` to observe the repository's
CPU limit. Mutation outcomes and the gate result are recorded below after
verification.

The inherited first full sweep tested 77 mutants: 60 caught, 15 unviable, one missed
and one timeout. Its only `MISSED` entry was the equivalent `u128_of`
operator above; its only `TIMEOUT` entry was `copy_text` above (122 seconds).
The unmutated baseline passed. Exit status 3 represents those mutation outcomes.
The focused truncation test passed in 0.00 seconds, and the focused C-export
boundary test passed in 0.42 seconds.

The inherited repeat sweep produced the same 77-mutant counts and the same two locations;
its timeout was 130 seconds and its unmutated baseline also passed.

Current-head verification: the focused UTF-8 test passed in 0.00 seconds
and the C-export boundary test passed in 0.44 seconds. The first offline
sweep tested 77 mutants in six minutes: 60 caught, 15 unviable, one missed
(the equivalent `u128_of` above) and one timeout (`copy_text` above,
213 seconds). The unmutated baseline passed; the sweep exited 3 because
of the documented survivor and timeout.
