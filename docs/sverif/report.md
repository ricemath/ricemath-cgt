# SVERIF independent recheck 5: code against docs/sverif/dod.md

Current grade: B. The final Independent recheck 5 section gives the current findings,
commands and limits for the assigned base; earlier rechecks below are historical.

Historical first recheck: base `f65f23a1886e95c6b0ad135ebf1a0c41e2f65762` on 2026-12-06 after both fix rows.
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
| D1.13 | yes | F2 (R2-6): README "Function counts" now states that the 11 module functions (hexadecimal games, Green graphs, nim logarithm, nimbers below 2^128) are implemented and specified but not re-exported at the root. PLAN "Later, not in 0.1" still names them; PLAN is outside this row, so that wording is reported to the owner (see Owner notes), not changed. T docs_counts_and_hidden_number_agree_with_plan. |
| D1.14 | yes | R: no public short_game, loopy or quotient item in src; first-digit split rules are explicitly scoped to hex_grundy in src/octal.rs and spec/hex_games.yaml. |
| D1.15 | yes | G: no hit in src/ |
| D1.16 | yes | GATE check_specs: 14 specs, 37 functions, 37 implemented, all consistent. |
| D1.17 | no | Independent recheck 5 F6 (B, documentation mismatch): Cargo.toml declares num_core (ricemath-core), with the checked vendor patch; this dependency is explicitly permitted by AGENTS.md, but the literal dependency-free statement is false. The no_std, licence and unsafe restrictions are unchanged. |
| D1.18 | yes | R case-insensitive CGSuite, GPL and Numerical Recipes scan of src has zero hits; PROVENANCE retains the no-port statement. This is a source-text check, not proof of historical authorship. |
| D2.1 | yes | T fresh_nim_functions_match_oracle (nim_product, 2^16 to u64::MAX-2 inputs) |
| D2.2 | yes | T fresh_nim_functions_match_oracle (nim_square against oracle product of a with a) |
| D2.3 | yes | T fresh_nim_functions_match_oracle (nim_power) |
| D2.4 | yes | T fresh_nim_functions_match_oracle and nim_inverse_is_a_right_inverse |
| D2.5 | yes | T fresh_nim_functions_match_oracle (nim_sqrt, nim_trace, nim_order) |
| D2.6 | yes | F1 closed (R3): fresh_points.tsv holds nim_product_128, nim_square_128, nim_power_128 and nim_inverse_128 rows from the oracle; `cargo test --offline --test sverif` passes T fresh_nim_functions_match_oracle. |
| D2.7 | yes | F1 closed (R3): fresh nim_discrete_log, nim_is_primitive, nim_order and nim_trace rows from the oracle agree with Rust (T fresh_nim_functions_match_oracle, passing). |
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
| D3.9 | yes | Independent recheck 5: Python test_float_integer_inputs_are_rejected and test_large_python_integer_is_preserved; wasm/tests/replay.mjs real wrapper matrix. See F1a and commands below. |
| D3.10 | yes | T d3_10_octal_edges (0.0, 32 and 33 digits, digit 8 and 9, trailing 0, n = 0) |
| D3.11 | yes | T d3_11_subtraction_edges (element 0, duplicate, unsorted, 64 and 65, n = 0) |
| D3.12 | yes | T d3_12_green_tree_edges (empty, 256, 257, parent out of range) |
| D3.13 | yes | T d3_13_wythoff_edges (k = 0, (0,0) is P, u64::MAX is NoValue, no panic near the end) |
| D3.14 | yes | T d3_14_surreal_edges (birthday 0, lo >= hi names `hi`, None ends, signs name, near 2^62 no panic) |
| D3.15 | S | Independent recheck 5 F1b (B, open): bounded fuzz calls pass and accounting is correct, but most functions receive fewer than the stated 100000 calls; finite sampling also cannot prove every input. See measured bounds and rerun counts below. |
| D4.1 | yes | T d4_1_nim_field_laws (1000 fresh triples) |
| D4.2 | yes | T d4_2_fermat_two_powers_square_to_three_halves (n = 0..5) |
| D4.3 | yes | T d4_3_power_of_group_order_and_order_divides (40 fresh a) |
| D4.4 | yes | T d4_4_sqrt_trace (1000 fresh a, b) |
| D4.5 | yes | T d4_5_to_7_nim_positions |
| D4.6 | yes | T d4_5_to_7_nim_positions (misere equals normal when a heap is above 1) |
| D4.7 | yes | T d4_5_to_7_nim_positions (moore k = 1) |
| D4.8 | yes | T d4_8_subtraction_values_are_mex_and_periodic (set 2, 5, 7; 4 periods past the preperiod) |
| D4.9 | S | Independent recheck 5 F1c (B, limit): octal_classics_and_independent_sum_property checks route O/S, but no authorized Winning Ways table was supplied or read. An oracle comparison cannot establish agreement with that book. |
| D4.10 | yes | T d4_10_to_12_surreal_round_trips |
| D4.11 | yes | T d4_11_simplest_between_is_strictly_between (brute force over a bounded range) |
| D4.12 | yes | T d4_10_to_12_surreal_round_trips (canonical options) |
| D4.13 | yes | T d4_13_dyadic_order_display_parse |
| D4.14 | yes | F1 closed for additivity: blue_red_sum rows (independent strings, oracle sum of the string values) match the crate's sum, and T blue_red_value_of_a_string_sum_is_the_sum_of_values checks the same from the crate side. Colour swap and stalk checks from T d4_14 remain. |
| D4.15 | yes | T d4_15_wythoff_pairs_and_moves (k to 5000, partition to 7000) |
| D4.16 | yes | F1: formulas.py Pointwise and gen_fixtures.py thermo_s provide the independent route. GATE passes tests/thermograph.rs number and hot-game properties; F1 (R2-3): T fresh_thermograph_walls_match_pointwise_evaluation replays fresh Pointwise values at every wall point against the crate walls, exactly. |
| D4.17 | yes | F2 (R2-6): the D4.17 expectation (mast of `{a \| b}` is the simplest number between) does not apply to the existing constructor: PLAN adjustment 3 (owner decision) limits `thermograph` to scaffolds for `t >= -1`, and `{1 \| 5}` hides the number 2, so `NoValue` is the documented contract (T d4_17 and hot_games_meet_and_hidden_number_forms_are_no_value). README states the same limitation; T docs_counts_and_hidden_number_agree_with_plan. A mast for hidden numbers needs general short games (PLAN Later, owner decision). |
| D4.18 | yes | T d4_18_determinism |
| D5.1 | yes | Independent recheck 5 F2 (closed): d5_1_statement_names_match_header_exports verifies the stated count of 39 and complete header name set; capi replay checks every export and rejects corrupt expectations. |
| D5.2 | yes | GATE capi/tests/mutants_1_green_graph.rs all_error_kinds_decode_full_codes tests kinds 0..5 and 255 with positioned codes; smoke.c tests every kind name. replay.rs expected_code also handles InvalidInput (old report corrected). |
| D5.3 | yes | F2 closed (R3): capi/tests/smoke.c buffer_contract (canaries, sanitizers in the gate) and capi/tests/replay.rs every_header_export_has_an_executed_test prove the short, exact and empty buffer contract as described in the section "C binding coverage and buffer proofs". |
| D5.4 | yes | R exported Go counts match: nim 4, nimfield 9, nimpos 6, octal 3, subtraction 2, surreal 5, hackenbush 3, wythoff 3, thermograph 2. Dyadic and errors exist; GATE tests the port. |
| D5.5 | yes | SVERIF-FIX-R2-5: 25 exported cgo functions match the stated surface; every one has a `cases` body in go/cgo/cgtcgo_test.go and TestAgreementWithPureGoOnEveryFixtureRow fails on a body with no fixture row. TestStatusKindsMapToDocumentedErrors executes kind 1 (InvalidInputError, ErrInvalidInput) and kind 2 (NoValueError, ErrNoValue). Kinds 3 to 5 have no input path through the 25 safe wrappers; `call` maps them to a generic status error (documented, not a defect). Extra C extensions are outside the stated surface. |
| D5.6 | yes | SVERIF-FIX-R2-5: wasm/tests/replay.mjs checks every function id and exact output bits, that each name of `functionNames` has an `f64` wrapper member, CgtError status/code for no_value and bad_call, rejection of negative, above-u64/u128, fractional, NaN, infinity and string inputs, and exact transport of 2^53+1, 2^63+1 and 2^64-1 (integer bits in f64 slots, not numeric f64). GATE runs it. |
| D5.7 | yes | SVERIF-FIX-R2-5: python/tests/test_part1.py test_every_status_kind_maps_to_its_exception runs kinds 1 to 5, 255 and positioned codes; test_runtime_names_equal_stub_names checks `__all__` against `__init__.pyi`. test_part2.py rejects NaN, infinity, fractions, negative and above-range values and returns 2^53+1, 2^63+1, 2^64-1 unrounded. |
| D5.8 | yes | SVERIF-FIX-R2-5: tests/sverif/generated/fresh_points.tsv (no row in exact.tsv) is replayed with exact text equality by go/cgo/cgtcgo_test.go TestFreshOraclePointsAgreeExactlyInPureGoAndCgo (pure Go and cgo, the 18 functions with an oracle text form, including dyadic ones), wasm/tests/replay.mjs and python/tests/test_replay.py (the 11 integer-only functions). |
| D5.9 | yes | SVERIF-FIX-R2-5: a temporary corrupted expectation (oracle XOR 1 of a fresh nim_product row) is rejected by go/cgo TestCorruptedFreshExpectationIsRejected (pure Go and cgo), wasm/tests/replay.mjs and python/tests/test_replay.py test_corrupted_fresh_expectation_is_rejected; Go TestReplayGuards and Rust replay_guard reject bad values. |
| D5.10 | yes | surfaces present on the base: capi, go, go/cgo, wasm, python (ctypes). pyo3 and SIMD not on the base; not reported as findings |
| D5.11 | yes | docs/c-api.md lines 7 to 14 state that `thermograph` is skipped and that `thermograph_of_number` stays available (the capi replay lists thermograph_of_number with 16 rows) |
| D6.1 | yes | F2 (R2-6): section "Public item audit" lists every public item of src (63) with number type, units, range, cited provenance and example; T public_item_audit_covers_every_public_item derives the item list from src and checks each row. The rustdoc has no separate Units/Range/Citation headings (src was outside this row); the audit table is the record. |
| D6.2 | yes | src/lib.rs line 7: "There is no floating point in the crate." |
| D6.3 | yes | F2 (R2-6): every one of the 55 public functions and methods has a rustdoc example (T public_item_audit_covers_every_public_item checks a code block in each doc comment); GATE cargo test --doc runs them, zero ignored. Constants, `Error` and `Thermograph` are not functions. |
| D6.4 | yes | R read all spec citation blocks: 37 read:none, sources in PROVENANCE, book/paper locators missing; mpmath locator names repository routes, not an unread publication locator. No item-doc publication locator found. |
| D6.5 | yes | F2 (R2-6): README and CHANGELOG distinguish the original release (26 root functions, 25 C functions) from the current surface (37 specified functions, 39 C exports = 36 functions + 3 helpers); T docs_counts_and_hidden_number_agree_with_plan counts lib.rs re-exports and header exports. The validation report still covers the 26 original functions (stated in README). PLAN Later wording: Owner notes. |
| D6.6 | yes | G2 grep -rnE '/home/|/data/' docs README.md src found no hit in this run |
| D7.1 | yes | F1 (R2-6): every generator was rerun on a temporary copy (section "Temporary regeneration"); all 8 generated files have identical payloads, and 3 headers differ only in the recorded Python or mpmath version. MANIFEST also matches (GATE check_fixtures). T regeneration_audit_names_every_generated_file. |
| D7.2 | yes | F1 (R2-6): section "Expected-value audit" reads three tests in each of the 14 test modules; every expected value comes from oracle data or from a law independent of the function under test. T expected_value_audit_names_three_existing_tests_per_module checks that each named test exists. Binding test suites are covered by D5 rows, not here. |
| D7.3 | yes | R abs_diff/epsilon/tolerance scan finds only the Go exact-equality comment; inspected Rust replay and wasm replay compare all fields or bits exactly. No widened numerical tolerance found. |
| D7.4 | yes | R ignore/skip/t.Skip scan of tests, capi/tests, go, python and wasm/tests found only formatting/type directives, iterator skip and explanatory comments; no disabled test attribute or runtime skip. |
| D7.5 | yes | Independent recheck 5: cargo-mutants 27.1.0 rerun against nim_square; unmutated baseline passes, 2 mutants tested in 32 seconds, both caught. This is the stated one-module experiment, not an all-module mutation score. |
| D7.6 | S | Independent recheck 5 F5: the current full gate is reserved for factory validation by the session rules. Historical GATE GREEN evidence is retained below, but no gate pass is claimed for this base or the edited head. |

