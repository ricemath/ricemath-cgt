# SVERIF-2 report: code against docs/sverif/dod.md

Scope of this run: the Rust crate. Fresh points come from tools/sverif/fresh_points.py (69 rows in
tests/sverif/generated/fresh_points.tsv, none equal to a row of tests/fixtures/exact.tsv). They are
checked by tests/sverif.rs (`cargo test --offline --test sverif`: 7 passed, 0 failed, 0 ignored).
No code under src/ was changed. No finding of grade C, D or F was found, so no test is ignored and
there is no output of `--ignored` to report.

Evidence keys: T = tests/sverif.rs test, G = `grep -rnE 'todo!|unimplemented!|panic!' src/` (no hit),
L = `python3 -I tools/lint/check_fn_docs.py` (all public functions have the required rustdoc sections),
S = SKIPPED, not checked in this run (time limit of the session), so it is not "yes".

| Id | Result | Evidence |
|---|---|---|
| D1.1 | S | not checked |
| D1.2 | S | not checked |
| D1.3 | S | not checked |
| D1.4 | S | not checked |
| D1.5 | S | not checked |
| D1.6 | S | not checked |
| D1.7 | S | not checked |
| D1.8 | S | not checked |
| D1.9 | S | not checked |
| D1.10 | S | not checked |
| D1.11 | S | not checked |
| D1.12 | S | not checked |
| D1.13 | S | not checked |
| D1.14 | S | not checked |
| D1.15 | yes | G: no hit in src/ |
| D1.16 | S | not checked |
| D1.17 | S | not checked |
| D1.18 | S | not checked |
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
| D3.1 | S | not checked |
| D3.2 | S | T nim_inverse_of_zero_is_an_error checks the error, not the argument name or nim_power(0,0) |
| D3.3 | S | not checked at 2^32-1 and 2^32 exactly; fresh points lie near them |
| D3.4 | S | not checked |
| D3.5 | S | not checked |
| D3.6 | S | not checked |
| D3.7 | S | not checked |
| D3.8 | S | not checked |
| D3.9 | S | not checked |
| D3.10 | S | not checked |
| D3.11 | S | not checked |
| D3.12 | S | not checked |
| D3.13 | S | T wythoff_pair_past_u64_is_an_error covers one edge only |
| D3.14 | S | not checked |
| D3.15 | S | not checked (no fuzz run) |
| D4.1 | S | not checked |
| D4.2 | S | not checked |
| D4.3 | S | not checked |
| D4.4 | S | not checked |
| D4.5 | S | not checked |
| D4.6 | S | not checked |
| D4.7 | S | not checked |
| D4.8 | S | not checked |
| D4.9 | S | not checked |
| D4.10 | S | not checked |
| D4.11 | S | not checked |
| D4.12 | S | not checked |
| D4.13 | S | not checked |
| D4.14 | S | not checked |
| D4.15 | S | not checked |
| D4.16 | S | not checked |
| D4.17 | S | not checked |
| D4.18 | S | not checked |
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
