Previously uncaught: 17; killed by this row: 1; equivalent at the public API: 16.

The audit concerns one mutation at a time, at the locations below in the
unchanged production source. Equivalence means identical public results and
errors for valid calls, including validation failures; private intermediate
representations need not be identical. No production code is changed.

## Regression

| Location | Mutation | Observable check |
|---|---|---|
| `src/hackenbush.rs:258:70`, `green_graph_value` | `||` to `&&` | `tests/mutants_2_wythoff_nimfield.rs::graph_rejects_either_invalid_endpoint_before_traversal` requires `InvalidInput` naming `edges` when either endpoint alone exceeds 256, including floating edges, and accepts label 256. |

## Equivalent mutants

| Location | Mutation | Code fact establishing equivalence |
|---|---|---|
| `src/hackenbush.rs:176:9`, `graph_bridges` | Delete ground's `low: 1` | Ground's low-link value is only minimized and never used to decide a bridge, which compares the child's `low` with its parent's `time`. |
| `src/nimfield.rs:213:46`, `prime_log` | `%` to `+` | Replacement yields `prime - width + prime`, differing from `prime - width` by the subgroup order `prime`, since every caller supplies a prime-order base and `width < prime`. |
| `src/nimfield.rs:217:63`, `prime_log` | `%` to `+` | The returned exponent changes by a multiple of `prime`, which the sole caller's CRT multiplication by `cofactor = order / prime` and reduction modulo `order` removes. |
| `src/nimfield.rs:265:34`, `nim_product_128` | Outer `^` to `|` | The shifted operand occupies only the upper 64 bits and the other operand only the lower 64 bits, so XOR equals OR. |
| `src/nimfield.rs:281:28`, `nim_square_128` | Outer `^` to `|` | The shifted operand occupies only the upper 64 bits and the other operand only the lower 64 bits, so XOR equals OR. |
| `src/nimpos.rs:169:16`, `staircase_nim_winning_move` | `<` to `<=` | The preceding zero-nim-sum return ensures `s != 0`, so `c ^ s` cannot equal `c`. |
| `src/nimpos.rs:174:16`, `staircase_nim_winning_move` | `>` to `>=` | The preceding zero-nim-sum return ensures `s != 0`, so `prev ^ s` cannot equal `prev`. |
| `src/octal.rs:144:23`, `parse_code` | `-` to `+` | Adding ASCII zero instead of subtracting it adds 96 without byte overflow, preserving all four move bits consumed by `fill_grundy` and `mark_splits`. |
| `src/octal.rs:261:19`, `hex_grundy` | Numeric-digit `-` to `+` | Adding ASCII zero instead of subtracting it adds 96 without byte overflow, preserving all four consumed move bits and leaving letter decoding unchanged. |
| `src/surreal.rs:181:37`, `sign_expansion` | `<` to `<=` | Only zero changes its selected sign, but its birthday and written prefix length are zero, so that sign is never written. |
| `src/surreal.rs:242:14`, `from_sign_expansion` | `>` to `>=` | Validation permits only signs -1 and +1, so the equality case cannot reach the comparison. |
| `src/wythoff.rs:64:16`, `sqrt_five_square` | `>` to `==` | Newton iteration ends at the floor root, and decrementing it when quotient equality holds is undone by the following upward correction. |
| `src/wythoff.rs:64:16`, `sqrt_five_square` | `>` to `>=` | Newton iteration ends at the floor root, and the extra equality decrement is undone by the following upward correction. |
| `src/wythoff.rs:69:17`, `sqrt_five_square` | `>` to `>=` | With the floor root established, `next = root + 1` has `next * next > 5*v*v`, hence `next > quotient(square, next)` strictly. |
| `src/wythoff.rs:149:48`, `consider` | `+` to `*` | Only Wythoff P-pairs enter ranking, and both their sums and products increase strictly with pair index, with swapped pairs retaining the same first-coordinate tie-break. |
| `src/wythoff.rs:150:44`, `consider` | `>` to `>=` | Equal `(sum, first)` ranks determine the same second coordinate, so an extra assignment can only replace a tuple with itself. |

For the square-root argument, Newton starts at `3*v` above the positive root
and decreases to `floor(sqrt(5*v*v))`; `v == 0` returns before all loops.
The quotient helper computes the exact integer quotient without forming the
potentially 131-bit radicand. At quotient equality a decrement leaves the
root below the floor, where equality cannot persist, and upward correction
restores the floor. All intermediate values fit their checked arithmetic.
For the logarithm argument, the largest prime is 6,700,417, so the extra
unreduced residue also fits the caller's `u128` CRT arithmetic.

## Supplied timeout audit

None of these loops has an explicit iteration counter or iteration limit.
The normal code terminates through progress invariants; the table distinguishes
loss of progress from eventual arithmetic termination.