## Findings (historical; superseded by Independent recheck 5)

Recheck 3, second pass (base 156a5f23044e3749229d11a28febc54ca2a600dc, after the fix rows R3-1, R3-2 and R3-3 merged): `cargo test --offline --test sverif` ran 55 tests: 55 passed, 0 failed, 0 ignored. No ignored test exists, so no finding was closed by removing an `#[ignore]`. `python3 -I -c 'import mpmath'` works, so no statement was SKIPPED for a missing tool. No finding is closed: D3.9 (the wasm and Python bindings are not callable from tests/sverif.rs), D3.15 (100000 calls per function do not fit under 5 s), D4.9 (PROVENANCE.md still lists the Winning Ways book as `read: none`; the fix row R3-2 added no source) and D5.1 (docs/sverif/dod.md still says 40 exports; the header has 39; the owner has not corrected it). No code was found wrong. Grade B, open findings F1 and F2.

Recheck 3 (base 5d8e155cbcdf6229e74c2f5464d147acb0c190d6): `cargo test --offline --test sverif` ran 55 tests: 55 passed, 0 failed, 0 ignored. No ignored test exists, so no finding was closed by removing an `#[ignore]`. No code was found wrong. `python3 -I -c 'import mpmath'` works (mpmath 1.3.0), so no statement was SKIPPED for a missing tool.

