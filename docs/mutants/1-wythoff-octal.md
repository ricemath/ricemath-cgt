Previously uncaught: 14; killed by this row: 5; equivalent: 9.

Locations below use current source lines; historical lines are in parentheses.
Only test modules in production files change. No fixture or production algorithm changes.

## Killed survivors

| Location | Mutation | Observable distinction and regression |
| --- | --- | --- |
| `src/octal.rs:178` (160), `fill_grundy` | `*` to `/` | `hexadecimal_mex_crosses_a_bitset_word` in `tests/mutants_1_wythoff_octal.rs` requires Grundy value 64, whereas dividing the bitset word index by 64 gives zero. |
| `src/subtraction.rs:108` (96), `advance` | `>` to `==` | `transition_budget_accepts_limit_and_rejects_later_steps` in the module tests requires success at transition `2^24` and rejection beyond it. |
| `src/subtraction.rs:108` (96), `advance` | `>` to `>=` | The same boundary test requires the transition exactly at the limit to succeed and update the window. |
| `src/thermograph.rs:219` (137), `crossing` | `<` to `<=` | `crossing_excludes_the_existing_right_endpoint` in the module tests requires `None` for a crossing at the interval endpoint and `Some(1)` when it is interior. |
| `src/thermograph.rs:363` (256), `thermograph` | `-` to `+` in `ts.get(i - 1)` | `scaffold_switch_inside_an_option_interval_is_a_wall_corner` in `tests/mutants_1_wythoff_octal.rs` requires the interior corner at `t=1`, which skipping the first interval loses. |

## Equivalent survivors

Equivalence uses the actual callers' invariants, including validated inputs and
P-position candidates; arbitrary inputs to private helpers are not public behavior.

| Location | Mutation | Code fact establishing equivalence |
| --- | --- | --- |
| `src/nim.rs:33` (33), `product`, column 23 | `^` to `\|` | The shifted half-product has zero low `h` bits and `lo < 2^h`, so their XOR and OR coincide. |
| `src/octal.rs:144` (121), `parse_code` | `-` to `+` | Valid ASCII digits become `96+d` instead of `d`, preserving all four low bits inspected by `fill_grundy` and `mark_splits`; the two high bits are never inspected. |
| `src/surreal.rs:181` (145), `sign_expansion` | `<` to `<=` | Only zero changes sign, and zero has birthday zero and an empty target, so that sign is never written. |
| `src/surreal.rs:242` (194), `from_sign_expansion` | `>` to `>=` | Validation excludes zero signs before this comparison, so both tests select precisely the `+1` entries. |
| `src/wythoff.rs:64` (64), `sqrt_five_square` | `>` to `==` | Newton iteration already leaves the floor root, so equality can only decrement it once and the final upward correction restores it. |
| `src/wythoff.rs:64` (64), `sqrt_five_square` | `>` to `>=` | At the floor root the quotient is at least the root, so the extra equality case decrements once and the upward correction restores it. |
| `src/wythoff.rs:69` (69), `sqrt_five_square` | `>` to `>=` | The tested `next` is the floor root plus one, whose square exceeds `5*v*v`, so its quotient is strictly smaller and equality is unreachable. |
| `src/wythoff.rs:149` (118), `consider` | `+` to `*` | For actual P-pairs both sum and product strictly increase with pair index, and swapping the heaps preserves either quantity and the first-heap tie break. |
| `src/wythoff.rs:150` (119), `consider` | `>` to `>=` | Equal ranks have equal first heaps and totals and hence identical destinations, so the extra assignment replaces a pair with itself. |

For the Newton claims, put `N=5*v*v` mathematically (without requiring a
machine-sized product) and `r=floor(sqrt(N))`. Starting above the root, the
integer Newton sequence decreases until `r`, where its next iterate is at
least `r`. Since `N < (r+1)^2`, `floor(N/(r+1)) <= r`; after a possible
single decrement, the upward correction therefore returns exactly `r`.
Zero returns before any of these comparisons.

## Independent exact test values

The hexadecimal game `0.ffffffffffffffffffffffffffffffff` allows removing
`1..=32` tokens and leaving zero to three heaps. For heap sizes `n <= 64`,
its Grundy value is `n`, by induction over legal destinations: their heap
sizes sum to less than `n`, so their XOR is less than `n`. Every `k < n`
is reachable: if `n-k <= 32`, remove `n-k` and leave one heap of size `k`
(or no heap for zero). Otherwise remove either 31 or 32 tokens so the
remainder minus `k` is positive and even; leave a heap of size `k` and
two equal heaps, omitting the zero-sized heap when `k=0`. The equal heaps
cancel in XOR. This proves the expected values through the word boundary
without consulting the implementation or generating a fixture by hand.

