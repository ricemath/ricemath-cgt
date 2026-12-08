Mutants not caught before this row: 14; killed by this row: 0; listed as equivalent: 14.

# Mutation review 8: wythoff, nimfield, nimpos, surreal, nim, octal

Tool: cargo-mutants 27.1.0 (list of the row, commit b644471b7f). In this review, each of the 14
MISSED places was read again in the code of the head. Each mutant gives the same result as the real
code for every input, so no test can kill it. `tests/mutants_8_wythoff_nimfield.rs` checks the
results at these places with game rules and field laws: each staircase move is legal and reaches a
P-position (all staircases of 3 steps with up to 7 coins), `nim_square_128(a) = nim_product_128(a, a)`
with bits in both halves, the square is additive, `a^(m+n) = a^m (x) a^n` for `nim_power_128`, and
each sign expansion up to length 6 gives the same number after a round trip (an entry 0 is
rejected).

## Equivalent mutants

| Location | Mutation | Why the result is equal |
|---|---|---|
| `src/nim.rs:33:23` (`product`) | `^` to `\|` | `\|` binds weaker than `^`, and the left operand `(mid ^ lo) << h` has only bits at or above `h` while `lo ^ product(..)` has only bits below `h`; for disjoint bits `\|` equals `^`. |
| `src/nimfield.rs:213:46` (`prime_log`) | `%` to `+` | `base` has order exactly `prime`, and `2 * prime - width` is congruent to `prime - width % prime` modulo `prime` (`width <= prime`), so `step` is the same nimber. |
| `src/nimfield.rs:265:34` (`nim_product_128`) | `^` to `\|` | The left operand is shifted left by 64 and the right operand is `u128::from` of a `u64`, so the bits are disjoint and `\|` equals `^`. |
| `src/nimfield.rs:281:28` (`nim_square_128`) | `^` to `\|` | The left operand is shifted left by 64 and the right operand is `u128::from` of a `u64`, so the bits are disjoint and `\|` equals `^`. |
| `src/nimpos.rs:169:16` (`staircase_nim_winning_move`) | `<` to `<=` | `t = c ^ s` with `s != 0` (the early return above), so `t != c` and `t <= c` equals `t < c`. |
| `src/nimpos.rs:174:16` (`staircase_nim_winning_move`) | `>` to `>=` | `t = prev ^ s` with `s != 0`, so `t != prev` and `t >= prev` equals `t > prev`. |
| `src/octal.rs:261:19` (`hex_grundy`) | `-` to `+` | A decimal digit becomes `digit + 0x30` (`0x60` to `0x69`, no `u8` overflow), which keeps the low four bits, and `fill_grundy` and `mark_splits` read only the bits 1, 2, 4 and 8 of a digit. |
| `src/surreal.rs:181:37` (`sign_expansion`) | `<` to `<=` | The numerator is 0 only for zero, whose birthday is 0, so `target` is empty and the chosen sign is never written. |
| `src/surreal.rs:242:14` (`from_sign_expansion`) | `>` to `>=` | The check before the loop rejects every entry other than `+1` and `-1`, so `s` is never 0. |
| `src/wythoff.rs:64:16` (`sqrt_five_square`) | `>` to `==` | After the Newton descent `root` is `floor(sqrt(5 v^2))`; a step down to `root - 1` is undone by the upward loop at line 67, which returns the largest `r` with `r <= floor(5 v^2 / r)`. |
| `src/wythoff.rs:64:16` (`sqrt_five_square`) | `>` to `>=` | At most one extra step down happens (then `root - 1 < floor(5 v^2 / (root - 1))`), and the upward loop at line 67 restores `root`. |
| `src/wythoff.rs:69:17` (`sqrt_five_square`) | `>` to `>=` | The upward loop starts at `r = floor(sqrt(5 v^2))`, so `floor(5 v^2 / (r + 1)) <= r < r + 1` and both conditions are true at the first test. |
| `src/wythoff.rs:149:48` (`consider`) | `+` to `*` | `consider` is called only from `consider_pair` (lines 157 and 158) with a Wythoff pair or its swap; for `k >= 1` both `a_k >= 1` and `b_k` increase strictly with `k` (`k = 0` gives product 0), so sum and product order the candidates the same way, and a pair and its swap tie in both and are split by `u`. |
| `src/wythoff.rs:150:44` (`consider`) | `>` to `>=` | Equal ranks mean an equal sum and an equal first coordinate, so the candidate is the same pair as `best` and the assignment changes nothing. |

## Mutants with a test run over 120 seconds

None of these loops has an iteration limit of its own. The code is not changed in this row.

| Location | Mutation | Does a limit stop the loop? |
|---|---|---|
| `src/nim.rs:119:13` (`nim_power`) | `>` to `>=` | No: `e >= 0` is always true for `u64`, so the loop never ends. |
| `src/nimfield.rs:133:19` (`nim_order`) | `/=` to `%=` | No: `order` becomes 0, then `0 % prime == 0` and `nim_power(a, 0) == 1` stay true forever. |
| `src/nimfield.rs:193:20` (`modular_power`) | `>` to `>=` | No: `exponent >= 0` is always true for `u64`. |
| `src/nimfield.rs:295:20` (`nim_power_128`) | `!=` to `==` | No: for `e = 0` the loop runs while `exponent == 0`, and the shift keeps it 0. |
| `src/wythoff.rs:43:13` (`quotient`) | `/` to `*` | No practical limit: the quotient stays above `next`, so the upward loop at line 67 adds 1 per pass until a `u128` overflow. |
| `src/wythoff.rs:45:54` (`quotient`) | `/` to `*` | No practical limit: the extra term keeps the quotient above `next` for most values, so the upward loop adds 1 per pass until a `u128` overflow. |
| `src/wythoff.rs:58:63` (`sqrt_five_square`) | `/` to `*` | Bounded only by `v`: Newton stops at once and the loop at line 64 steps down from `3 v` one by one (about `0.76 v` passes). |
| `src/wythoff.rs:59:17` (`sqrt_five_square`) | `>=` to `<` | Bounded only by `v`: Newton stops at once and the loop at line 64 steps down from `3 v` one by one. |
| `src/wythoff.rs:69:17` (`sqrt_five_square`) | `>` to `<` | No practical limit: `next` grows past `sqrt(5 v^2)` and the condition stays false until a `u128` overflow. |
| `src/wythoff.rs:69:17` (`sqrt_five_square`) | `>` to `==` | No practical limit: above `sqrt(5 v^2)` the quotient is below `next`, so equality never holds until a `u128` overflow. |

Each of these mutants only changes the run time of a test (cargo-mutants stops the suite at its
timeout); none shows a fault in the real code.