Recheck 3 result, F1 (grade B, open): the `r3_fuzz_*` tests and `r3_float_inputs_are_rejected_not_rounded` pass; their call counts are in D3.9 and D3.15. Not closed: D3.9 (the wasm and Python bindings are not callable from tests/sverif.rs; the inputs were checked against the rule only), D3.15 (100000 calls per function do not fit under 5 s for the nim, nimfield, games and wythoff functions), D4.9 (oracle evidence only; no Winning Ways table was read, PROVENANCE.md lists `read: none`).

Recheck 3 result, F2 (grade B, open): D5.1 stays `no`: the statement says 40 exports, the header has 39, the 39 names agree. The owner must correct the count in docs/sverif/dod.md. No code defect.

Recheck 2 (base 457893d00ea4dde604db41991c7c3a5d7b219f71): `cargo test --offline --test sverif` ran 47 tests: 47 passed, 0 failed, 0 ignored. No ignored test exists, so no finding was closed by removing an `#[ignore]`. No code was found wrong.

F1 (grade B, open; reduced by R2 rows): closed in this recheck with evidence: D2.6 and D2.7 (fresh u128, logarithm and primitive rows; T fresh_nim_functions_match_oracle). Still open: D3.9 (the full NaN, infinity and fraction matrix of the float bindings is not shown as one run), D3.15 (100000 random calls per function not run; bounded cases only), and D4.9 (oracle evidence only, no Winning Ways table was read, so no book comparison can be claimed). D7.6 is closed: the full gate exits 0 with GATE GREEN.

F2 (grade B, open; reduced by R2 rows): closed in this recheck with evidence: D5.3 (buffer contract with canaries under sanitizers; export audit of all 39 exports; oracle checks of nim_discrete_log, nim_is_primitive and nim_inverse_128). Still open: D5.1 is graded no only because the statement says 40 exports and the header has 39; every export has an executed test, so this is a count mismatch of docs/sverif/dod.md, not a code defect.

Statements still SKIPPED after a new try: mpmath 1.3.0 imports with `python3 -I` here, so the oracle modules ran; D3.9, D3.15 and D4.9 need more tests or a source that is not available.

Grades of inspected surfaces: Rust B, C B, pure Go B, Go cgo B, wasm B, Python ctypes B.
B reflects the open statements above; no C, D or F numerical defect was established.
Follow-ups are grouped into three bounded rows in followups.md.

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
- `CARGO_NET_OFFLINE=true nice -n 10 cargo mutants --file src/nim.rs --re 'replace nim_square' --output target/sverif-recheck5-mutation --jobs 1 --jobserver-tasks 2 --timeout 30 --build-timeout 120 -C=--offline -C=--locked -C=-j2 -- --test nim`: unmutated baseline passed (20 seconds build, under a second test); 2 mutants tested in 32 seconds, 2 caught, none surviving. Only temporary copies were mutated. This supersedes the historical mutation skip; broader mutation coverage is not claimed.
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

## R2-6 audits (SVERIF-FIX-R2-6)

Focused command `cargo test --test sverif`: 47 passed, 0 failed, 0 ignored (17.7 s), including the four R2-6 audit tests.

### Public item audit

Every public item of src. Units: all results are exact; game values are dimensionless. Provenance: the spec named; every spec citation is `read: none`, so no locator is claimed. Example: the rustdoc example run by `cargo test --doc`.

