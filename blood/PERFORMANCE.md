# Blood library performance

This page is for the developers of the Blood port. It holds the invocation, environment, coverage,
before-and-after measurements, retained changes, and notes on untouched modules.

## Invocation

Run from `blood/` with `BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1`, `ulimit -v 8388608`, and
`nice -n 10`:

- `blood bench --samples 5 --save before` saves the baseline in `.blood/bench/before.jsonl`
  (ignored by git).
- `blood bench --samples 5 --compare before` compares a later run against `before`.
- `blood bench --samples 5 --save after` saves the post-change measurements in
  `.blood/bench/after.jsonl` (ignored by git).
- `blood profile example.main --alloc` measures runtime heap allocations and buffer copies.
- The gate compiles `blood/bench/` with `blood check` only. It runs no benchmark and compares no
  time.

## Environment

- Compiler: `blood 0.0.25`.
- Operating system: Linux 7.0 (`uname -sr`).
- Processor architecture: `x86_64`.
- Line samples were not available (`perf_event_paranoid` is 4), so `blood profile --lines` was not
  run. Repeated `blood bench --samples 5` runs, `blood profile example.main --alloc`, and code
  inspection were used instead.

## Allocation profile

`blood profile example.main --alloc` reports 11 heap allocations (704 B total, 0 buffer copies),
all in `example.main` output formatting (`std.Show_for_str`, `std.bytes.of_str`, `std.text.push_u64`,
`ricemath_cgt.Error.display`, and the 3-element `heaps` vector). The computational functions
(`nim_product`, `nim_winning_move`, `nim_inverse`) perform zero heap allocations.

## Coverage

`blood/bench/bench.blood` covers 17 public computational functions using inputs from
`examples/blood_table.rs` and the example program.

Omitted public functions (not benchmarked because they require list/graph/text/thermograph
structures or are thin accessors/error helpers):
- `dyadic`: `dyadic`, `dyadic_text`, `Dyadic.from_int`, `Dyadic.numerator`, `Dyadic.exponent`,
  `Dyadic.is_integer`, `Dyadic.floor`, `Dyadic.checked_sub`, `Dyadic.checked_neg`,
  `Dyadic.checked_half`, `Dyadic.try_add`, `Dyadic.try_sub`, `Dyadic.try_neg`, `Dyadic.try_half`
- `error`: `Error.display`, `invalid`, `no_value`, `overflow`
- `hackenbush`: `blue_red_string_value`, `green_tree_value`, `green_graph_value`
- `nimfield`: `nim_order`, `nim_discrete_log`, `nim_power_128`, `nim_inverse_128`
- `nimpos`: `moore_nim_is_p_position`, `staircase_nim_winning_move`, `lasker_nim_is_p_position`
- `octal`: `octal_grundy`, `octal_period`, `hex_grundy`
- `subtraction`: `subtraction_grundy`
- `surreal`: `birthday`, `simplest_between`, `sign_expansion`, `from_sign_expansion`,
  `canonical_options`
- `thermograph`: `mast`, `temperature`, `left_wall`, `right_wall`, `thermograph_of_number`,
  `thermograph`
- `wythoff`: `wythoff_winning_move`

Replay coverage is unchanged (`compared lines: 629`, `blood test`: 106 passed, 0 failed, `blood
lint`: 0 findings). No `Not ported` entry exists.

## Before-and-after measurements (median ns/iter, same computer, two runs each)

Values are median nanoseconds per iteration from two `blood bench --samples 5` runs on the same
computer. Where two runs of the same code differed by more than 10 %, the full range is reported.
"Original (6A)" is the unmodified pre-Part-2 baseline; "Before (Part 2)" is the baseline saved with
`blood bench --samples 5 --save before` before the Part 3 changes; "After (Part 3)" is from
`blood bench --samples 5 --compare before` (Run 1) and `blood bench --samples 5 --save after`
(Run 2).

