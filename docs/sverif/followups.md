# Finding dispositions

This repair pass records proof and limitations, without assigning a new grade.
The previous recheck's findings are historical; the dispositions below are current.

KEY_TAIL: SVERIF-FIX-R4-1-BINDING-FLOAT-INPUTS

- D3.9: repaired. `python/tests/test_part1.py::test_float_integer_inputs_are_rejected` exercises NaN, infinity, -1, 0.5, the floating conversion of 2^53+1 and the largest finite float through both u64 and u32 public calls (12 rejected calls). `test_large_python_integer_is_preserved` verifies exact integer transport. `node wasm/tests/replay.mjs target/wasm/fixture_results.tsv` runs the same six-input matrix through `nimSquare` and `mooreNimIsPPosition` (12 rejected calls) and preserves exact BigInt transport. The statement now matches documented conversion mappings: wasm `CgtError` status 100 / `bad_call`, Python ctypes `ValueError`; these are conversion failures before the core's `InvalidInput`. Python integers above 2^53 are valid within their type range. No numeric implementation change was necessary.

KEY_TAIL: SVERIF-FIX-R4-2-FUZZ-CALL-COUNTS

- D3.15: repaired accounting and missing general thermograph sampling; the universal claim cannot be closed by finite fuzzing. `cargo test --offline --locked -j 2 --test sverif r3_fuzz -- --nocapture --test-threads=1` prints actual calls and elapsed times; `cargo test --offline --locked -j 2 --test sverif fuzz_thermograph_never_panics -- --exact --nocapture` adds the previously absent constructor. The report's measured-bound table gives each sampled function's actual count, domain and time. The previous surreal total included conditional calls that did not occur: it is corrected from 703034 to 631083. Keep D3.15 at S: 100000 calls per function, full input-domain sampling and a proof for every possible input are not established. Counts are bounded deterministic workloads; observed timings are diagnostics, never a reason to fail a slow runner.

KEY_TAIL: SVERIF-FIX-R4-3-OCTAL-BOOK-AND-COUNT

- D4.9: cannot be closed in this repository with the supplied sources. `PROVENANCE.md` still records no read Winning Ways table, and this task forbids fetching pages. Supply an authorized edition, table and locator for 0.77 and 0.137, record the actual reading in provenance, then compare generated oracle values with that independent table. `octal_classics_and_independent_sum_property` already checks the independent move-search relation, but is not book evidence. No value or locator was invented.
- D5.1: repaired. Corrected the statement from 40 to 39 exports. `d5_1_statement_names_match_header_exports` now requires the stated count as well as the complete sorted name set to match the actual header; the old test required the incorrect count. Existing C tests `every_header_export_has_an_executed_test`, `oracle_three_arithmetic_exports` and `oracle_replay_rejects_a_corrupted_stream` provide extension and helper coverage; the report no longer claims these calls are missing.

Other statements marked SKIPPED in the historical narrative:

- Exhaustive public-api diff: cannot be closed with `cargo public-api` unavailable offline. Existing `d1_function_list_is_exported_with_signatures` and `public_item_audit_covers_every_public_item` cover the named API and source items; they are not an external public-api diff.
- Non-Wythoff upstream comparisons: cannot be closed without an authorized independent engine or data source. `fresh_points.py` retains absent upstream values instead of inventing agreement. Existing generated route O/S evidence remains valid.
- Historical mpmath and full-gate skips: later entries already supersede them with successful runs. This task does not rerun the whole gate; the factory must validate D7.6 on the new head. No current gate pass is claimed here.
- Mutation checks: existing D7.5 evidence is retained. No mutation test was run in this task, as instructed; broader mutation evidence requires a separately authorized run.
- Packaged tests: repaired compile-time repository reads in `tests/sverif.rs`. Inputs are read at runtime from `CARGO_MANIFEST_DIR`; absent repository folders print one line and return before invoking Python or reading audit files. `packaged_verification_does_not_need_repository_folders` verifies the absent-folder route. A relocated copy of the test and common helpers also compiled with `rustc --test` without docs, language folders or tools; its export-count test printed the missing-folder explanation and passed. No new ignored test or lint exception was introduced.

`open_findings_have_repairs_or_reasons` failed on the previous follow-up document with
`D3.9: missing disposition`; it verifies the four current dispositions and the repaired report rows.