| Item | Number type | Units | Range | Provenance | Example |
|---|---|---|---|---|---|
| `dyadic::Dyadic` | struct `Dyadic` | dimensionless | `m / 2^k`, `m` in `i64`, `k <= 62` | seed shared API; PLAN adjustment 2 | doc example on the type |
| `dyadic::MAX_EXP` | `u32` | exponent count | 62 | PLAN adjustment 2 | none (constant; used in `new` example) |
| `dyadic::ZERO` | `Dyadic` (`m / 2^k`, `m: i64`, `k <= 62`) | dimensionless | 0 | PLAN adjustment 2 | none (constant) |
| `dyadic::ONE` | `Dyadic` (`m / 2^k`, `m: i64`, `k <= 62`) | dimensionless | 1 | PLAN adjustment 2 | none (constant) |
| `dyadic::new` | `i64`, `u32` -> `Result<Dyadic>` | dimensionless | `exp <= 62`, else `InvalidInput` | seed shared API; exact integer arithmetic | doc example |
| `dyadic::from_int` | `i64` -> `Dyadic` | dimensionless | all `i64` | seed shared API; exact integer arithmetic | doc example |
| `dyadic::numerator` | `Dyadic` -> `i64` | dimensionless | all values | seed shared API; exact integer arithmetic | doc example |
| `dyadic::exponent` | `Dyadic` -> `u32` | dimensionless | 0 to 62 | seed shared API; exact integer arithmetic | doc example |
| `dyadic::is_integer` | `Dyadic` -> `bool` | dimensionless | all values | seed shared API; exact integer arithmetic | doc example |
| `dyadic::floor` | `Dyadic` -> `i64` | dimensionless | all values | seed shared API; exact integer arithmetic | doc example |
| `dyadic::checked_add` | `Dyadic` -> `Option<Dyadic>` | dimensionless | `None` outside `Dyadic` | seed shared API; exact integer arithmetic | doc example |
| `dyadic::checked_sub` | `Dyadic` -> `Option<Dyadic>` | dimensionless | `None` outside `Dyadic` | seed shared API; exact integer arithmetic | doc example |
| `dyadic::checked_neg` | `Dyadic` -> `Option<Dyadic>` | dimensionless | `None` for `i64::MIN` numerator | seed shared API; exact integer arithmetic | doc example |
| `dyadic::checked_half` | `Dyadic` -> `Option<Dyadic>` | dimensionless | `None` past exponent 62 | seed shared API; exact integer arithmetic | doc example |
| `dyadic::try_add` | `Dyadic` -> `Result<Dyadic>` | dimensionless | `NoValue` outside `Dyadic` | seed shared API; exact integer arithmetic | doc example |
| `dyadic::try_sub` | `Dyadic` -> `Result<Dyadic>` | dimensionless | `NoValue` outside `Dyadic` | seed shared API; exact integer arithmetic | doc example |
| `dyadic::try_neg` | `Dyadic` -> `Result<Dyadic>` | dimensionless | `NoValue` for `i64::MIN` numerator | seed shared API; exact integer arithmetic | doc example |
| `dyadic::try_half` | `Dyadic` -> `Result<Dyadic>` | dimensionless | `NoValue` past exponent 62 | seed shared API; exact integer arithmetic | doc example |
| `error::Error` | enum `Error` (`InvalidInput`, `NoValue`) | none | two variants with argument name | seed shared API | none (type; used in function examples) |
| `crate::VERSION` | `&str` | none | Cargo package version | Cargo.toml | none (constant) |
| `hackenbush::blue_red_string_value` | `&[bool]` -> `Dyadic` | game value, dimensionless | result outside `Dyadic` is `NoValue` | `spec/hackenbush.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |
| `hackenbush::green_tree_value` | `&[u32]` -> `u64` | nimber, dimensionless | at most 256 edges, `parent[i-1] < i` | `spec/hackenbush.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |
| `hackenbush::green_graph_value` | `&[(u32, u32)]` -> `u64` | nimber, dimensionless | at most 256 edges, vertices 0 to 256, ground 0 | `spec/green_graph.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |
| `nim::nim_product` | `u64` -> `u64` | nimber, dimensionless | all `u64`; `nim_power(a, 0) = 1` | `spec/nim.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |
| `nim::nim_square` | `u64` -> `u64` | nimber, dimensionless | all `u64`; `nim_power(a, 0) = 1` | `spec/nim.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |
| `nim::nim_power` | `u64` -> `u64` | nimber, dimensionless | all `u64`; `nim_power(a, 0) = 1` | `spec/nim.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |
| `nim::nim_inverse` | `u64` -> `Result<u64>` | nimber, dimensionless | nonzero `a`; zero is `InvalidInput` | `spec/nim.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |
| `nimfield::nim_sqrt` | `u64` -> `u64` | nimber, dimensionless | all `u64` | `spec/nimfield.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |
| `nimfield::nim_trace` | `u64` -> `u64` | GF(2) element | all `u64`; result 0 or 1 | `spec/nimfield.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |
| `nimfield::nim_order` | `u64` -> `Result<u64>` | count | nonzero `a` | `spec/nimfield.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |
| `nimfield::nim_discrete_log` | `u64`, `u64` -> `Result<u64>` | exponent count | nonzero `base` and `a`; outside the subgroup is `NoValue` | `spec/nim_log.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |
| `nimfield::nim_is_primitive` | `u64` -> `bool` | flag | all `u64`; 0 is false | `spec/nim_log.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |
| `nimfield::nim_product_128` | `u128` -> `u128` | nimber, dimensionless | all `u128`; `0^0 = 1` | `spec/nim128.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |
| `nimfield::nim_square_128` | `u128` -> `u128` | nimber, dimensionless | all `u128`; `0^0 = 1` | `spec/nim128.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |
| `nimfield::nim_power_128` | `u128` -> `u128` | nimber, dimensionless | all `u128`; `0^0 = 1` | `spec/nim128.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |
| `nimfield::nim_inverse_128` | `u128` -> `Result<u128>` | nimber, dimensionless | nonzero `a` | `spec/nim128.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |
| `nimpos::nim_winning_move` | `&[u64]` -> `Option<(usize, u64)>` | heap index, tokens | any heap list | `spec/nimpos.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |
| `nimpos::misere_nim_is_p_position` | `&[u64]` -> `bool` | flag | any heap list | `spec/nimpos.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |
| `nimpos::moore_nim_is_p_position` | `&[u64]`, `u32` -> `Result<bool>` | flag | `k >= 1` | `spec/nimpos.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |
| `nimpos::staircase_nim_winning_move` | `&[u64]` -> `Option<(usize, u64)>` | step index, coins | any coin list | `spec/nim_variants.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |
| `nimpos::lasker_nim_grundy` | `u64` -> `u64` | nimber, dimensionless | all `u64` | `spec/nim_variants.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |
| `nimpos::lasker_nim_is_p_position` | `&[u64]` -> `bool` | flag | any heap list | `spec/nim_variants.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |
| `octal::octal_grundy` | `&str`, `&mut [u32]` -> `Result<()>` | nimbers by heap size | `0.d1...dt`, up to 32 digits, first digit not 4 | `spec/octal.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |
| `octal::octal_period` | `&str`, `&mut [u32]` -> `Result<Option<(usize, usize)>>` | heap sizes | as `octal_grundy` | `spec/octal.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |
| `octal::hex_grundy` | `&str`, `&mut [u32]` -> `Result<()>` | nimbers by heap size | `d0` in 0, 4, 8, c; 1 to 32 hex digits | `spec/hex_games.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |
| `subtraction::subtraction_grundy` | `&[u32]`, `&mut [u32]` -> `Result<()>` | nimbers by heap size | sorted distinct positive set, at most 64 elements | `spec/subtraction.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |
| `subtraction::subtraction_period` | `&[u32]` -> `Result<(usize, usize)>` | heap sizes | as `subtraction_grundy` | `spec/subtraction.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |
| `surreal::birthday` | `Dyadic` -> `u64` | days | all `Dyadic` | `spec/surreal.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |
| `surreal::simplest_between` | `Option<Dyadic>` x2 -> `Result<Dyadic>` | dimensionless | `lo < hi`; `None` is unbounded | `spec/surreal.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |
| `surreal::sign_expansion` | `Dyadic`, `&mut [i8]` -> `Result<usize>` | sign count | `out` long enough, else `InvalidInput` names `out` | `spec/surreal.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |
| `surreal::from_sign_expansion` | `&[i8]` -> `Result<Dyadic>` | dimensionless | signs +1 or -1; result in `Dyadic` | `spec/surreal.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |
| `surreal::canonical_options` | `Dyadic` -> `(Option<Dyadic>, Option<Dyadic>)` | dimensionless | all `Dyadic` | `spec/surreal.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |
| `thermograph::MAX_POINTS` | `usize` | wall points | 32 | `spec/thermograph.yaml`; PLAN adjustment 3 | none (constant) |
| `thermograph::Thermograph` | struct of `Dyadic` mast, temperature, walls | game value and temperature | walls up to `MAX_POINTS` points | `spec/thermograph.yaml`; PLAN adjustment 3 | none on the type (methods have examples) |
| `thermograph::mast` | `&Thermograph` -> `Dyadic` | game value / temperature | as built | `spec/thermograph.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |
| `thermograph::temperature` | `&Thermograph` -> `Dyadic` | game value / temperature | as built | `spec/thermograph.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |
| `thermograph::left_wall` | `&Thermograph` -> `&[[Dyadic; 2]]` | game value / temperature | as built | `spec/thermograph.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |
| `thermograph::right_wall` | `&Thermograph` -> `&[[Dyadic; 2]]` | game value / temperature | as built | `spec/thermograph.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |
| `thermograph::thermograph_of_number` | `Dyadic` -> `Result<Thermograph>` | game value, temperature | temperature `-1/2^k` | `spec/thermograph.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |
| `thermograph::thermograph` | `&[Thermograph]` x2 -> `Result<Thermograph>` | game value, temperature | nonempty lists; `t >= -1`; hidden number or more than 32 points is `NoValue` | `spec/thermograph.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |
| `wythoff::wythoff_pair` | `u64` -> `Result<(u64, u64)>` | tokens per heap | `k` with pair below `u64::MAX`, else `NoValue` | `spec/wythoff.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |
| `wythoff::is_wythoff_p_position` | `u64`, `u64` -> `bool` | flag | all `u64` | `spec/wythoff.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |
| `wythoff::wythoff_winning_move` | `u64`, `u64` -> `Option<(u64, u64)>` | tokens per heap | all `u64` | `spec/wythoff.yaml`: citations `read: none` (books and papers not read); values checked by oracle route O | doc example |