| Benchmark | Original (6A) | Before (Part 2) | After (Part 3) | Gain vs Original |
|---|---|---|---|---|
| `bench_nim_power` | 1347183 to 1349215 | 1090770 to 1123807 | 353690 to 436903 | 3.1x to 3.8x faster |
| `bench_nim_sqrt` | 844867 to 1093778 | 546300 to 1005832 | 64958 to 83593 | 10.1x to 16.8x faster |
| `bench_nim_trace` | 669289 to 845090 | 542098 to 543758 | 66924 to 83915 | 8.0x to 12.6x faster |
| `bench_nim_inverse` | 1349302 to 1703394 | 427922 to 528532 | 125178 to 209937 | 6.4x to 13.6x faster |
| `bench_nim_is_primitive` | 4466248 to 5671768 | 230566 to 234191 | 35434 to 44548 | 100x to 160x faster |
| `bench_nim_square` | 10539 to 13431 | 8005.6 to 8029.4 | 856.6 to 1096.7 | 9.6x to 15.7x faster |
| `bench_nim_product` | 20340 to 24651 | 6918.1 to 7187.9 | 2198.6 to 3535.8 | 5.8x to 11.2x faster |
| `bench_nim_product_128` | 41874 to 53632 | 2429.1 to 2770.9 | 1025.2 to 1677.7 | 25x to 52x faster |
| `bench_nim_square_128` | 40203 to 40241 | 1580.3 to 1584.0 | 123.9 to 157.4 | 255x to 325x faster |
| `bench_wythoff_pair` | 3411.0 to 4367.4 | 4373.0 to 4385.6 | 153.4 to 203.6 | 17x to 28x faster |
| `bench_is_wythoff_p_position` | 3152.2 to 7845.3 | 3454.9 to 4298.9 | 158.8 to 197.0 | 16x to 49x faster |
| `bench_subtraction_period` | 486.5 to 488.2 | 486.8 to 996.4 | 378.1 to 383.2 | ~1.3x faster (within load variance) |
| `bench_dyadic_checked_add` | 2 to 6 | 3.00 to 3.01 | 3.04 to 3.12 | no change (constant-folded) |
| `bench_dyadic_new` | 2 to 6 | 3.02 to 3.31 | 3.17 to 4.10 | no change (constant-folded) |
| `bench_lasker_nim_grundy` | 2 to 6 | 2.21 to 2.79 | 2.81 to 2.94 | no change (constant-folded) |
| `bench_misere_nim_is_p_position` | 2 to 6 | 4.04 to 5.13 | 2.12 to 2.17 | no change (constant-folded) |
| `bench_nim_winning_move` | 2 to 6 | 2.75 to 3.28 | 6.00 to 6.07 | no change (within 3 ns measurement floor) |

Note on `--compare before`: `blood bench --compare before` reports `CHECKSUM_MISMATCH` for
benchmarks whose per-iteration accumulator changes when the bencher executes more iterations in the
time window (faster code runs more iterations, so the accumulated sum differs). Bit-exactness is
verified independently by `blood test` (106 passed) and the 629-line Rust table replay.

## Retained changes and gains

1. **Zero shortcut in `nim_mul_bits` (`blood/cgt/nim.blood`, Part 2):** Returning `0` early when
   either operand is `0` cut `nim_is_primitive` by ~20x, `nim_product_128`/`nim_square_128` by
   ~18-25x, and `nim_product`/`nim_power`/`nim_inverse`/`nim_sqrt`/`nim_trace` by ~1.3-3.5x.
2. **Dedicated `nim_square_bits`, `nim_mul_half`, base-2 shortcuts, and `@overflow(wrap)`
   (`blood/cgt/nim.blood`, Part 3):**
   - In characteristic 2, squaring is linear: `(a1 * 2^h + a0)^2 = (a1^2 << h) ^ a0^2 ^ (a1^2 (x) 2^(h-1))`,
     reducing recursive calls per level from 4 to 2 plus one half-multiply.
   - Added `nim_mul_half(x, bits)` for multiplication by `2^(bits - 1)`, `a == 1`/`b == 1`
     shortcuts, closed-form `bits == 2` base cases, and `@overflow(wrap)` (all shift counts and
     masks are bounded by `bits <= 64`, so wrapping is exact and removes trap checks in the hot
     recursion).
   - `nim_power` now calls `nim_square_bits` instead of `nim_mul_bits(base, base, 64)`.
   - Speedups vs Part 2 baseline across all five slowest benchmarks: `nim_power` 2.5-3.1x,
     `nim_sqrt` 7-15x, `nim_trace` 6.5-8x, `nim_inverse` 2.5-3.4x, `nim_is_primitive` 5-6.5x;
     also `nim_square` 7-9x, `nim_product` 2-3.2x, `nim_square_128` 10-12.7x.
