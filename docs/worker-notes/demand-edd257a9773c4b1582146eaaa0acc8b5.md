Implement the C replay and thread test for the 25 scoped fixture functions.
Read the repository plan and existing harness; preserve fixtures and production behavior.
Verify independent error codes, output markers, and caller-owned error details.
Run focused tests, two restored mutation probes, and the project gate; record counts and timings here.
Read plan, provenance, parsers and C exports; starting with a failing coverage assertion before extending the harness.
- 2026-12-02T11:11:32Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: capi/tests/replay.rs, docs/worker-notes/demand-edd257a9773c4b1582146eaaa0acc8b5.md.
The original harness failed the raised coverage assertion at 1042 rows and 5 errors, as intended. Extended all 25 adapters, markers and detail checks; focused tests and clippy are now running.
Focused replay and thread tests passed: 1931 rows, 116 errors/codes, 25 functions, 30 skipped thermograph rows; combined debug runtime 25.16 seconds. Clippy passed with no exceptions. Simplifying diagnostics to stop at the first failing row and meeting the 400-line limit before mutation checks.
Mutation probe opposite misere value: focused replay failed as required (exit 101); original production source restored.