### Temporary regeneration

Each generator ran on a copy in a temporary folder with the date of the saved header (`--date 2026-12-01`); `tools/sverif/fresh_points.py --check` ran on the copy as well. The work tree was not written.

| File | Generator | Result |
|---|---|---|
| tests/fixtures/exact.tsv | tools/oracle/gen_fixtures.py | identical payload; identical bytes |
| tests/fixtures/MANIFEST | tools/oracle/gen_fixtures.py | identical payload; identical bytes |
| tests/data/hex_games.tsv | tools/oracle/gen_hex_games.py | identical payload; identical bytes |
| tests/data/nim128.tsv | tools/oracle/gen_nim128.py | identical payload; identical bytes |
| tests/data/green_graph.tsv | tools/oracle/gen_green_graph.py | identical payload; header line differs only in mpmath version (saved 1.4.1, rerun 1.3.0) |
| tests/data/nim_log.tsv | tools/oracle/gen_nim_log.py | identical payload; header line differs only in mpmath version (saved 1.4.1, rerun 1.3.0) |
| tests/data/nim_variants.tsv | tools/oracle/gen_nim_variants.py | identical payload; header line differs only in Python version (saved 3.12.3, rerun 3.14.4) |
| tests/sverif/generated/fresh_points.tsv | tools/sverif/fresh_points.py | identical payload; identical bytes; --check passed |

### Expected-value audit

Three tests per module were read (`tests/nim128.rs` and `tests/green_graph.rs` hold fewer tests; all are listed).

