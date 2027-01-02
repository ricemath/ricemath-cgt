# Blood library performance

This page is for the developers of the Blood port. It holds the invocation, coverage and baseline.

## Invocation

Run from `blood/`, with `BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1`, `ulimit -v 8388608` and `nice -n 10`:

- `blood bench --samples 5 --save before` saves the baseline in `.blood/bench/` (ignored by git).
- `blood bench --compare before` compares a later run with it.
- The gate only runs `blood check` on `blood/bench/`. It runs no benchmark and compares no time.

## Environment

- Compiler: `blood 0.0.25`.
- Operating system: Linux 7.0 (`uname -sr`).
- Processor architecture: x86_64.
- Line samples were not available (`perf_event_paranoid` is 4), so `blood profile --lines` was not run.
  `blood profile ENTRY` needs an entry with no parameters; it was not run on a `bench_` function.

## Coverage

17 benchmarks (fewer than 40). Inputs are cases of `examples/blood_table.rs`, or the example inputs.
Functions with no benchmark yet: the octal, subtraction_grundy, hackenbush, surreal, thermograph,
nimfield `nim_order` and `nim_discrete_log`, `moore_nim_is_p_position`, `staircase_nim_winning_move`,
`lasker_nim_is_p_position`, `wythoff_winning_move`, `nim_inverse_128`, `nim_power_128` and the other
`Dyadic` functions (they need list or text inputs).

Unchanged replay coverage: see the gate output `compared lines:`. No `Not ported` entry exists.

## Baseline before edits (median ns per iteration, two runs)

| Benchmark | Run 1 | Run 2 | Note |
|---|---|---|---|
| nim_product | 24651 | 20340 | range 20340 to 24651 |
| nim_square | 10539 | 13431 | range 10539 to 13431 |
| nim_power | 1349215 | 1347183 | |
| nim_inverse | 1349302 | 1703394 | range 1.35 to 1.70 ms |
| nim_sqrt | 844867 | 1093778 | range 0.84 to 1.09 ms |
| nim_trace | 669289 | 845090 | range 0.67 to 0.85 ms |
| nim_is_primitive | 4466248 | 5671768 | range 4.5 to 5.7 ms |
| nim_product_128 | 41874 | 53632 | range 41.9 to 53.6 us |
| nim_square_128 | 40203 | 40241 | |
| wythoff_pair | 3411.0 | 4367.4 | range 3.4 to 4.4 us |
| is_wythoff_p_position | 3152.2 | 7845.3 | range 3.2 to 7.8 us |
| subtraction_period | 486.5 | 488.2 | |
| dyadic_new, dyadic_checked_add, lasker_nim_grundy, misere_nim_is_p_position, nim_winning_move | 2 to 6 | 2 to 6 | about 2 to 6 ns: the compiler probably folds these |

Investigate first: `nim_is_primitive`, `nim_inverse`, `nim_power`, `nim_sqrt` and `nim_trace` (above 0.5 ms each).

## Retained change 1: zero shortcut in `nim_mul_bits`

`nim_mul_bits` returns 0 at once when an operand is 0. The nim product with 0 is 0, so the integer
result is unchanged. The recursion makes many calls with a zero operand (for example the product
with `1 << (h - 1)` of a zero high half). No float operation is involved and no signature changed.

Median ns per iteration, same computer, two runs after the change (run 1 and run 2 differ by less than 2 %):

| Benchmark | Before | After |
|---|---|---|
| nim_product | 8004 | 4138 to 4143 |
| nim_square | 8164 | 4674 to 4683 |
| nim_power | 1018928 | 651599 to 653000 |
| nim_inverse | 1019716 | 304797 to 305226 |
| nim_sqrt | 506356 | 316833 to 317940 |
| nim_trace | 510791 | 317949 to 318074 |
| nim_is_primitive | 3457822 | 193324 to 193651 |
| nim_product_128 | 32284 | 1554 |
| nim_square_128 | 24232 | 1031 to 1033 |

The baseline of this section was measured again with `blood bench --samples 5 --save before` on
the unchanged code, because no saved baseline existed. `--compare` reports a checksum difference
for the benchmarks that add a result per iteration: the iteration count rose, so the sum rose.
Replay (`compared lines: 629`) and `blood test` (106 passed) are unchanged.

Not tried (budget of this run): buffer reuse, `@inline` hints and the Blood-feature refactorings.
Untouched modules: dyadic, error, hackenbush, nimpos, octal, subtraction, surreal, thermograph,
wide, wythoff. `blood profile --alloc` was not run; the code allocates nothing.
