Previously uncaught: 17; killed by this row: 3; equivalent: 14.

The audit concerns one mutation at a time, at the locations below in the
unchanged production source. The audit also checks exact private helper results where the task permits
unit tests. The remaining equivalences preserve public results and errors;
incidental traversal metadata is not part of the public contract. No production code is changed.

## Regression

| Location | Mutation | Observable check |
|---|---|---|
| `src/hackenbush.rs:258:70`, `green_graph_value` | `||` to `&&` | `tests/mutants_2_wythoff_nimfield.rs::graph_rejects_either_invalid_endpoint_before_traversal` requires `InvalidInput` naming `edges` when either endpoint alone exceeds 256, including floating edges, and accepts label 256. |
| `src/nimfield.rs:217:63`, `prime_log` | `%` to `+` | `src/nimfield.rs::tests::prime_log_returns_the_reduced_exponent` checks the exponents of all three nonzero nimbers below four, exposing the extra subgroup order before CRT normalization. |
| `src/octal.rs:144:23`, `parse_code` | `-` to `+` | `src/octal.rs::tests::parse_code_returns_digits_and_zero_padding` checks every decoded octal digit and unused slots, including the 32-digit limit, exposing the extra 96 before move-bit masking. |

## Equivalent mutants

| Location | Mutation | Code fact establishing equivalence |
|---|---|---|
| `src/hackenbush.rs:176:9`, `graph_bridges` | Delete ground's `low: 1` | Ground's low-link value is only minimized and never used to decide a bridge, which compares the child's `low` with its parent's `time`. |
| `src/nimfield.rs:213:46`, `prime_log` | `%` to `+` | Replacement yields `prime - width + prime`, differing from `prime - width` by the subgroup order `prime`, since every caller supplies a prime-order base and `width < prime`. |
| `src/nimfield.rs:265:34`, `nim_product_128` | Outer `^` to `|` | The shifted operand occupies only the upper 64 bits and the other operand only the lower 64 bits, so XOR equals OR. |
| `src/nimfield.rs:281:28`, `nim_square_128` | Outer `^` to `|` | The shifted operand occupies only the upper 64 bits and the other operand only the lower 64 bits, so XOR equals OR. |
| `src/nimpos.rs:169:16`, `staircase_nim_winning_move` | `<` to `<=` | The preceding zero-nim-sum return ensures `s != 0`, so `c ^ s` cannot equal `c`. |
| `src/nimpos.rs:174:16`, `staircase_nim_winning_move` | `>` to `>=` | The preceding zero-nim-sum return ensures `s != 0`, so `prev ^ s` cannot equal `prev`. |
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

Given a single invalid graph endpoint, when evaluated, then the integration
regression requires `InvalidInput` naming `edges`, including floating edges.
Given valid boundary labels, the companion test checks stems, a path, a loop
and a floating component against their exact game values.
Given zero and spare sign output, encoding writes no signs or spare slots.

The private logarithm test uses the three-element multiplicative group:
`2 * 2 = mex{0, 1, 2} = 3`, so targets `1, 2, 3` have reduced exponents
`0, 1, 2`. The parser test checks numeric digit values and zero padding;
these assertions inspect the helper results before downstream normalization.
Both private tests use only `core` and run in the host `no_std` test mode.

The unrestricted six-file command discovered 498 mutants and passed its
unmutated baseline (17 seconds build, 24 seconds test). It was interrupted
before mutation results to prioritize the assigned 17 locations.
The completed exact-location sweep used two workers, a shared jobserver
limit of two tasks, a 120-second timeout, library tests and the nine relevant
integration binaries. It tested 19 candidates in 13 minutes: **14 missed,
5 caught, zero timeouts and zero unviable cases**. All 14 misses have entries
in the equivalence table. Three catches are from the assigned 17; the two
extra catches delete the neighboring ground `time` and `incoming` fields
selected with the same struct expression. The project gate result follows
when it finishes. No completed 498-candidate sweep is claimed.

The focused library and integration tests pass: 13 library tests in 0.03
seconds and five integration tests in 0.05 seconds. Each added test is below
the five-second limit. Production source changes are confined to appended
`#[cfg(test)]` modules in `src/nimfield.rs` and `src/octal.rs`.

The optimized unrestricted rerun used `CARGO_PROFILE_TEST_OPT_LEVEL=1` and
`CARGO_PROFILE_TEST_DEBUG=0`, four workers and a shared jobserver limit of
two tasks. Its baseline passed (99 seconds build, 56 seconds test). It was
interrupted because its measured throughput could not complete all 498
candidates within the 40-minute session limit. Completed results: 98 candidates, 94 caught, 1 missed, 2 timeouts and 1 unviable. Every completed miss and timeout has a location and explanation above.
The unrestricted 498-candidate verification remains incomplete.