For `H={2|-2}`, `RW(H)=t-2` up to `t=2` and then zero. With left options
`[H,-1]` and right options `[-5,{10|-10}]`, the left scaffold is `-1-t` up to `t=1`,
then `-2` up to `t=2`, then `-t`. The right scaffold is `-5+t`; they first
meet at `t=5/2`, with mast `-5/2`. Both walls, including the interior
corner, are asserted exactly. The extra right option contributes a breakpoint
at `t=10`, but its scaffold stays at 10 up to that time and never
attains the right minimum before the meeting. These values follow the repository's
scaffold definition, not a copied fixture or the code under test.

## Timeout audit

These are the twelve reported timeout mutations; an arithmetic error exit
is distinguished from a practical iteration budget. No production fix is
made in this tests-only row.

| Location (historical line) | Mutation | Iteration bound after mutation |
| --- | --- | --- |
| `src/nim.rs:119` (89), `nim_power` | `>` to `==` | No terminating iteration budget: exponent zero stays zero after shifting and the loop repeats forever. |
| `src/nim.rs:119` (89), `nim_power` | `>` to `>=` | No terminating iteration budget: every unsigned exponent satisfies the guard and eventually stays zero forever. |
| `src/subtraction.rs:167` (144), first cycle loop | `!=` to `==` | Bounded: every transition calls `advance`, which rejects transition `2^24+1`. |
| `src/subtraction.rs:182` (159), second cycle loop | `!=` to `==` | Bounded by the same shared `advance` counter, even if equality keeps the walkers looping. |
| `src/wythoff.rs:43` (43), `quotient` | `/` to `*` | No iteration budget in the calling Newton/correction loops; checked multiplication may return `None`, but does not provide a practical step limit. |
| `src/wythoff.rs:45` (45), `quotient` | `%` to `+` | No iteration budget in the callers; the unchecked addition may panic in checked builds and is not an iteration limit. |
| `src/wythoff.rs:45` (45), `quotient` | `/` to `*` | No iteration budget in the calling correction loops, although the surrounding checked arithmetic can return `None`. |
| `src/wythoff.rs:58` (58), `sqrt_five_square` | `/` to `*` | No iteration budget: the first Newton step may exit with the initial `3*v`, leaving a correction loop with potentially enormous distance to traverse. |
| `src/wythoff.rs:59` (59), `sqrt_five_square` | `>=` to `<` | No iteration budget: the first decreasing Newton step exits early, leaving downward correction from `3*v`. |
| `src/wythoff.rs:64` (64), `sqrt_five_square` | `>` to `<` | No iteration budget: an incorrect downward correction can traverse almost the whole root before checked subtraction or quotient arithmetic stops it. |
| `src/wythoff.rs:69` (69), `sqrt_five_square` | `>` to `<` | No iteration budget: the upward correction can continue until checked arithmetic overflows. |
| `src/wythoff.rs:69` (69), `sqrt_five_square` | `>` to `==` | No iteration budget: the upward correction can continue until checked arithmetic overflows because equality need never be reached. |

The unmutated `nim_power` terminates within 64 shifts. The unmutated
Wythoff Newton loop decreases to the floor root and needs no downward
correction; its final upward test returns immediately. No incorrect
unmutated result was found in this audit.

## Validation

The focused library and integration tests pass, including all four new tests;
the entire new integration binary takes about 0.1 seconds. Cargo-mutants
27.1.0 verifies the listed survivors using the library and new integration
target (`-C=--lib -C=--test=mutants_1_wythoff_octal`), selecting the fourteen
locations and operators in the tables above with `-F`. Two workers and a
shared two-task jobserver obey the repository CPU limit. Scratch builds
use `TMPDIR` under ignored `target/`, with `--copy-target=false`.

The unrestricted six-module sweep selected 358 mutants. Its initial run
was interrupted after 17 caught mutants; a restart exhausted temporary
storage during baseline compilation. Relocating scratch builds allowed
the full baseline to pass (105 seconds build, 97 seconds tests), but the
358-mutant sweep could not finish within the session budget. No complete
unrestricted sweep is claimed. The final targeted run completed in 65 seconds: **5 caught, 9 MISSED,
0 TIMEOUT, 0 unviable**. All nine MISSED entries are in the equivalence
table above; its exit status 2 denotes those expected survivors.

The gate runs normally with `XDG_CACHE_HOME`, `GOCACHE`,
`GOLANGCI_LINT_CACHE` and `TMPDIR` redirected under `target/` so external
default cache directories need no writes; no gate configuration changes.

The final `tools/gate.sh` run exited **0** and ended with **GATE GREEN**.
It passed fixture integrity, specs, formatting, Clippy, lint checks, all
workspace tests and doctests, the validation report, host `no_std` tests,
microcontroller builds, C checks, Go lint/race/cross-build checks, and Perl
checks. The final integration binary completed in 0.04 seconds in both
Rust feature modes. An exact diff audit confirms only the appended test
modules changed in `src/` (25 lines in subtraction and 21 in thermograph);
the other four named source modules are unchanged.
