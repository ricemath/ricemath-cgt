# Benchmarks and SIMD candidates

## Choice of batch functions

No function of this library is chosen for a batch call. The decision is "none".

## Reason

The library works on whole numbers and exact values: nimbers, Sprague-Grundy values, nim
positions, Wythoff positions, Hackenbush strings, dyadic rationals and surreal numbers, and
thermographs. Every result is exact integer arithmetic. The library has no plain function
that takes `f64` values for each row of a table and returns an `f64`. The `f64` and `f32` forms
only round one exact result, at the end (see `src/number.rs`). A batch call that loops over
a slice of `f64` would have no plain function to repeat.

So this page has no list of chosen functions, and no `_batch` function is added to the Rust,
C or Python interface.

## SIMD candidates

| Function | SIMD candidate | Reason |
| --- | --- | --- |
| (none chosen) | not applicable | The library has no plain `f64` function for a table row. |

This run measured no speed, so this page states none. No SIMD kernel is written.