| Location | Mutation | Limit and termination analysis |
|---|---|---|
| `src/hackenbush.rs:199:70`, `graph_bridges` | `+` to `*` | No iteration limit: `edge * 1` can rescan the same edge forever instead of advancing the cursor. |
| `src/hackenbush.rs:230:19`, `graph_class` | `==` to `!=` | No iteration limit: at a representative `parent == vertex`, the mutated loop repeatedly assigns the same vertex. |
| `src/nimfield.rs:133:19`, `nim_order` | `/=` to `%=` | No iteration limit: a divisible order becomes zero, after which zero remains divisible and every zero exponent gives one. |
| `src/nimfield.rs:193:20`, `modular_power` | `>` to `>=` | No iteration limit: unsigned exponent zero satisfies the changed condition and right shifts remain zero. |
| `src/nimfield.rs:295:20`, `nim_power_128` | `!=` to `==` | No iteration limit: exponent zero enters the loop forever because right shifting zero preserves zero. |
| `src/wythoff.rs:43:13`, `quotient` | `/` to `*` | No iteration limit: the wrong quotient can force an enormous upward correction until checked arithmetic fails, rather than giving a practical bound. |
| `src/wythoff.rs:45:54`, `quotient` | `/` to `*` | No iteration limit: quotient arithmetic and root correction lose the mathematical progress proof, with arithmetic checks or overflow providing only a numeric bound. |
| `src/wythoff.rs:58:63`, `sqrt_five_square` | `/` to `*` | No iteration limit: Newton exits above the root and the downward correction may take a number of unit steps proportional to `v`. |
| `src/wythoff.rs:59:17`, `sqrt_five_square` | `>=` to `<` | No iteration limit: for positive `v`, the first Newton step is below `3*v`, so the changed exit immediately leaves a downward unit-step correction proportional to `v`. |
| `src/wythoff.rs:69:17`, `sqrt_five_square` | `>` to `<` | No iteration limit: upward correction passes the answer and keeps increasing until checked arithmetic fails. |
| `src/wythoff.rs:69:17`, `sqrt_five_square` | `>` to `==` | No iteration limit: upward correction starts strictly above the root, cannot reach quotient equality, and increases until checked arithmetic fails. |

The five definite fixed-point loops are at `hackenbush.rs:199`,
`hackenbush.rs:230`, `nimfield.rs:133`, `nimfield.rs:193`, and
`nimfield.rs:295`.
The other Wythoff mutations have no explicit iteration limit either, even
where arithmetic eventually stops them. These are mutations, not defects
observed in the unmodified implementation; this tests-only row changes none.

## Validation

The integration test `graph_rejects_either_invalid_endpoint_before_traversal`
checks the observable regression: given an endpoint above 256, when the graph
is evaluated, then the error is `InvalidInput` naming `edges`, including when
the edge is disconnected. It covers both endpoints, 257, 258 and `u32::MAX`.
`graph_accepts_the_last_label_in_either_endpoint` checks the other side of the
boundary with stems, a two-edge path, a grounded loop and a floating component.
The exact values follow from the available edge cuts and the mex definition.
`zero_sign_expansion_writes_no_signs` checks the zero-length write contract
underlying the sign-comparison equivalence, including spare output slots.

- `cargo-mutants 27.1.0` is installed. The requested unrestricted six-file
  sweep discovered 498 candidates and passed its baseline (23 seconds to build,
  29 seconds to test); it was interrupted to prioritize completion of the audit.
- The second six-file sweep, with `-- --lib --tests` and `--timeout 30`,
  stopped because the unmutated baseline exceeded the test timeout. No mutant
  result is inferred from this harness failure. Both sweeps use
  `-j 4 --jobserver-tasks 2` to limit shared CPU concurrency.
- The assigned full-suite run passed baseline (47 seconds to build, 92 seconds
  to test), but two candidates exceeded its 120-second limit under contention;
  that run was interrupted. Those timeouts are inconclusive.
- The completed location-filtered run used two workers, a 300-second timeout,
  and nine integration binaries: `mutants_2_wythoff_nimfield`, `green_graph`,
  `nim_log`, `nim128`, `nim_variants`, `octal`, `hex_games`, `surreal`, `wythoff`.
  Its baseline passed (60 seconds to build, 30 seconds to test); 19 candidates
  finished in 9 minutes: **16 missed, 3 caught, zero timeouts or unviable cases**.
  All 16 misses have equivalence entries above. The caught cases are the
  endpoint regression and the neighboring ground `time` and `incoming` field
  deletions selected at the same struct location. Thus the assigned 17 account
  for one killed mutant and 16 equivalent mutants; the two extra catches do
  not enter the first-line counts. No completed 498-candidate sweep is claimed.
- `cargo test --offline --locked -j 2 --test mutants_2_wythoff_nimfield`
  passes all five tests, including two shared-helper checks, in 0.07 seconds.
  The gate also passes these tests in both standard and `no_std` configurations.
- Focused Clippy passes with warnings denied. The initial gate stopped at a
  read-only default Staticcheck cache after passing Rust and C checks. The
  unchanged gate then encountered a truncating `find` shim during Perl file
  enumeration. The final run used writable `XDG_CACHE_HOME` and
  `GOLANGCI_LINT_CACHE` under `target/gate-cache` and an exported shell
  function `find() { /usr/bin/find "$@"; }` to preserve NUL-delimited paths.
  **`nice -n 10 tools/gate.sh` exited 0 with its last line `GATE GREEN`.**
  No repository gate or lint configuration was changed.