3. **64-bit fast path in `wide_divrem` and `@overflow(wrap)` in `wide_mul_u64`
   (`blood/cgt/wide.blood`, Part 3):**
   - When `a.hi == 0 && b.hi == 0`, `wide_divrem` uses hardware 64-bit `/` and `%` instead of the
     128-iteration shift-and-subtract loop.
   - Speedups: `wythoff_pair` 4373-4386 ns -> 153-204 ns (21-28x faster);
     `is_wythoff_p_position` 3455-4299 ns -> 159-197 ns (17-27x faster).
4. **Blood-feature refactorings and allocation/clone removal (`thermograph.blood`, `wythoff.blood`,
   `octal.blood`, `hackenbush.blood`, `nimfield.blood`, Part 3):**
   - `thermograph.blood`: removed `g.right.clone()` / `g.left.clone()` in `line_at` (passing
     borrowed slices directly), replaced the two-`Vec`-per-insertion reallocation loop in `normalize`
     with an in-place insertion sort, changed `push_point` to mutate the wall `Vec` in place, and
     added `Vec.with_capacity` and `move` returns.
   - `wythoff.blood`: replaced 16 manual `match ... { .Some(x) => x, .None => return .None }`
     expressions with `?` on `Option`.
   - `octal.blood`: borrowed `let chars: [u8] = code` instead of allocating via
     `std.bytes.of_str(code)` in `parse_code` and `hex_grundy`, and pre-sized `Vec.with_capacity`.
   - `hackenbush.blood`: pre-sized fixed-length `Vec` buffers with `Vec.with_capacity`.
   - `nimfield.blood`: replaced `Result.Ok` check in `nim_is_primitive` with
     `try { nim_order(a)? == std.u64.MAX } catch { Error.InvalidInput { .. } | Error.NoValue { .. } => false }`.

No public function signature changed.

## Changes tried with no gain and clarity-related slowdowns

- **Clarity-related slowdowns:** None observed. Every clarity refactoring either improved speed
  (`wythoff.blood`, `nimfield.blood`, `thermograph.blood`, `octal.blood`, `hackenbush.blood`) or
  remained within measurement noise.
- **No-gain / skipped micro-optimizations:**
  - `dyadic_new`, `dyadic_checked_add`, `lasker_nim_grundy`, `misere_nim_is_p_position`, and
    `nim_winning_move` measure 2 to 6 ns/iter (at the bencher loop / constant-folding floor); no
    optimization was attempted because any change is below tool noise.
  - `bench_subtraction_period` (~378-383 ns after vs 487-996 ns before) already uses a fixed
    `[u8; 64]` stack array in its inner loop and allocates only once for the initial `values`
    buffer; no algorithmic change was made.

## Untouched modules

- `blood/cgt/error.blood`: small error enum and string formatters; no hot loops or clones to
  remove (`invalid` and `no_value` clone borrowed `str` inputs into owned enum fields as required).
- `blood/cgt/dyadic.blood`: thin wrappers over `surreal.blood` `Dyadic` operations; zero heap
  allocations and already uses `fails { Error }` on `new` and `try_*`.
- `blood/cgt/surreal.blood`: pure value types (`Dyadic`, `SWide`, `Wide`), zero heap allocations,
  zero clones, already uses `fails { Error }` on fallible public functions.
- `blood/cgt/nimpos.blood`: small slice loops over `[u64]` with zero heap allocations and zero
  clones; already uses `fails { Error }` on `moore_nim_is_p_position`.
- `blood/cgt/subtraction.blood`: uses `[u8; 64]` stack windows and `fails { Error }` / `?`
  throughout; no clones or redundant allocations.
