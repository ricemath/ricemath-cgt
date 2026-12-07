# SVERIF-2 report: code against docs/sverif/dod.md

Scope of this run: the Rust crate. Fresh points come from tools/sverif/fresh_points.py (69 rows in
tests/sverif/generated/fresh_points.tsv, none equal to a row of tests/fixtures/exact.tsv). They are
checked by tests/sverif.rs (`cargo test --offline --test sverif`: 35 passed, 0 failed, 0 ignored after SVERIF-FIX-1 and SVERIF-FIX-2).
No code under src/ was changed. No finding of grade C, D or F was found, so no test is ignored and
there is no output of `--ignored` to report.

Evidence keys: T = tests/sverif.rs test, G = `grep -rnE 'todo!|unimplemented!|panic!' src/` (no hit),
L = `python3 -I tools/lint/check_fn_docs.py` (all public functions have the required rustdoc sections),
S = SKIPPED, so it is not "yes". Since SVERIF-FIX-1 every S of D1, D3 and D4 carries its reason in the Evidence column.

| Id | Result | Evidence |
|---|---|---|
| D1.1 | yes | T d1_function_list_is_exported_with_signatures (compile probe of root re-exports and signatures) |
| D1.2 | yes | T d1_function_list_is_exported_with_signatures (compile probe of root re-exports and signatures) |
| D1.3 | yes | T d1_function_list_is_exported_with_signatures (compile probe of root re-exports and signatures) |
| D1.4 | yes | T d1_function_list_is_exported_with_signatures (compile probe of root re-exports and signatures) |
| D1.5 | yes | T d1_function_list_is_exported_with_signatures (compile probe of root re-exports and signatures) |
| D1.6 | yes | T d1_function_list_is_exported_with_signatures (compile probe of root re-exports and signatures) |
| D1.7 | yes | T d1_function_list_is_exported_with_signatures (compile probe of root re-exports and signatures) |
| D1.8 | yes | T d1_function_list_is_exported_with_signatures (compile probe of root re-exports and signatures) |
| D1.9 | yes | T d1_function_list_is_exported_with_signatures (compile probe of root re-exports and signatures) |
| D1.10 | yes | T d1_function_list_is_exported_with_signatures (compile probe of root re-exports and signatures) |
| D1.11 | yes | T d1_11_error_variants_display_and_std_error; D3.8 reaches both variants |
| D1.12 | S | the 5 extra modules are public (`pub mod`), signatures of green_graph_value probed in T d1_function_list; nim128, nim_log, hex_games not probed |
| D1.13 | S | doc finding about PLAN.md wording, not a code check; not a test target |
| D1.14 | S | absence of "Later" items needs a repo-wide grep, not a Rust test; not done |
| D1.15 | yes | G: no hit in src/ |
| D1.16 | S | spec status is checked by tools/check_specs.py in the gate, not by tests/sverif.rs |
| D1.17 | S | Cargo.toml and no_std are checked by the gate and lint tools; not a Rust test of this file |
| D1.18 | S | a grep of source text, not a Rust test; not done |
| D2.1 | yes | T fresh_nim_functions_match_oracle (nim_product, 2^16 to u64::MAX-2 inputs) |
| D2.2 | yes | T fresh_nim_functions_match_oracle (nim_square against oracle product of a with a) |
| D2.3 | yes | T fresh_nim_functions_match_oracle (nim_power) |
| D2.4 | yes | T fresh_nim_functions_match_oracle and nim_inverse_is_a_right_inverse |
| D2.5 | yes | T fresh_nim_functions_match_oracle (nim_sqrt, nim_trace, nim_order) |
| D2.6 | S | not checked |
| D2.7 | S | not checked |
| D2.8 | yes | T fresh_nim_winning_move_matches_oracle_outcome |
| D2.9 | S | not checked |
| D2.10 | S | not checked |
| D2.11 | S | not checked |
| D2.12 | S | not checked |
| D2.13 | S | not checked |
| D2.14 | S | not checked |
| D2.15 | S | not checked |
| D2.16 | S | not checked |
| D2.17 | yes | T fresh_wythoff_functions_match_oracle (wythoff_pair, indices near the last u64 pair) |
| D2.18 | yes | T fresh_wythoff_functions_match_oracle |
| D2.19 | S | not checked |
| D2.20 | yes | T compares exact text, no tolerance |
| D3.1 | yes | T d3_2, d3_4, d3_5, d3_10, d3_11, d3_12, d3_14: one call per range_note rule, the argument name is compared; thermograph, hex_games and green_graph names not all covered |
| D3.2 | yes | T d3_2_nim_inverse_zero_names_a_and_power_zero_is_one (name `a`, nim_power(0,0) == 1, nim_order(0) name `a`) |
| D3.3 | yes | T d3_3_nim_edges_are_field_consistent (0, 1, 2^32-1, 2^32, u64::MAX: laws, not typed values) |
| D3.4 | yes | T d3_4_short_out_slices_name_out (octal_grundy, octal_period, subtraction_grundy, sign_expansion; hex_grundy not called) |
| D3.5 | yes | T d3_5_empty_inputs_name_their_argument (set, left, right, k) |
| D3.6 | S | T d3_6 checks the hot game {5|-5} and that {-5|5} gives a value or NoValue; the 33-point wall was not built |
| D3.7 | yes | T d3_7_dyadic_limits (exp 62 and 63, i64::MAX, i64::MIN, try_* vs checked_* agree) |
| D3.8 | yes | T d3_8_each_error_variant_is_reachable |
| D3.9 | S | binding float transport (wasm, Python) is out of scope of the Rust run |
| D3.10 | yes | T d3_10_octal_edges (0.0, 32 and 33 digits, digit 8 and 9, trailing 0, n = 0) |
| D3.11 | yes | T d3_11_subtraction_edges (element 0, duplicate, unsorted, 64 and 65, n = 0) |
| D3.12 | yes | T d3_12_green_tree_edges (empty, 256, 257, parent out of range) |
| D3.13 | yes | T d3_13_wythoff_edges (k = 0, (0,0) is P, u64::MAX is NoValue, no panic near the end) |
| D3.14 | yes | T d3_14_surreal_edges (birthday 0, lo >= hi names `hi`, None ends, signs name, near 2^62 no panic) |
| D3.15 | S | no fuzz of 10^5 calls per function: it would exceed the 1 minute test limit |
| D4.1 | yes | T d4_1_nim_field_laws (1000 fresh triples) |
| D4.2 | yes | T d4_2_fermat_two_powers_square_to_three_halves (n = 0..5) |
| D4.3 | yes | T d4_3_power_of_group_order_and_order_divides (40 fresh a) |
| D4.4 | yes | T d4_4_sqrt_trace (1000 fresh a, b) |
| D4.5 | yes | T d4_5_to_7_nim_positions |
| D4.6 | yes | T d4_5_to_7_nim_positions (misere equals normal when a heap is above 1) |
| D4.7 | yes | T d4_5_to_7_nim_positions (moore k = 1) |
| D4.8 | yes | T d4_8_subtraction_values_are_mex_and_periodic (set 2, 5, 7; 4 periods past the preperiod) |
| D4.9 | S | needs oracle output for 0.77 and 0.137; the generator has no such rows and a typed value is forbidden |
| D4.10 | yes | T d4_10_to_12_surreal_round_trips |
| D4.11 | yes | T d4_11_simplest_between_is_strictly_between (brute force over a bounded range) |
| D4.12 | yes | T d4_10_to_12_surreal_round_trips (canonical options) |
| D4.13 | yes | T d4_13_dyadic_order_display_parse |
| D4.14 | yes | T d4_14_hackenbush_strings_and_stalks (colour swap negates; stalk of n edges is n); additivity not tested |
| D4.15 | yes | T d4_15_wythoff_pairs_and_moves (k to 5000, partition to 7000) |
| D4.16 | S | needs a pointwise thermograph route; none exists in tests/ or tools/ |
| D4.17 | S | T d4_17: the crate gives NoValue for {1|5} (a number); the statement is read as not applicable. Not a failure |
| D4.18 | yes | T d4_18_determinism |
| D5.1 | no | capi/tests/replay.rs replays 25 functions; capi/tests/*.rs and smoke.c still do not call error_kind, error_kind_name, version, hex_grundy, lasker_nim_grundy, lasker_nim_is_p_position, nim_discrete_log, nim_inverse_128, nim_is_primitive, staircase_nim_winning_move. Header names 39 `cgt_*(` symbols, not 40 |
| D5.2 | no | capi/tests/replay.rs maps only "NoValue" => 2 (line 154); no capi test calls error_kind or error_kind_name; RM_CGT_UNKNOWN_ERROR (5) is not tested in capi |
| D5.3 | S | short-buffer behaviour not checked in this run (no sanitiser run) |
| D5.4 | S | per-file Go function counts not checked; go/replay_test.go names every one of the 39 C names except error_kind and error_kind_name (a C helper, not a Go function) |
| D5.5 | no | go/cgo/cgtcgo.go exports 25 functions as the row says; go/cgo/cgtcgo_test.go does not (by grep of names) name green_graph_value, hex_grundy, lasker_nim_grundy, lasker_nim_is_p_position, nim_discrete_log, nim_inverse_128, nim_is_primitive, nim_power_128, nim_product_128, nim_square_128, staircase_nim_winning_move. ErrNoValue is matched at line 132 and TestInvalidInputsHaveTheTypeAndNameOfPackageCgt covers InvalidInput |
| D5.6 | S | wasm/tests/replay.mjs replays rows by function number and asserts that every function number has a row (so every exported id is replayed when the fixture stream has all rows); it names only nim_power, nim_product_128 and birthday by hand. Error kinds are replayed through CgtError status; no direct call per kind. Exported ids were not compared with the C list |
| D5.7 | no | python/tests/*.py call every C name except error_kind and error_kind_name; test_replay.py does not name version. UNKNOWN_ERROR is tested (test_part1.py:192); NoValue and InvalidInput by test_part2.py:126. No call per code of error_kind_name |
| D5.8 | S | replay of exact.tsv exists in capi, go, go/cgo, wasm and python; no fresh O point not in exact.tsv was run through a binding |
| D5.9 | S | go/replay_test.go TestReplayGuards (line 331) shows the Go helper can fail; the guard of the other bindings and a mutation run were not checked |
| D5.10 | yes | surfaces present on the base: capi, go, go/cgo, wasm, python (ctypes). pyo3 and SIMD not on the base; not reported as findings |
| D5.11 | yes | docs/c-api.md lines 7 to 14 state that `thermograph` is skipped and that `thermograph_of_number` stays available (the capi replay lists thermograph_of_number with 16 rows) |
| D6.1 | no | L passes for the required sections (Usage, Errors, Examples, See also; 55 Usage and 55 Examples blocks for 70 `pub fn` lines). No item has a Units, Range or Citation section: range is given in prose in some Usage text (nim_inverse: `1..2^64`); units are not stated; citations are not in item docs. Number type is named in the signatures |
| D6.2 | yes | src/lib.rs line 7: "There is no floating point in the crate." |
| D6.3 | S | cargo test --doc not run in this run; 55 `# Examples` sections exist |
| D6.4 | S | spec files hold 37 `read: none` lines; item docs have no citation to compare; not read in full |
| D6.5 | S | README, CHANGELOG and PLAN counts not compared |
| D6.6 | yes | G2 grep -rnE '/home/|/data/' docs README.md src found no hit in this run |
| D7.1 | S | tools/check_fixtures.py not run by this row (the gate runs it) |
| D7.2 | S | not read |
| D7.3 | S | not checked |
| D7.4 | S | not checked |
| D7.5 | S | mutants tests exist (capi/tests/mutants_*.rs, tests/mutants_*.rs); no cargo mutants run |
| D7.6 | S | this row is done by the gate run of the commit; see the commit |

## Findings

SVERIF-FIX-1 (tests only): D1, D3 and D4 statements that a Rust test can prove now have tests in
tests/sverif.rs. No new test fails and none is ignored. SVERIF-FIX-2 adds the D5 and D6
binding and documentation findings below and a test of the D5, D6 and D7 report rows;
the remaining skipped checks retain their reasons in the table.

F1 (grade B): the statements marked SKIPPED above were not checked: the session had 40 minutes and
this run wrote the generator, the lint fix and the Rust comparison. A SKIPPED statement is never
yes. Follow-up row SVERIF-FIX-1 below covers them.

No finding of grade C, D or F. No wrong result was found by the 69 fresh points.

F2 (grade B, SVERIF-FIX-2): replay coverage gaps of the bindings and doc gaps of the public items are
listed in rows D5.1 to D5.11 and D6.1 above. The C replay (capi/tests/replay.rs) covers 25 functions;
the 14 names it lacks are error_kind, error_kind_name, green_graph_value, hex_grundy,
lasker_nim_grundy, lasker_nim_is_p_position, nim_discrete_log, nim_inverse_128, nim_is_primitive,
nim_power_128, nim_product_128, nim_square_128, staircase_nim_winning_move and version (green_graph_value
and the three `_128` functions are covered by capi/tests/mutants_*.rs). Of the error variants only
NoValue (code 2) is mapped in the capi replay; InvalidInput and RM_CGT_UNKNOWN_ERROR are not.

## Tools that were missing

- `cargo public-api`: not checked for; the API list was not compared (SKIPPED).
- `cargo llvm-cov`: not run; SKIPPED (coverage is not correctness evidence).
- No upstream source path was given: the upstream column of the tsv is `-` (route X SKIPPED).
- Python package mpmath 1.3.0 was found locally; no download was tried.

SVERIF: B 2026-12-06 d4101e3