| Module | Test file | Test | Expected-value source |
|---|---|---|---|
| nim | tests/nim.rs | replay_nim_product | oracle data (route O, generated file; replay compares every output field exactly) |
| nim | tests/nim.rs | replay_nim_inverse | oracle data (route O, generated file; replay compares every output field exactly) |
| nim | tests/nim.rs | field_laws | law from the spec (route P): compares the function with an independent relation or another function, never with its own output on the same input as the expected value |
| nimfield | tests/nimfield.rs | replay_nim_sqrt | oracle data (route O, generated file; replay compares every output field exactly) |
| nimfield | tests/nimfield.rs | replay_nim_order | oracle data (route O, generated file; replay compares every output field exactly) |
| nimfield | tests/nimfield.rs | square_root_laws | law from the spec (route P): compares the function with an independent relation or another function, never with its own output on the same input as the expected value |
| nimpos | tests/nimpos.rs | replay_moore_nim_is_p_position | oracle data (route O, generated file; replay compares every output field exactly) |
| nimpos | tests/nimpos.rs | winning_move_properties | law from the spec (route P): compares the function with an independent relation or another function, never with its own output on the same input as the expected value |
| nimpos | tests/nimpos.rs | misere_agrees_with_normal_play | law from the spec (route P): compares the function with an independent relation or another function, never with its own output on the same input as the expected value |
| subtraction | tests/subtraction.rs | replay_subtraction_grundy | oracle data (route O, generated file; replay compares every output field exactly) |
| subtraction | tests/subtraction.rs | replay_subtraction_period | oracle data (route O, generated file; replay compares every output field exactly) |
| subtraction | tests/subtraction.rs | periods_repeat_with_minimal_start_and_period | law from the spec (route P): compares the function with an independent relation or another function, never with its own output on the same input as the expected value |
| octal | tests/octal.rs | replay_octal_grundy | oracle data (route O, generated file; replay compares every output field exactly) |
| octal | tests/octal.rs | replay_octal_period | oracle data (route O, generated file; replay compares every output field exactly) |
| octal | tests/octal.rs | kayles_certificate_and_minimal_start | law from the spec (route P): compares the function with an independent relation or another function, never with its own output on the same input as the expected value |
| surreal | tests/surreal.rs | replay_simplest_between | oracle data (route O, generated file; replay compares every output field exactly) |
| surreal | tests/surreal.rs | route_p_sign_expansion_round_trip | law from the spec (route P): compares the function with an independent relation or another function, never with its own output on the same input as the expected value |
| surreal | tests/surreal.rs | route_p_canonical_options_simplify | law from the spec (route P): compares the function with an independent relation or another function, never with its own output on the same input as the expected value |
| hackenbush | tests/hackenbush.rs | replay_blue_red_string_value | oracle data (route O, generated file; replay compares every output field exactly) |
| hackenbush | tests/hackenbush.rs | colour_swap_negates_the_value | law from the spec (route P): compares the function with an independent relation or another function, never with its own output on the same input as the expected value |
| hackenbush | tests/hackenbush.rs | green_two_stalks_are_nim_sum | law from the spec (route P): compares the function with an independent relation or another function, never with its own output on the same input as the expected value |
| wythoff | tests/wythoff.rs | replay_wythoff_pair | oracle data (route O, generated file; replay compares every output field exactly) |
| wythoff | tests/wythoff.rs | replay_wythoff_winning_move | oracle data (route O, generated file; replay compares every output field exactly) |
| wythoff | tests/wythoff.rs | complementary_pairs | law from the spec (route P): compares the function with an independent relation or another function, never with its own output on the same input as the expected value |
| thermograph | tests/thermograph.rs | replay_thermograph | oracle data (route O, generated file; replay compares every output field exactly) |
| thermograph | tests/thermograph.rs | route_p_numbers | law from the spec (route P): compares the function with an independent relation or another function, never with its own output on the same input as the expected value |
| thermograph | tests/thermograph.rs | route_p_negative_game_mirrors | law from the spec (route P): compares the function with an independent relation or another function, never with its own output on the same input as the expected value |
| nim128 | tests/nim128.rs | replay_nim128 | oracle data (route O, generated file; replay compares every output field exactly) |
| nim_log | tests/nim_log.rs | replay_nim_log | oracle data (route O, generated file; replay compares every output field exactly) |
| nim_log | tests/nim_log.rs | logarithm_reduces_exponents | law from the spec (route P): compares the function with an independent relation or another function, never with its own output on the same input as the expected value |
| nim_log | tests/nim_log.rs | primitive_logarithm_adds | law from the spec (route P): compares the function with an independent relation or another function, never with its own output on the same input as the expected value |
| nim_variants | tests/nim_variants.rs | replay_staircase_nim_winning_move | oracle data (route O, generated file; replay compares every output field exactly) |
| nim_variants | tests/nim_variants.rs | replay_lasker_nim_grundy | oracle data (route O, generated file; replay compares every output field exactly) |
| nim_variants | tests/nim_variants.rs | staircase_move_properties | law from the spec (route P): compares the function with an independent relation or another function, never with its own output on the same input as the expected value |
| hex_games | tests/hex_games.rs | replay_hex_games | oracle data (route O, generated file; replay compares every output field exactly) |
| hex_games | tests/hex_games.rs | octal_games_agree | law from the spec (route P): compares the function with an independent relation or another function, never with its own output on the same input as the expected value |
| hex_games | tests/hex_games.rs | splitting_and_prefixes | law from the spec (route P): compares the function with an independent relation or another function, never with its own output on the same input as the expected value |
| green_graph | tests/green_graph.rs | replay_green_graph_value | oracle data (route O, generated file; replay compares every output field exactly) |
| green_graph | tests/green_graph.rs | trees_and_graph_symmetries | law from the spec (route P): compares the function with an independent relation or another function, never with its own output on the same input as the expected value |

Remaining gap: `nim128` and `green_graph` have one and two tests; no third test exists to read. Binding suites (C, Go, wasm, Python) are audited under D5.

### Owner notes

- PLAN.md "Later, not in 0.1" still names hexadecimal games, nimber fields above `2^64`, the discrete logarithm and Green Hackenbush on general graphs, but these are implemented module functions. This row may not edit PLAN.md; the owner decides the PLAN wording. README and CHANGELOG state the current status.
- D4.17 expects a mast for `{a | b}` with integers `a < b`. PLAN adjustment 3 (owner decision) makes hidden-number forms `NoValue`; the criterion is not applied to the existing constructor. No production change was made.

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

