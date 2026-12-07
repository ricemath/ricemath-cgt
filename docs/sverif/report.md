# SVERIF recheck 1: code against docs/sverif/dod.md

Rechecked base `f65f23a1886e95c6b0ad135ebf1a0c41e2f65762` on 2026-12-06 after both fix rows.
Scope: Rust and the five binding surfaces named in D5. No production code or protected fixture changed.
The focused command `nice -n 10 cargo test --offline --locked -j 2 --test sverif` passed all
35 tests, zero failed and zero ignored (16.58 seconds after the recheck edits).
The existing API probe now also covers all eleven functions of the five extra specs.

Evidence keys: T = tests/sverif.rs test; R = recheck commands below; GATE = the configured gate;
S = SKIPPED, with a specific remaining proof gap. A passing property or old fixture replay does
not close a request for fresh oracle points. No ignored regression existed on this base to turn on.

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
| D1.12 | yes | T d1_function_list_is_exported_with_signatures now probes all eleven extra functions, including all four u128 operations. |
| D1.13 | no | R: PLAN Later still excludes hexadecimal games, Green graphs, logarithms and nimbers above 2^64; all have implemented specs and public module functions. Documentation mismatch, F2. |
| D1.14 | yes | R: no public short_game, loopy or quotient item in src; first-digit split rules are explicitly scoped to hex_grundy in src/octal.rs and spec/hex_games.yaml. |
| D1.15 | yes | G: no hit in src/ |
| D1.16 | yes | GATE check_specs: 14 specs, 37 functions, 37 implemented, all consistent. |
| D1.17 | yes | R Cargo.toml: empty dependencies, default std, publish=false, dual licence; src/lib.rs has cfg_attr no_std and forbid unsafe_code. GATE also builds no_std. |
| D1.18 | yes | R case-insensitive CGSuite, GPL and Numerical Recipes scan of src has zero hits; PROVENANCE retains the no-port statement. This is a source-text check, not proof of historical authorship. |
| D2.1 | yes | T fresh_nim_functions_match_oracle (nim_product, 2^16 to u64::MAX-2 inputs) |
| D2.2 | yes | T fresh_nim_functions_match_oracle (nim_square against oracle product of a with a) |
| D2.3 | yes | T fresh_nim_functions_match_oracle (nim_power) |
| D2.4 | yes | T fresh_nim_functions_match_oracle and nim_inverse_is_a_right_inverse |
| D2.5 | yes | T fresh_nim_functions_match_oracle (nim_sqrt, nim_trace, nim_order) |
| D2.6 | S | F1: gen_nim128.py exists, but its CLI writes protected tests/data/nim128.tsv. GATE replays it; fresh u128 points are still absent from fresh_points.tsv. |
| D2.7 | S | F1: gen_nim_log.py supplies logarithm and primitive checks; existing tests/nim_log.rs passes in GATE, but no fresh logarithm rows were added or replayed. |
| D2.8 | yes | T fresh_nim_winning_move_matches_oracle_outcome |
| D2.9 | yes | F1 closed: fresh oracle rows (misere_p_o, moore_p_o incl. k=0 error) replayed by T fresh_misere_moore_staircase_lasker_match_oracle. |
| D2.10 | yes | F1 closed: fresh staircase_nim_winning_move, lasker_nim_is_p_position and lasker_nim_grundy rows from gen_nim_variants.py rules replayed by T fresh_misere_moore_staircase_lasker_match_oracle. Oracle evidence only; no book table was read. |
| D2.11 | yes | F1 closed: fresh subtraction sets; values by mex (route O) and minimal (preperiod, period) by minimal_period, equal to subtraction_period_s (generator aborts otherwise); T fresh_subtraction_octal_hex_match_oracle. |
| D2.12 | yes | F1 closed: fresh random octal codes, plus 0.77, 0.137, 0.6, 0.35, and invalid codes (error:InvalidInput) replayed for values and octal_period (T fresh_subtraction_octal_hex_match_oracle). |
| D2.13 | yes | F1 closed: fresh hex codes from gen_hex_games.table (invalid codes give error:InvalidInput) replayed through hex_grundy (T fresh_subtraction_octal_hex_match_oracle). |
| D2.14 | yes | F1 closed: fresh dyadics for birthday, simplest_between (with open bounds), sign_expansion (also the too-short out error), from_sign_expansion and canonical_options match route O exactly (T fresh_surreal_functions_match_oracle). |
| D2.15 | yes | F1 closed: fresh blue-red strings match blue_red_o (the generator also checks blue_red_s) (T fresh_hackenbush_routes_and_string_sums_match_oracle). |
| D2.16 | yes | F1 closed: fresh trees (green_tree_o checked against green_tree_s) and cyclic graphs (fusion checked against move search) replayed (T fresh_hackenbush_routes_and_string_sums_match_oracle). |
| D2.17 | yes | R fresh_points.py --check: all five fresh Wythoff rows agree with mpmath 1.4.1 at 60 digits, including both sides of the last representable pair; T replays them exactly. |
| D2.18 | yes | T fresh_wythoff_functions_match_oracle |
| D2.19 | yes | F1 (R2-3): tools/sverif/fresh_points.py draws fresh nested games and writes route O (thermograph_o) walls and independent Pointwise values to fresh_points.tsv; T fresh_thermograph_rows_match_route_o and fresh_thermograph_walls_match_pointwise_evaluation compare mast, temperature and every wall point exactly. |
| D2.20 | yes | T compares exact text, no tolerance |
| D3.1 | yes | T d3_2, d3_4, d3_5, d3_10, d3_11, d3_12, d3_14: one call per range_note rule, the argument name is compared; thermograph, hex_games and green_graph names not all covered |
| D3.2 | yes | T d3_2_nim_inverse_zero_names_a_and_power_zero_is_one (name `a`, nim_power(0,0) == 1, nim_order(0) name `a`) |
| D3.3 | yes | T d3_3_nim_edges_are_field_consistent (0, 1, 2^32-1, 2^32, u64::MAX: laws, not typed values) |
| D3.4 | yes | T d3_4_short_out_slices_name_out (octal_grundy, octal_period, subtraction_grundy, sign_expansion; hex_grundy not called) |
| D3.5 | yes | T d3_5_empty_inputs_name_their_argument (set, left, right, k) |
| D3.6 | yes | F1 (R2-3): T thermograph_needing_more_than_max_points_is_no_value builds a game with 16 hot left options (oracle wall size 33, above MAX_POINTS=32) through public constructors and gets NoValue; the 15-option game (31 points) builds. T hot_games_meet_and_hidden_number_forms_are_no_value proves the minimal scaffold meeting and the hidden-number NoValue; d3_6 now requires NoValue for {-5\|5}. |
| D3.7 | yes | T d3_7_dyadic_limits (exp 62 and 63, i64::MAX, i64::MIN, try_* vs checked_* agree) |
| D3.8 | yes | T d3_8_each_error_variant_is_reachable |
| D3.9 | S | F1: wasm transports integer bit slots in f64 storage, not numeric f64 integers; Python uses integer ctypes conversion. GATE checks bit replay and Python range rejection, but the full NaN/infinity/fraction matrix was not exercised. |
| D3.10 | yes | T d3_10_octal_edges (0.0, 32 and 33 digits, digit 8 and 9, trailing 0, n = 0) |
| D3.11 | yes | T d3_11_subtraction_edges (element 0, duplicate, unsorted, 64 and 65, n = 0) |
| D3.12 | yes | T d3_12_green_tree_edges (empty, 256, 257, parent out of range) |
| D3.13 | yes | T d3_13_wythoff_edges (k = 0, (0,0) is P, u64::MAX is NoValue, no panic near the end) |
| D3.14 | yes | T d3_14_surreal_edges (birthday 0, lo >= hi names `hi`, None ends, signs name, near 2^62 no panic) |
| D3.15 | S | F1: the requested 100000 calls per public function were not run. Existing tests finish below one minute; no measured bound establishes that this larger fuzz would fit. |
| D4.1 | yes | T d4_1_nim_field_laws (1000 fresh triples) |
| D4.2 | yes | T d4_2_fermat_two_powers_square_to_three_halves (n = 0..5) |
| D4.3 | yes | T d4_3_power_of_group_order_and_order_divides (40 fresh a) |
| D4.4 | yes | T d4_4_sqrt_trace (1000 fresh a, b) |
| D4.5 | yes | T d4_5_to_7_nim_positions |
| D4.6 | yes | T d4_5_to_7_nim_positions (misere equals normal when a heap is above 1) |
| D4.7 | yes | T d4_5_to_7_nim_positions (moore k = 1) |
| D4.8 | yes | T d4_8_subtraction_values_are_mex_and_periodic (set 2, 5, 7; 4 periods past the preperiod) |
| D4.9 | S | F1 partly closed: fresh 0.77 and 0.137 values and periods match the oracle (octal_grundy_o); the sum of two independent heaps has the xor of the single-heap values, checked against octal_position_grundy_s (T octal_classics_and_independent_sum_property). Oracle evidence only: no Winning Ways table was read, so no book comparison is claimed. |
| D4.10 | yes | T d4_10_to_12_surreal_round_trips |
| D4.11 | yes | T d4_11_simplest_between_is_strictly_between (brute force over a bounded range) |
| D4.12 | yes | T d4_10_to_12_surreal_round_trips (canonical options) |
| D4.13 | yes | T d4_13_dyadic_order_display_parse |
| D4.14 | yes | F1 closed for additivity: blue_red_sum rows (independent strings, oracle sum of the string values) match the crate's sum, and T blue_red_value_of_a_string_sum_is_the_sum_of_values checks the same from the crate side. Colour swap and stalk checks from T d4_14 remain. |
| D4.15 | yes | T d4_15_wythoff_pairs_and_moves (k to 5000, partition to 7000) |
| D4.16 | yes | F1: formulas.py Pointwise and gen_fixtures.py thermo_s provide the independent route. GATE passes tests/thermograph.rs number and hot-game properties; F1 (R2-3): T fresh_thermograph_walls_match_pointwise_evaluation replays fresh Pointwise values at every wall point against the crate walls, exactly. |
| D4.17 | no | T d4_17 passes the implemented contract: hidden-number form {1|5} returns NoValue. D4.17 expects a mast; this conflicts with PLAN adjustment 3. Documentation criterion needs reconciliation, F2; no production fix in this row. |
| D4.18 | yes | T d4_18_determinism |
| D5.1 | no | F2: header has 39 exports, not the stated 40. C replay covers 25 functions; literal-call audit of capi/tests finds no nim_discrete_log, nim_is_primitive or nim_inverse_128 call. Helper/version and other extension tests do exist. |
| D5.2 | yes | GATE capi/tests/mutants_1_green_graph.rs all_error_kinds_decode_full_codes tests kinds 0..5 and 255 with positioned codes; smoke.c tests every kind name. replay.rs expected_code also handles InvalidInput (old report corrected). |
| D5.3 | S | F2: GATE runs smoke.c under address/undefined sanitizers; it checks a short sign buffer and preserves len on error. No exhaustive short/exact/canary test for every output API or required-length contract proof. |
| D5.4 | yes | R exported Go counts match: nim 4, nimfield 9, nimpos 6, octal 3, subtraction 2, surreal 5, hackenbush 3, wythoff 3, thermograph 2. Dyadic and errors exist; GATE tests the port. |
| D5.5 | yes | SVERIF-FIX-R2-5: 25 exported cgo functions match the stated surface; every one has a `cases` body in go/cgo/cgtcgo_test.go and TestAgreementWithPureGoOnEveryFixtureRow fails on a body with no fixture row. TestStatusKindsMapToDocumentedErrors executes kind 1 (InvalidInputError, ErrInvalidInput) and kind 2 (NoValueError, ErrNoValue). Kinds 3 to 5 have no input path through the 25 safe wrappers; `call` maps them to a generic status error (documented, not a defect). Extra C extensions are outside the stated surface. |
| D5.6 | yes | SVERIF-FIX-R2-5: wasm/tests/replay.mjs checks every function id and exact output bits, that each name of `functionNames` has an `f64` wrapper member, CgtError status/code for no_value and bad_call, rejection of negative, above-u64/u128, fractional, NaN, infinity and string inputs, and exact transport of 2^53+1, 2^63+1 and 2^64-1 (integer bits in f64 slots, not numeric f64). GATE runs it. |
| D5.7 | yes | SVERIF-FIX-R2-5: python/tests/test_part1.py test_every_status_kind_maps_to_its_exception runs kinds 1 to 5, 255 and positioned codes; test_runtime_names_equal_stub_names checks `__all__` against `__init__.pyi`. test_part2.py rejects NaN, infinity, fractions, negative and above-range values and returns 2^53+1, 2^63+1, 2^64-1 unrounded. |
| D5.8 | yes | SVERIF-FIX-R2-5: tests/sverif/generated/fresh_points.tsv (no row in exact.tsv) is replayed with exact text equality by go/cgo/cgtcgo_test.go TestFreshOraclePointsAgreeExactlyInPureGoAndCgo (pure Go and cgo, the 18 functions with an oracle text form, including dyadic ones), wasm/tests/replay.mjs and python/tests/test_replay.py (the 11 integer-only functions). |
| D5.9 | yes | SVERIF-FIX-R2-5: a temporary corrupted expectation (oracle XOR 1 of a fresh nim_product row) is rejected by go/cgo TestCorruptedFreshExpectationIsRejected (pure Go and cgo), wasm/tests/replay.mjs and python/tests/test_replay.py test_corrupted_fresh_expectation_is_rejected; Go TestReplayGuards and Rust replay_guard reject bad values. |
| D5.10 | yes | surfaces present on the base: capi, go, go/cgo, wasm, python (ctypes). pyo3 and SIMD not on the base; not reported as findings |
| D5.11 | yes | docs/c-api.md lines 7 to 14 state that `thermograph` is skipped and that `thermograph_of_number` stays available (the capi replay lists thermograph_of_number with 16 rows) |
| D6.1 | no | F2: check_fn_docs passes the required Usage/Errors/Examples/See also headings, but src has no Units, Range or Citation headings; prose does not establish units/range/source/type for every public item. |
| D6.2 | yes | src/lib.rs line 7: "There is no floating point in the crate." |
| D6.3 | S | F2: GATE cargo test --doc passes 57 Rust examples, zero ignored; per-public-function example coverage remains unaudited (passing examples alone does not prove that coverage). |
| D6.4 | yes | R read all spec citation blocks: 37 read:none, sources in PROVENANCE, book/paper locators missing; mpmath locator names repository routes, not an unread publication locator. No item-doc publication locator found. |
| D6.5 | no | F2: check_specs counts 37 implemented functions; root table/validation still cover the original 26. README says C exposes 25 while header has 39; CHANGELOG describes 25 as the original release. PLAN Later still excludes implemented extensions. |
| D6.6 | yes | G2 grep -rnE '/home/|/data/' docs README.md src found no hit in this run |
| D7.1 | S | F1: check_fixtures verifies all three MANIFEST entries; fresh_points.py --check regenerates 69 rows identically. Five tests/data files name their generators, but full temporary regeneration of those files was not performed. |
| D7.2 | S | F1: inspected replay/property tests in nimfield, nimpos, subtraction, octal, surreal, Hackenbush, Wythoff and thermograph: replays use oracle columns, properties use laws. Exhaustive three-test-per-module audit, including extension and binding tests, remains incomplete. |
| D7.3 | yes | R abs_diff/epsilon/tolerance scan finds only the Go exact-equality comment; inspected Rust replay and wasm replay compare all fields or bits exactly. No widened numerical tolerance found. |
| D7.4 | yes | R ignore/skip/t.Skip scan of tests, capi/tests, go, python and wasm/tests found only formatting/type directives, iterator skip and explanatory comments; no disabled test attribute or runtime skip. |
| D7.5 | yes | R cargo-mutants 27.1.0: two nim_square return-value mutants tested, both caught; unmutated baseline passes. This meets the stated one-module experiment, not an all-module mutation score. |
| D7.6 | S | F1: the full gate exited 1 at its last XLL Wine harness. Native wineserver cannot create its socket directory in the read-only runtime location, despite run-local XDG_RUNTIME_DIR. Every preceding gate stage passed; GATE GREEN was not reached. |

