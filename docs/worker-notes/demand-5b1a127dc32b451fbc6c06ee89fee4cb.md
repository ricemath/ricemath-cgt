Task CGT-CAPI-MUTANTS-5-U128-OF: kill the missed mutant in `u128_of` (`|` to `^` at capi/src/lib.rs:516) with a new integration test, and record the copy_text TIMEOUT mutant.

Why: cargo-mutants left one survivor in `u128_of` because no test distinguishes bitwise OR of the two u64 halves from XOR. A C-facing test that compares the packed u128 against the core result for inputs where both halves have overlapping bits will fail under XOR and pass under OR.

Plan: read AGENTS.md, PLAN.md, docs/c-api.md, and `u128_of` / `copy_text`; add `capi/tests/mutants_5_u128_of.rs`; write `docs/mutants/capi-5-u128-of.md`; run the new test and `tools/gate.sh`.

Limits: tests and the mutants doc only. No production edits. No target/ commit.
- 2026-12-04T17:49:40Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-5b1a127dc32b451fbc6c06ee89fee4cb.md.
- 2026-12-04T17:50:40Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-5b1a127dc32b451fbc6c06ee89fee4cb.md.
