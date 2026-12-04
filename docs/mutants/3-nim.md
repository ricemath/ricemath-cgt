Mutants not caught before this row: 1; killed by this row: 1; listed as equivalent: 0.

## Killed

| Location | Mutation | Test |
|---|---|---|
| `src/nim.rs` line 33 (`product`), col 23 | `^` to `\|` | `tests/mutants_3_nim.rs` (distributivity, inverse and associativity of the nim product) |

## Timeout

| Location | Mutation | Iteration limit? |
|---|---|---|
| `src/nim.rs` line 119 (`nim_power`), col 13 | `>` to `>=` | No. `while e >= 0` is always true for `u64`, and `e >>= 1` keeps `e` at 0, so the loop never ends. |

The loop of `nim_power` is bounded only by its own condition `e > 0` (at most 64 passes). The changed line removes that bound. The code is not changed in this row. Location for the owner: `src/nim.rs` line 119. No timeout test is added, because a test would hang with the changed code; the mutant is caught by the run time limit of the mutation tool.