## Findings

F1 (grade B, open; partly resolved by SVERIF-FIX-1): all 35 active SVERIF tests pass.
The full extra-function API probe and mpmath Wythoff comparison now pass. D1 metadata checks,
D6.4 citations and D7.3/7.4 audits are closed as table entries. D7.5 is closed by two caught mutants. The remaining S entries still
lack fresh O comparisons, complete edge/property/fuzz checks or full regeneration evidence.
Passing properties and old fixtures do not close those missing checks. No ignored test existed
for F1; it is a missing-proof finding, not a known failing calculation.

F2 (grade B, open; clarified by SVERIF-FIX-2): C helper error-kind/version checks are present and
D5.2 is closed. C replay covers InvalidInput as well as NoValue; Python exceptions call both
C kind helpers indirectly. Those previous negative claims are withdrawn. The binding coverage,
fresh replay and corrupt-stream checks in D5, public-item documentation in D6.1/6.3, and count/
scope mismatches in D1.13/D4.17/D6.5 remain. No ignored test exists for these audit gaps.
The hidden-number observation agrees with the documented runtime limitation; it is not newly
classified as a wrong calculation.

Grades of inspected surfaces: Rust B, C B, pure Go B, Go cgo B, wasm B, Python ctypes B.
B reflects incomplete proof/documentation; no C, D or F numerical defect was established.
The 69 fresh rows still match Rust and regenerate identically; no production fix was made.
Follow-ups are grouped into six bounded rows in followups.md.

