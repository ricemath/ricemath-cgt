Mutants not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

The one missed mutant is equivalent for every input. No test can fail on the changed code and pass on the real code, so this row adds no test and changes no production line.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs` line 516 (`u128_of`), col 28 | `\|` to `^` | Widening `hi` to `u128` and shifting it left by 64 fills only bits 64 through 127, and widening `lo` fills only bits 0 through 63, so the operands are disjoint and OR equals XOR for every pair. |

`u128_of` is `(u128::from(hi) << 64) | u128::from(lo)`. A `u64` widened to `u128` has zeros in bits 64 through 127, and a left shift of 64 moves that value into bits 64 through 127 and leaves bits 0 through 63 clear. The other operand never sets bits 64 through 127. No bit is 1 in both operands, including when either half is 0 or `u64::MAX`. Replacing `|` with `^` therefore returns the same `u128` for every input. The four exports `rm_cgt_nim_product_128`, `rm_cgt_nim_square_128`, `rm_cgt_nim_power_128` and `rm_cgt_nim_inverse_128` pass that value into the core crate, so their status codes, output halves and error details stay the same. The existing check is `u128_inputs_preserve_both_halves_through_c_exports` in `capi/tests/mutants_1_green_graph.rs`.

## Timeout

| Location | Mutation | Iteration limit? |
|---|---|---|
| `capi/src/lib.rs` line 99 (`copy_text`), col 13 | `-=` to `/=` | No. `end /= 1` leaves `end` unchanged, so a start inside a UTF-8 character makes `is_char_boundary` stay false and the loop never ends. |

The real loop decreases `end` by one until `text.is_char_boundary(end)` is true, which holds at 0, so it stops after at most `end` passes. The changed line removes that progress and the function has no other iteration cap. For example, `copy_text` of `"é"` into a two-byte buffer starts at `end = 1`, which is not a character boundary. Production code is unchanged. Location: `capi/src/lib.rs` line 99, `copy_text`. The existing test `copy_text_zero_short_and_exact_capacity` in the `#[cfg(test)]` module of `capi/src/lib.rs` covers that buffer. A test of the changed line would not finish, so none is added.

cargo-mutants 27.1.0, offline, `--no-shuffle -j 4 -o target/mutants-capi-5`, was run twice on `capi/src/lib.rs`. Both runs tested 77 mutants: 60 caught, 15 unviable, 1 missed and 1 timeout. Both unmutated baselines passed. The only missed mutant is the equivalent `u128_of` row above. The only timeout is `copy_text` above; the tool stopped that test at its automatic limit (71 seconds, then 76 seconds). Exit status 3 is those two outcomes.
