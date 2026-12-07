# demand-09fac2cd1cf24d20a994a5f0adbdb952 (CGT-SVERIF-FIX-R2-5 rev 2)
Review finding: prior diff e76e1a69 touched only binding tests, no non-test deliverable.
Plan: keep production binding files unchanged; check binding tests vs the three DoD items,
fill gaps, and record D5.5-D5.9 closure in docs/sverif/report.md (allowed path) so the diff
carries the report deliverable. Run gate.sh before commit.
- start: reading report.md and the binding tests.
- merged R2-2 regenerated fresh_points.tsv with dyadic/list rows: python and wasm fresh replays now filter integer-only functions.
- added go/cgo fresh replay (pure Go + cgo vs oracle), corrupted-expectation and status-kind tests; report D5.5-D5.9 updated; gate running.
- gate 1 failed: cgo fresh test printed InvalidInput as error:invalid:code; oracle text is error:InvalidInput. Fixed; gate re-run.
- 2026-12-07T05:19:48Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-09fac2cd1cf24d20a994a5f0adbdb952.md, go/cgo/cgtcgo_test.go, python/tests/test_replay.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py, wasm/tests/replay.mjs.
- 2026-12-07T05:20:49Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-09fac2cd1cf24d20a994a5f0adbdb952.md, go/cgo/cgtcgo_test.go, python/tests/test_replay.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py, wasm/tests/replay.mjs.
- 2026-12-07T05:22:49Z launcher: no commit for 60 s; 361 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-09fac2cd1cf24d20a994a5f0adbdb952.md, go/cgo/cgtcgo_test.go, python/tests/test_replay.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py, wasm/tests/replay.mjs.
- 2026-12-07T05:23:50Z launcher: no commit for 60 s; 422 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-09fac2cd1cf24d20a994a5f0adbdb952.md, go/cgo/cgtcgo_test.go, python/tests/test_replay.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py, wasm/tests/replay.mjs.
- 2026-12-07T05:25:20Z launcher: no commit for 60 s; 512 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-09fac2cd1cf24d20a994a5f0adbdb952.md, go/cgo/cgtcgo_test.go, python/tests/test_part1.py, python/tests/test_replay.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py, wasm/tests/replay.mjs.
- 2026-12-07T05:26:21Z launcher: no commit for 60 s; 573 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-09fac2cd1cf24d20a994a5f0adbdb952.md, go/cgo/cgtcgo_test.go, python/tests/test_part1.py, python/tests/test_replay.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py, wasm/tests/replay.mjs.