## Recheck commands and results

- Fresh game rows (SVERIF-FIX-R2-2): `tools/sverif/fresh_points.py` now writes 343 rows (the first 69 unchanged). They come from the oracle modules only: no value is typed. mpmath is not installed in the session that regenerated them, so the file header names no mpmath version and the 60-digit Wythoff check was not rerun; run `--check` where mpmath exists. D3.15 (100000 calls per function) stays open.

- Focused command above: 35 passed, 0 failed, 0 ignored. The strengthened report test first failed
  on obsolete follow-up keys, demonstrating that it rejects the old follow-up document.
- `python3 -I -c 'import mpmath'`: ModuleNotFoundError. The supplied isolated verification Python
  imports mpmath 1.4.1. With that interpreter, `-I tools/sverif/fresh_points.py --check` checks the
  saved rows without writing them and compares Wythoff results with 60-digit mpmath.
  Output: 69 fresh rows match; 5 mpmath checks at 60 digits. A corrupted temporary stream
  is rejected with fresh oracle rows differ; the saved generated data stays unchanged.
- `python3 -I tools/check_fixtures.py`: 3 files match MANIFEST (also in GATE).
- `python3 -I tools/check_specs.py`: 14 specs, 37 functions, 37 implemented, all consistent.
- `python3 -I tools/lint/check_fn_docs.py`: all public functions have required rustdoc sections;
  this narrower check does not establish D6.1.
