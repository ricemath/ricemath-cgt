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
