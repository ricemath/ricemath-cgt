Mutants not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:516`, `u128_of`, column 28 | `\|` to `^` | Widening `hi: u64` and shifting left 64 occupies only bits 64 through 127, while widening `lo: u64` occupies only bits 0 through 63, so the operands have no common set bits and OR equals XOR for every input. |

This includes zero, either half's top bit and both halves at `u64::MAX`.
All four exported 128-bit arithmetic functions therefore receive identical
core inputs under this mutation; their status codes, output bits and error
details cannot distinguish it. No new test is added for an equivalent mutant.
No production code is changed.

| Timeout location | Mutation | Termination assessment |
|---|---|---|
| `capi/src/lib.rs:99`, `copy_text`, column 13 | `end -= 1` to `end /= 1` | There is no separate iteration limit, and division by one leaves an offset inside a UTF-8 character unchanged, so the mutated loop can run forever. |

For example, copying `"é"` into a two-byte buffer starts at `end = 1`,
which is inside the character, and the mutated loop never progresses.
The original loop decreases the offset until a character boundary is reached;
zero is always a boundary, so the original loop terminates.
This is a mutation-induced nontermination, not a defect in the real code.

Existing observable checks:

- Given zero, half-boundary, top-bit and maximum inputs, when the C 128-bit
  arithmetic exports run, then both output halves match the core crate:
  `capi/tests/mutants_1_green_graph.rs`,
  `u128_inputs_preserve_both_halves_through_c_exports`.
- Given zero-capacity, one-byte, short UTF-8 and exact-capacity buffers, when
  `copy_text` runs, then its bytes preserve UTF-8 and the final nul:
  `capi/src/lib.rs`, `tests::copy_text_zero_short_and_exact_capacity`.

Validation reran cargo-mutants 27.1.0 offline with the requested package,
file, ordering and output directory, and `-j 2` to follow the repository CPU
limit. The sweep tested 77 mutants in six minutes: 60 caught, 15 unviable,
one missed (the equivalent `u128_of` mutation above) and one timeout
(`copy_text` above). The unmutated baseline passed; the sweep exited 3 for
these documented findings, with a 263-second test timeout. Every reported
`MISSED` and `TIMEOUT` has an entry above.

The existing focused C-export test passed again in 0.17 seconds and the
focused truncation test passed in 0.00 seconds. The current workspace tests
passed, including the threaded C fixture replay and all doctests.
The first current gate run passed through the Go cross builds, then exited
2 at Perl filename enumeration: the environment's `find` wrapper did not
preserve the NUL-separated file list. The retry used this process-local
selection, with no repository configuration or check changes:

```sh
find() { /usr/bin/find "$@"; }
export -f find
nice -n 10 tools/gate.sh
```

The retry passed all checks before the final Wine harness, including all
5,191 Perl checks, 104 Python tests, 19 Excel tests, and XLL cross-build and
lint checks. It exited 1 when `wineserver` could not create its server
directory under read-only `/run/user/1000/wine`, despite the gate's writable
`XDG_RUNTIME_DIR` override. Wine failed before the harness ran. The gate did
not reach `GATE GREEN`; the remaining check needs a writable Wine server
runtime directory in the validation environment. No check is bypassed and
no production code is changed.