- Literal `rg` audits: stubs, public Later names, source attribution names, Go exports, C header
  exports, spec citations, README/CHANGELOG counts, test tolerances and ignore/skip markers.
  The relevant counts and remaining limitations are recorded per table row.
- `cargo public-api --version`: unavailable, no such command. Compile probes cover the named API;
  an exhaustive public-api diff remains SKIPPED, F1.
- `cargo llvm-cov --version`: 0.9.1 available; coverage collection not run. Coverage is optional
  diagnostic evidence and does not substitute for exact comparisons.
- `CARGO_NET_OFFLINE=true cargo mutants --file src/nim.rs --re 'replace nim_square'
  --output target/sverif-mutation --jobs 1 --jobserver-tasks 2 --timeout 30
  --build-timeout 120 -C=--offline -C=--locked -C=-j2 -- --test nim`: baseline passes;
  2 mutants tested in 60 seconds, 2 caught, none surviving. Temporary copies only, no in-place mutation.
- No external game-engine source was supplied or fetched. The generated upstream column stays
  `-`; route X is now checked for Wythoff via mpmath, and remains unavailable for other functions.
- Full gate: exit 1 at its final XLL Windows UDF harness; no `GATE GREEN` line.
  Used run-local TMPDIR and XDG_CACHE_HOME. A run-local `target/sverif-bin/find` selects native
  find through PATH because the environment shim truncates NUL-separated filenames. This
  resolved the earlier Perl filename error without changing the gate or skipping a step.
  Preceding stages passed: Rust workspace/no_std/doctests and cross builds, 121 C smoke checks,
  Go race tests and cross builds, Perl checks, 2331 wasm exact-bit rows, 104 Python tests,
  MATLAB replay with zero differences, 2331 Excel rows, and XLL builds/static checks.
  The final harness fails with `wineserver: mkdir` and `Read-only file system`. The gate already
  sets a run-local XDG_RUNTIME_DIR with owner-only permissions; direct attempts with native
  Wine client/server and the identical harness also fail. No system path or gate code was changed.
  D7.6 remains SKIPPED for this environment; rerun the unchanged gate where Wine can create
  its socket directory. Passing prior stages does not satisfy the full-gate criterion.