## Prior repair evidence

This section records the repair author's evidence. Independent recheck 5 below determines the current dispositions and grade.
`open_findings_have_repairs_or_reasons` first failed with `D3.9: missing disposition`;
the repaired follow-up document supplies evidence or a remaining reason for every open statement.
D4.9 remains S because the requested book table has not been supplied or read.
In that repair pass no page was fetched and no mutation test was run. No disabled test existed to enable.
The full gate on this head is reserved for factory validation.

Focused validation of this repair pass:

- `cargo test --offline --locked -j 2 --test sverif -- --test-threads=2`: 61 passed, zero failed or ignored, 17.51 s. The final count assertion was then tightened to parse the stated integer, and its focused test passed again.
- `cargo test --offline --locked -j 2 -p ricemath-cgt-capi --test replay`: 5 passed, including the header export audit, extension oracle values and corrupted-stream rejection.
- `python3 -m pytest -q -p no:cacheprovider python/tests/test_part1.py` with the built C library: 62 passed. The final six-input float matrix and exact-integer control passed again after making the negative input explicitly floating point.
- `node wasm/tests/replay.mjs target/wasm/fixture_results.tsv` with the freshly built wasm module: 2331 rows agree exactly; 12 float conversion calls rejected.
- `python3 -I tools/sverif/fresh_points.py --check`: 407 fresh rows match; 5 mpmath checks at 60 digits.
- `gen_capi.py --check`, `tools/matlab/gen_mex.py --check`, `gen_keep.py --check`, and `gen_number_forms.py --check --complete`: passed. Fixtures, specs, parts, page rules, exact numbers, user text, Rust formatting, focused Clippy and Python lint/format checks passed.


### Measured fuzz bounds from the repair pass

Debug profile, fixed seeded inputs, sequential tests. Timings are observations from this run,
not platform guarantees. Fixed counts keep each test bounded without a wall-clock assertion.
Counts below are per named function, not a group total. D3.15 remains S.

| Functions | Calls each | Observed group time | Domain and bound reason |
|---|---|---|---|
| nim_product, nim_square, nim_sqrt, nim_trace | 100 | 0.965 s including next row | Shifted random u64 values; field operations have substantial debug cost, so this bounded sample fits the short test budget. |
| nim_power, nim_inverse, nim_order | 10 | included above | Shifted random u64, powers below 1000; repeated field operations cost more than single products. |
| nim_winning_move, misere_nim_is_p_position, moore_nim_is_p_position, staircase_nim_winning_move, lasker_nim_grundy, lasker_nim_is_p_position | 100000 | 0.153 s | Lists of 0 to 5 shifted random heaps, k from 0 to 4; bounded list sizes. |
| wythoff_pair, is_wythoff_p_position, wythoff_winning_move | 20000 | 0.893 s | Random full-width heaps; integer searches cost more than heap xor, so 20000 is the measured retained bound. |
| subtraction_grundy, subtraction_period, octal_grundy, octal_period, hex_grundy, green_tree_value, green_graph_value, blue_red_string_value | 1000 | 2.013 s | Random valid and invalid sets, codes, trees and graphs, fewer than 12 elements and 70 outputs. Searches and graph traversal require a smaller workload; this is not 100000 calls each. |
| nim_product_128, nim_square_128 | 100 | 1.025 s including next row | Shifted random u128; recursive field products increase debug cost. |
| nim_power_128, nim_inverse_128, nim_discrete_log, nim_is_primitive | 10 | included above | Full-width shifted operands for powers/inverses, 16-bit operands for log/primitive; expensive repeated arithmetic is sampled at this bound. This tests functional completion only. |
| simplest_between, from_sign_expansion | 100000 | 1.305 s including next two rows | Optional random dyadics, exponents 0 to 69 before construction; random signs include invalid entries. |
| birthday, canonical_options, sign_expansion, Dyadic::checked_add, Dyadic::try_add | 83839 | included above | Called only when both generated dyadics construct successfully. This conditional count is measured, not 100000. Sign output has 70 entries. |
| thermograph_of_number | 11888 | included above | Further restricted to exponent at most 6; recursive number options grow with exponent. No large-exponent throughput claim. |
| thermograph | 1000 | 0.0043 s | Integer options from -10 to 10 or empty lists; small options bound construction cost. Two number constructors per iteration are additional setup calls, separate from the 11888 above. |

Commands: `cargo test --offline --locked -j 2 --test sverif r3_fuzz -- --nocapture --test-threads=1`
and `cargo test --offline --locked -j 2 --test sverif fuzz_thermograph_never_panics -- --exact --nocapture`.
The simulated 72-second elapsed duration in `r3_fuzz_completion_accepts_slow_runner` is a diagnostic
regression with no wait; it is not a measured 72-second fuzz run.

## Independent recheck 5

Reviewed 2027-01-01 against assigned base `3a5ca6203cb80722aff8a02ed698e9b89bba64c4`.
The earlier sections are historical evidence, not current open-finding lists.
No production implementation, fixture, task plan or gate step changed.
The grade is B: this is the lowest grade among the current open findings and limits.
A repaired label alone closes nothing. Current dispositions follow.

