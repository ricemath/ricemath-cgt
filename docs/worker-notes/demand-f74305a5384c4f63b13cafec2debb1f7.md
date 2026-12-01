# CGT-SURREAL-NUMBERS worker notes

Review: gate fails because spec/surreal.yaml is `implemented` but check_specs reports functions in src/surreal.rs do not exist. I will read AGENTS.md, PLAN.md, the module doc, the spec, and the tests, then implement birthday, simplest_between, sign expansions, and canonical_options exactly as specified, and re-run tools/gate.sh.

Next: open the named sources and the spec checker so the signatures match what it expects.
The spec is already `implemented` and `tests/surreal.rs` replays the oracle. `src/surreal.rs` is still only the module doc, so `check_specs` reports the functions as missing. I will implement the five functions from that doc (birthday, simplest_between, sign expansions, canonical options) with checked arithmetic and no allocation, then run `cargo test --offline --test surreal`.
- 2026-12-01T09:49:17Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-f74305a5384c4f63b13cafec2debb1f7.md, spec/nimfield.yaml, src/nimfield.rs, tests/nimfield.rs.
- 2026-12-01T09:50:17Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-f74305a5384c4f63b13cafec2debb1f7.md, spec/nimfield.yaml, src/nimfield.rs, tests/nimfield.rs.
- 2026-12-01T09:51:17Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/worker-notes/demand-f74305a5384c4f63b13cafec2debb1f7.md, spec/nimfield.yaml, src/nimfield.rs, tests/nimfield.rs.
- 2026-12-01T09:52:17Z launcher: no commit for 60 s; 270 s elapsed. Files changed so far: docs/worker-notes/demand-f74305a5384c4f63b13cafec2debb1f7.md, spec/nimfield.yaml, src/nimfield.rs, tests/nimfield.rs.
- 2026-12-01T09:53:18Z launcher: no commit for 60 s; 331 s elapsed. Files changed so far: docs/worker-notes/demand-f74305a5384c4f63b13cafec2debb1f7.md, spec/nimfield.yaml, src/nimfield.rs, tests/nimfield.rs.
- 2026-12-01T09:54:19Z launcher: no commit for 60 s; 391 s elapsed. Files changed so far: docs/worker-notes/demand-f74305a5384c4f63b13cafec2debb1f7.md, spec/nimfield.yaml, src/nimfield.rs, tests/nimfield.rs.
- 2026-12-01T09:55:19Z launcher: no commit for 60 s; 451 s elapsed. Files changed so far: docs/worker-notes/demand-f74305a5384c4f63b13cafec2debb1f7.md, spec/nimfield.yaml, src/nimfield.rs, tests/nimfield.rs.
- 2026-12-01T09:56:19Z launcher: no commit for 60 s; 511 s elapsed. Files changed so far: docs/worker-notes/demand-f74305a5384c4f63b13cafec2debb1f7.md, spec/nimfield.yaml, src/nimfield.rs, tests/nimfield.rs.
- 2026-12-01T09:57:19Z launcher: no commit for 60 s; 571 s elapsed. Files changed so far: docs/worker-notes/demand-f74305a5384c4f63b13cafec2debb1f7.md, spec/nimfield.yaml, src/nimfield.rs, tests/nimfield.rs.
- 2026-12-01T09:58:19Z launcher: no commit for 60 s; 632 s elapsed. Files changed so far: docs/worker-notes/demand-f74305a5384c4f63b13cafec2debb1f7.md, spec/nimfield.yaml, src/nimfield.rs, tests/nimfield.rs.
- 2026-12-01T09:59:19Z launcher: no commit for 60 s; 692 s elapsed. Files changed so far: docs/worker-notes/demand-f74305a5384c4f63b13cafec2debb1f7.md, spec/nimfield.yaml, src/nimfield.rs, tests/nimfield.rs.
