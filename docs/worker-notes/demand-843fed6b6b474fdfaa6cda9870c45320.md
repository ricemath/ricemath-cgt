Plan: add the native fixture stream, strict JavaScript type/export checks, and Node bit replay.
Keep the five task paths plus this required worker note; no fixture or dependency changes.
Verify failure probes, missing-tool skips, focused checks, then the configured gate.
Read ABI, wrapper, declarations, fixture formats, and gate. Index is empty; direct reads used.
Added Node checks after a missing-script failure; native stream and gate step now written. Next: formatting and focused execution.
Focused checks: native example correctly fails on existing from_sign_expansion/badsign ABI mismatch; wasm build and 3-export/37-member type check pass; clippy passes. Protected dispatcher needs owner scope decision.
Type-member removal probe fails as required and declaration restored; isolated actual gate block passes node-missing and target-missing skip probes. Full gate is running.
The type-member probe and both missing-tool branches pass. Collecting every native fixture error before the owner question; no protected source changed.
Count correction from actual files: 2331 rows (nim128 128 and nim_log 49, each one above packet); 2330 native records emitted, exactly one badsign failure. Diagnostic replay covers those records separately.
Diagnostic replay of all 2330 emitted rows passes in 4.479 seconds; full 2331-row replay remains blocked by one protected ABI error. Owner question records two scope choices.
Both failure probes pass: missing Functions member rejected; in-memory wasm-wrapper nim_power argument swap rejected with 20 differences. Full gate hit read-only staticcheck cache after Rust/C checks passed; retrying with cache under target/.
Final scope: five named task files plus required note and owner question; fixtures, Cargo files, and dispatcher unchanged. Owner decision remains required before a complete gate can pass.
- 2026-12-03T10:58:39Z launcher: no commit for 60 s; 451 s elapsed. Files changed so far: docs/wasm.md, docs/worker-notes/demand-843fed6b6b474fdfaa6cda9870c45320.md, tools/gate.sh, wasm/examples/fixture_results.rs, wasm/tests/check-types.mjs, wasm/tests/replay.mjs.
- 2026-12-03T10:59:40Z launcher: no commit for 60 s; 511 s elapsed. Files changed so far: docs/wasm.md, docs/worker-notes/demand-843fed6b6b474fdfaa6cda9870c45320.md, tools/gate.sh, wasm/examples/fixture_results.rs, wasm/tests/check-types.mjs, wasm/tests/replay.mjs.
Gate retry continues with writable cache; all 2330 valid native records replay identically. Dispatcher scope question is the remaining functional blocker.
Stopping at the protected-source boundary: owner question recommends allowing the minimal sign-reader fix. Type checks, both negative probes, skip branches, clippy, and 2330-row diagnostic replay pass; full gate retry is still running after initial cache failure.