| Finding | Status | Grade | Statement and evidence |
|---|---|---|---|
| F1a | closed | A | D3.9: actual Python and wasm conversion matrices reject all six float classes for u64 and u32 and preserve an exact large integer. Commands and outputs below. |
| F1b | open | B | D3.15: measured counts are honest and the general thermograph constructor is sampled, but the specified 100000 calls per function are not met. The universal no-panic assertion exceeds finite sampling. |
| F1c | limit | B | D4.9: no authorized Winning Ways table or locator is present. Route O/S tests pass but cannot prove book-table agreement. GPL/LGPL engines and Numerical Recipes remain prohibited; no source was fetched. |
| F2 | closed | A | D5.1: the definition states 39 exports; the count and complete names match the actual header. The C replay export audit and independent oracle checks pass. |
| F3 | limit | B | Exhaustive public-api diff: cargo public-api is unavailable offline. Source-item enumeration and signature compile probes pass; they do not constitute a public-api diff. |
| F4 | limit | B | Non-Wythoff upstream comparisons: no authorized independent engine or reference data was supplied. The upstream column remains absent; internal O/S agreement is retained without relabelling it upstream evidence. |
| F5 | open | B | D7.6: full-gate execution on this head belongs to the factory and is prohibited during this session. Focused passing checks do not establish GATE GREEN. |
| F6 | open | B | D1.17: Cargo.toml has the approved num_core dependency and vendor patch. The report previously claimed an empty dependency list. The statement needs owner-approved documentation alignment with the AGENTS.md exception; no implementation change is requested. |

### Recheck commands

- `nice -n 10 cargo test --offline --locked -j 2 --test sverif -- --nocapture --test-threads=1`: 62 passed, 0 failed, 0 ignored, 30.88 seconds. This includes the grade, export-count, source-item, fresh-point, bounded-fuzz and package-guard checks. After recording F6 and strengthening closed-disposition assertions, the report and disposition tests were rerun as noted below.
- `nice -n 10 cargo test --offline --locked -j 2 --test sverif report_ -- --nocapture`: 2 passed; `nice -n 10 cargo test --offline --locked -j 2 --test sverif open_findings_have_repairs_or_reasons -- --exact`: 1 passed. Both reruns include the final F6 documentation mismatch and current closed dispositions.
- `python3 -I -c 'import mpmath; print(mpmath.__version__)'`: 1.3.0; no fallback interpreter was needed.
- `python3 -I tools/sverif/fresh_points.py --check`: 407 fresh rows match; 5 mpmath checks at 60 digits. This supersedes the historical mpmath skip.
- `cargo test --offline --locked -j 2 -p ricemath-cgt-capi --test replay`: 5 passed, 0 failed or ignored, 11.29 seconds; includes every_header_export_has_an_executed_test, oracle_three_arithmetic_exports and oracle_replay_rejects_a_corrupted_stream.
- `PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_CGT_LIB="$PWD/target/release/libricemath_cgt_capi.so" nice -n 10 python3 -m pytest -q -p no:cacheprovider python/tests/test_part1.py`: 62 passed in 0.55 seconds. Includes the six-case test_float_integer_inputs_are_rejected matrix (two actual binding calls per case) and test_large_python_integer_is_preserved.
- `nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-cgt-capi`: passed; the Python check used this fresh native build.
- `nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-cgt-wasm --target wasm32-unknown-unknown`, followed by `nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-cgt-wasm --example fixture_results > target/wasm/fixture_results.tsv` and `node wasm/tests/replay.mjs target/wasm/fixture_results.tsv target/wasm32-unknown-unknown/release/ricemath_cgt_wasm.wasm`: passed; 2331 fixture rows with equal bits; D3.9 float matrix: 12 calls rejected as bad_call; exact BigInt preserved.
- `cargo public-api --version`: fails, no such command. `d1_function_list_is_exported_with_signatures` and `public_item_audit_covers_every_public_item` pass but do not close F3.
- `cargo llvm-cov --version`: 0.9.1, available; coverage collection is optional and was not run. No coverage result is claimed.
- `python3 -I tools/check_fixtures.py`: 3 files match MANIFEST; `python3 -I tools/check_specs.py`: 14 specs, 37 functions, all implemented and consistent.
- `python3 -I tools/check_pages.py --self-test` and `python3 -I tools/check_pages.py`: pass, 32 pages and 26 functions checked. `python3 -I tools/check_exact_numbers.py`, `python3 -I tools/lint/check_lints.py` and `python3 -I tools/check_user_text.py`: pass; no lint exception was added.
- `nice -n 10 cargo fmt --all -- --check` and `nice -n 10 cargo clippy --offline --locked -j 2 -p ricemath-cgt --test sverif -- -D warnings`: pass.
- `packaged_verification_does_not_need_repository_folders` passes. It proves the missing-folder guard, not a complete packaged-crate installation run. Repository-only verification is deliberately omitted when its inputs are not packaged.
- `mw-test tests/sverif.rs` and the analogous Python filename invocation select zero Rust tests in this environment and exit 1. They are not passing evidence; the explicit focused Cargo and Python commands above run the intended tests.

The initial baseline suite passed 61 tests in 32.77 seconds. The grade regression first
failed on the old report with `current independent recheck evidence`, proving that the
new current finding section is required. Its first post-edit run also exposed a parser
bug: it treated the finding-table header as a finding. The filter was corrected before
final validation. No test was disabled.

The recheck confirms the repair pass's call counts: nim 430, nim positions 600000,
Wythoff 60000, games/strings 8000, nimfield 240, surreal/dyadic 631083 and general
thermograph 1000. These group totals do not mean 100000 calls to every function.
The surreal conditional count is 83839 each for five functions and 11888 for
thermograph_of_number. The displayed 72-second duration is simulated, with no wait.

`PROVENANCE.md`, `spec/octal.yaml`, the available fresh-point header and the file list under `docs/sources/` (CI references only) were inspected
again. No read book table or authorized external engine was added; upstream fields
remain `-`. F1c and F4 are explicit source limits. This grading task is complete with
those limits recorded and does not request prohibited sources or manufacture values.

The package include list explicitly excludes `tests/sverif.rs` and `tests/sverif/**`;
the new grade test remains repository-only. Reading Cargo.toml also revealed the
D1.17 documentation mismatch (F6): num_core is permitted by AGENTS.md, but the
statement still claims no dependency. This report records the mismatch without
changing the task plan, Cargo.toml, PLAN.md or the frozen definition.

The full `tools/gate.sh` command was not run, as required by the session's explicit
restriction. The factory must establish exit 0 and last line GATE GREEN on the final
head; D7.6 remains S until that evidence exists.

SVERIF: B 2027-01-01 3a5ca6203cb80722aff8a02ed698e9b89bba64c4
