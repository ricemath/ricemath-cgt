Implement the C replay and thread test for the 25 scoped fixture functions.
Read the repository plan and existing harness; preserve fixtures and production behavior.
Verify independent error codes, output markers, and caller-owned error details.
Run focused tests, two restored mutation probes, and the project gate; record counts and timings here.
Read plan, provenance, parsers and C exports; starting with a failing coverage assertion before extending the harness.
- 2026-12-02T11:11:32Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: capi/tests/replay.rs, docs/worker-notes/demand-edd257a9773c4b1582146eaaa0acc8b5.md.
The original harness failed the raised coverage assertion at 1042 rows and 5 errors, as intended. Extended all 25 adapters, markers and detail checks; focused tests and clippy are now running.
Focused replay and thread tests passed: 1931 rows, 116 errors/codes, 25 functions, 30 skipped thermograph rows; combined debug runtime 25.16 seconds. Clippy passed with no exceptions. Simplifying diagnostics to stop at the first failing row and meeting the 400-line limit before mutation checks.
Mutation probe opposite misere value: focused replay failed as required (exit 101); original production source restored.
Mutation probe argument code offset: focused replay failed as required (exit 101); original production source restored.
Mutation evidence: opposite misere result failed at misere_nim_is_p_position h0 (1 versus 0), replay 4.51 s; zero-based argument code failed at nim_inverse i0 (1 versus 257), replay 0.03 s. Both temporary C changes restored; no production fix required. Replay file is exactly 400 lines with no lint exceptions. Gate was started during the second probe; checking its outcome and rerunning after restoration for clean validation.
Full gate has passed fixture integrity, specs, documentation checks, formatting, clippy, lint baselines and C lint; workspace tests are running against restored production code. All scoped functions remain present; no fixture count exceptions were needed.
Gate workspace build completed; existing core fixture and property tests are passing. Awaiting C replay, no_std checks, docs and final C smoke checks; no further implementation edits are planned.
Gate workspace tests and doctests passed, including both final replay tests in 22.95 seconds. The gate waited for the mutation build lock and tested restored source; no duplicate full run is needed. Validation report matched; no_std host checks are running.
Gate no_std host tests, doctests, documentation, microcontroller core build and generated-header check passed; final C export/smoke/static-library checks are completing.
COMPLETE: tools/gate.sh exited 0 with last line GATE GREEN, including 88 C smoke checks and no_std microcontroller static library. Final replay: 1931 rows, 116 error rows/codes, 25 functions, 30 dropped rows; final replay plus four-thread/three-round tests took 22.95 seconds. Both required mutations failed and were restored. No production, fixture or lint-baseline changes remain; test file is 400 lines. Launcher owns commits; counts, timings and mutation evidence are recorded here for its commit message.
