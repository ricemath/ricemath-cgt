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
| D5.1 | S | not checked (no binding replay test read) |
| D5.2 | S | not checked |
| D5.3 | S | not checked |
| D5.4 | S | not checked |
| D5.5 | S | not checked |
| D5.6 | S | not checked |
| D5.7 | S | not checked |
| D5.8 | S | not checked |
| D5.9 | S | not checked |
| D5.10 | S | not checked |
| D5.11 | S | not checked |
| D6.1 | S | L passes for the rustdoc sections; units, range and citation not read by hand |
| D6.2 | S | not checked |
| D6.3 | S | not checked |
| D6.4 | S | not checked |
| D6.5 | S | not checked |
| D6.6 | S | not checked |
| D7.1 | S | not checked |
| D7.2 | S | not checked |
| D7.3 | S | not checked |
| D7.4 | S | not checked |
| D7.5 | S | not checked |
| D7.6 | S | gate run is the Pass when of this row; see the commit |

## Findings

F1 (grade B): the statements marked SKIPPED above were not checked: the session had 40 minutes and
this run wrote the generator, the lint fix and the Rust comparison. A SKIPPED statement is never
yes. Follow-up row SVERIF-FIX-1 below covers them.

No finding of grade C, D or F. No wrong result was found by the 69 fresh points.

## Tools that were missing

- `cargo public-api`: not checked for; the API list was not compared (SKIPPED).
- `cargo llvm-cov`: not run; SKIPPED (coverage is not correctness evidence).
- No upstream source path was given: the upstream column of the tsv is `-` (route X SKIPPED).
- Python package mpmath 1.3.0 was found locally; no download was tried.

SVERIF: B 2026-12-06 d4101e3
