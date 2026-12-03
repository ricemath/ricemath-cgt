# WebAssembly module and JavaScript wrapper

## Status

| Part | Content | State |
| ---- | ------- | ----- |
| 1 | The crate `wasm/` (`ricemath-cgt-wasm`): the C ABI and the calls of 37 functions; this document | done |
| 2 | The JavaScript wrapper | not started |
| 3 | The gate step: the types check and the fixture replay | not started |
| 4 | The document and the example | not started |

## Module ABI

The module is built with `cargo build --release --target wasm32-unknown-unknown -p ricemath-cgt-wasm`.
It has no import. It uses the C library `capi/` for the status codes and the detail record.
Every list is a list of `f64`. A `u64`, an `i64` and each half of a `u128` (low half first) travel as
the bit pattern in an `f64` slot (`f64::from_bits`); the wrapper gives a `BigInt`. A `u32`, a count
and a flag are plain numbers. A dyadic is two slots: the numerator bits (`i64`) and the exponent.

### Exports

| Export | Meaning |
| ------ | ------- |
| `rm_cgt_wasm_args(count) -> u32` | Sizes the argument list to `count` slots and returns its address; 0 above 16777216. |
| `rm_cgt_wasm_call(function) -> i32` | Calls the function number on the argument list; returns the status. |
| `rm_cgt_wasm_result_ptr() -> u32`, `rm_cgt_wasm_result_len() -> u32` | Address and slot count of the result list. |
| `rm_cgt_wasm_error_ptr() -> u32` | Address of the 208-byte error detail record of `docs/c-api.md`. |
| `rm_cgt_wasm_function_count() -> u32` | 37. |
| `rm_cgt_wasm_function_name(function) -> u32` | Address of the terminated name; 0 for an unknown number. |
| `rm_cgt_wasm_status_name(status) -> u32` | Address of the kind name (`ok`, `invalid_input`, `no_value`, `bad_call`, ...). |
| `rm_cgt_wasm_version() -> u32` | Address of the terminated version. |

Call order: `args(count)`, write the slots at the address, `call(function)`, read the status. After
`args` or `call`, read the memory again: it can move. The result list is empty when the status is not 0.

### Status codes

0 is success. A core error gives the code of the C library (`kind + 256 * (position + 1)`; the
position is that of the argument in the parameter list of the C function; `kind` 1 is
`invalid_input`, 2 is `no_value`). `RM_CGT_WASM_BAD_CALL = 100` is a wrong count, an unknown
function number, a value that is not an integer or a flag where one is needed, or a list above
16777216 values; the detail record then has code 100.

### Functions

Notation: `u64` is one bit-pattern slot; `u128` is two; `D` is a dyadic (two slots); `[x...]` is the
rest of the list; `N` is a plain number. `W` is `D` for the mast, `D` for the temperature,
`N` left length, `N` right length, then the left points and the right points, each point `D D`
(time, value).

| No | Function | Arguments | Result |
| -- | -------- | --------- | ------ |
| 0 | `blue_red_string_value` | `[flag...]` | `D` |
| 1 | `green_tree_value` | `[N parent...]` | `u64` |
| 2 | `green_graph_value` | `[N u, N v ...]` | `u64` |
| 3 | `nim_product` | `u64 a, u64 b` | `u64` |
| 4 | `nim_square` | `u64 a` | `u64` |
| 5 | `nim_power` | `u64 a, u64 e` | `u64` |
| 6 | `nim_inverse` | `u64 a` | `u64` |
| 7 | `nim_sqrt` | `u64 a` | `u64` |
| 8 | `nim_trace` | `u64 a` | `u64` |
| 9 | `nim_order` | `u64 a` | `u64` |
| 10 | `nim_discrete_log` | `u64 base, u64 a` | `u64` |
| 11 | `nim_is_primitive` | `u64 a` | flag |
| 12 | `nim_product_128` | `u128 a, u128 b` | `u128` |
| 13 | `nim_square_128` | `u128 a` | `u128` |
| 14 | `nim_power_128` | `u128 a, u128 e` | `u128` |
| 15 | `nim_inverse_128` | `u128 a` | `u128` |
| 16 | `nim_winning_move` | `[u64 heap...]` | `found, heap, u64 size` |
| 17 | `misere_nim_is_p_position` | `[u64 heap...]` | flag |
| 18 | `moore_nim_is_p_position` | `N k, [u64 heap...]` | flag |
| 19 | `staircase_nim_winning_move` | `[u64 coin...]` | `found, step, u64 coins` |
| 20 | `lasker_nim_grundy` | `u64 n` | `u64` |
| 21 | `lasker_nim_is_p_position` | `[u64 heap...]` | flag |
| 22 | `octal_grundy` | `N out_len, [N code point...]` | `out_len` values |
| 23 | `octal_period` | `N out_len, [N code point...]` | `found, start, period`, then `out_len` values |
| 24 | `hex_grundy` | `N out_len, [N code point...]` | `out_len` values |
| 25 | `subtraction_grundy` | `N out_len, [N set...]` | `out_len` values |
| 26 | `subtraction_period` | `[N set...]` | `start, period` |
| 27 | `birthday` | `D x` | `u64` |
| 28 | `simplest_between` | `flag, D lo, flag, D hi` | `D` |
| 29 | `sign_expansion` | `D x, N out_len` | the signs (1 or -1), as many as the birthday |
| 30 | `from_sign_expansion` | `[sign...]` | `D` |
| 31 | `canonical_options` | `D x` | `has_left, has_right, D left, D right` |
| 32 | `thermograph_of_number` | `D x` | `W` |
| 33 | `thermograph` | a game tree | `W` |
| 34 | `wythoff_pair` | `u64 k` | `u64 a, u64 b` |
| 35 | `is_wythoff_p_position` | `u64 a, u64 b` | flag |
| 36 | `wythoff_winning_move` | `u64 a, u64 b` | `found, u64 a, u64 b` |

A game tree is `0 D` (a number) or `1 nl nr` followed by `nl` left trees and `nr` right trees
(depth at most 64). Function numbers follow the table above.