## C binding coverage and buffer proofs (fix R2-4)

- **Export audit.** `every_header_export_has_an_executed_test` in `capi/tests/replay.rs` parses the 39 exports of
  `capi/include/ricemath_cgt.h` and names, for each one, the executed test that calls it (the replay, the
  `mutants_*` tests or `smoke.c`).
- **Oracle values.** `oracle_three_arithmetic_exports` checks `rm_cgt_nim_discrete_log`, `rm_cgt_nim_is_primitive` and
  `rm_cgt_nim_inverse_128` against the generated rows of `tests/data/nim_log.tsv` and `tests/data/nim128.tsv`,
  including the error status codes.
- **Replay rejection.** `oracle_replay_rejects_a_corrupted_stream` changes the expected value in memory only (the
  data files are never edited). The correct stream passes and the corrupted stream fails.
- **Buffer contract (as the code behaves).** `rm_cgt_sign_expansion` needs `out_len` of at least the birthday of `x`.
  A shorter buffer, including length 0, gives status 513, writes nothing and leaves `*len` unchanged. The Grundy
  calls (`subtraction_grundy`, `octal_grundy`, `hex_grundy`, `octal_period`) take `out_len` as the count of values
  wanted; any count, including 0, is valid and exactly `out_len` entries are written. `buffer_contract` in
  `capi/tests/smoke.c` shows with canaries that no entry outside the written range changes. The gate runs it under
  address and undefined-behaviour sanitizers.

SVERIF: B 2026-12-06 f65f23a1886e95c6b0ad135ebf1a0c41e2f65762
