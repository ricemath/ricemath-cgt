Previously not caught: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Equivalence reason |
|---|---|---|
| `capi/src/lib.rs:516`, `u128_of` | `\|` to `^` | Widening `hi: u64` and shifting it left by 64 sets only bits 64 through 127, while widening `lo: u64` sets only bits 0 through 63, so the operands never overlap and OR equals XOR for every input. |

This is an equivalence proof over the full input domain, including zero,
`u64::MAX` and every combination of the two halves; no exported caller or
private helper test can distinguish this mutation. No new test is added for
an unobservable change. Existing tests in
`capi/tests/mutants_1_green_graph.rs` compare the C 128-bit exports with the
core crate at the half boundary and the maximum value, and verify exact status
codes, kind names, detail reset and preserved outputs on failures.

The reported timeout at `capi/src/lib.rs:99`, `copy_text`, changes `end -= 1`
to `end /= 1`. The mutated loop has no limit: division by one preserves an
`end` inside a UTF-8 character, so `is_char_boundary(end)` remains false.
For example, a two-byte buffer and the text `é` start with `end = 1` and
never advance under the mutation. The real loop strictly decreases `end`
and reaches a character boundary after at most three decrements for valid
UTF-8. The existing private test
`copy_text_zero_short_and_exact_capacity` exercises this case along with zero
capacity, a one-byte buffer, exact capacity and the final nul. The mutation
runner must enforce its external timeout; production code stays unchanged.

## Observable checks

- Given zero, one, the half boundary, the top bit and the maximum `u128`,
  when the C square, product and power exports run, then their output halves
  agree with the core crate: `capi/tests/mutants_1_green_graph.rs`,
  `u128_inputs_preserve_both_halves_through_c_exports`.
- Given zero, one-byte, short UTF-8 and exact-capacity buffers, when
  `copy_text` runs, then truncation preserves UTF-8 and the final nul:
  `capi/src/lib.rs`, `tests::copy_text_zero_short_and_exact_capacity`.

These checks already exist in the merged head. The survivor is equivalent,
so there is no failing test to add for it. No production code is changed.

## Validation

Mutation runs use `-j 2` to obey the repository's CPU limit; all other
arguments match the requested offline command. The full run includes both
the equivalent survivor and the nonterminating `copy_text` mutant.

The first run with cargo-mutants 27.1.0 tested 77 mutants: 60 caught,
15 unviable, one missed and one timeout. The only `MISSED` entry was
`u128_of` at line 516 (`|` to `^`), proved equivalent above. The only
`TIMEOUT` entry was `copy_text` at line 99 (`-=` to `/=`); the runner
stopped its test after 63 seconds. Exit status 3 reflects these expected
mutation outcomes, rather than a failure of the unmutated baseline.

Focused tests passed: `copy_text_zero_short_and_exact_capacity` in 0.00 s
and `u128_inputs_preserve_both_halves_through_c_exports` in 0.16 s.

The repeat sweep produced the same 77-mutant counts and the same two
reported locations; its automatic timeout was 109 seconds. Both unmutated
baselines passed. No additional `MISSED` mutant needs an equivalence entry.

The gate needs writable caches in this environment:
`XDG_CACHE_HOME="$PWD/target/task-cache"` and
`GOLANGCI_LINT_CACHE="$PWD/target/task-cache/golangci-lint"`.
It also needs `PATH="/usr/bin:$PATH"` so the system `find` preserves its
NUL-delimited output for Perl checks instead of shortening the file list.
These are invocation settings; the gate script is unchanged.

With those environment settings, `nice -n 10 tools/gate.sh` exited 0
and its final line was `GATE GREEN`. This included the full workspace
tests, host and microcontroller `no_std` checks, C checks, Go race tests
and cross builds, Perl tests, WebAssembly replay, Python tests and
MATLAB/Octave checks. No test or production source needed modification.
