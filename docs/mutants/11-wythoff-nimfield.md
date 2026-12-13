Mutants not caught before this row: 13; killed by this row: 0; listed as equivalent: 13.

# Mutation review 11: wythoff, nimfield, nimpos, surreal, nim, octal

Tool: cargo-mutants 27.1.0 (list of the row). The tool run was started in this session but was interrupted by the environment before it finished; each
entry was checked by reading the code. No mutant shows a fault in the real code.
`tests/mutants_11_wythoff_nimfield.rs` adds field-law checks (overlapping halves, both `u128` halves set) and boundary checks that pass on the real code.

## Equivalent mutants

| Location | Mutation | Reason |
|---|---|---|
| src/nim.rs:33 (product) | `^` to `\|` | The low `h` bits of `(mid ^ lo) << h` are zero and the other operand is below `2^h`, so the bits never overlap. |
| src/nimfield.rs:213 (prime_log) | `%` to `+` | The exponent changes by `prime`, and `base` has order exactly `prime` there, so `base^prime = 1`. |
| src/nimfield.rs:265 (nim_product_128) | `^` to `\|` | The left operand is shifted by 64 and the right one is below `2^64`, so the bits never overlap. |
| src/nimfield.rs:281 (nim_square_128) | `^` to `\|` | Same: shifted by 64 against a value below `2^64`. |
| src/nimpos.rs:169 (staircase_nim_winning_move) | `<` to `<=` | `t == c` only when `s == 0`, and `s == 0` returns earlier. |
| src/nimpos.rs:174 (staircase_nim_winning_move) | `>` to `>=` | `t == prev` only when `s == 0`, and `s == 0` returns earlier. |
| src/octal.rs:261 (hex_grundy) | `-` to `+` | `fill_grundy` reads only the low 4 bits; adding 48 (`0x30`) to a value up to 9 keeps them. |
| src/surreal.rs:181 (sign_expansion) | `<` to `<=` | Numerator 0 means the empty expansion (length 0, exponent 0), so the sign is never used. |
| src/surreal.rs:242 (from_sign_expansion) | `>` to `>=` | Every entry is checked to be +1 or -1 before, so `s == 0` cannot occur. |
| src/wythoff.rs:64 (sqrt_five_square) | `>` to `==` | After Newton the root is the floor, so `root > quotient` never holds; at equality the next loop restores the root. |
| src/wythoff.rs:64 (sqrt_five_square) | `>` to `>=` | At `root == quotient` the root drops by 1 and the loop at line 67 raises it back to the same value. |
| src/wythoff.rs:69 (sqrt_five_square) | `>` to `>=` | `5 v^2` is not a square, and the root is already the floor, so `next == quotient` cannot occur. |
| src/wythoff.rs:150 (consider) | `>` to `>=` | Equal ranks mean equal `(x, y)`, so the replacement stores the same pair. |

## Timeout mutants (loop limit)

None of these loops has an iteration limit that stops the changed code. No code was changed in this row.

- src/nim.rs:119 `nim_power`, `>` to `>=`: `e >= 0` is always true and `e >>= 1` stays 0. No limit; endless loop.
- src/nimfield.rs:133 `nim_order`, `/=` to `%=`: `order` becomes 0, and `0 % prime == 0` with `nim_power(a, 0) == 1` stays true. No limit; endless loop.
- src/nimfield.rs:193 `modular_power`, `>` to `>=`: same as `nim_power`. No limit; endless loop.
- src/nimfield.rs:295 `nim_power_128`, `!=` to `==`: for exponent 0 the loop never ends. No limit; endless loop.
- src/wythoff.rs:43 and :45 `quotient`, `/` to `*`: the quotient is far too large, the Newton loop stops at once, and the loop at line 67 climbs one step at a time. It ends only by `checked_add` overflow near `2^128`; no practical limit.
- src/wythoff.rs:58 `/` to `*`: the Newton loop stops at once and the loop at line 64 counts down about `0.76 v` steps. It is bounded by `v` but has no small limit.
- src/wythoff.rs:59 `>=` to `<`: same as line 58.
- src/wythoff.rs:69 `>` to `<` and `>` to `==`: the loop at line 67 never returns and climbs until `checked_add` or `checked_mul` overflows (about `2^125` steps). No practical limit.
