Task text assumes a float crate (SnCurve, libm); this crate is exact integer, no libm, no floats. I adapt the four test files to the real public API (nim, nimfield, nimpos, octal, subtraction, surreal, thermograph, wythoff, hackenbush, Dyadic).
- Plan: tests/plain_api.rs + tests/data/plain_api.tsv, tests/edge_inputs.rs (u64/i64 extremes, wrong lengths, no panic), tests/properties.rs (laws), tests/api_names.rs, gates step tools/gate.d/, CHANGELOG.d part.
- libm pin test removed (no libm). Gate not run (24 min); run focused tests only.
- 2026-12-30T20:42:45Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-29ed1034f6af4b3a9bcc233a1ff4eced.md, tests/data/plain_api.tsv, tests/edge_inputs.rs, tests/plain_api.rs.
- 2026-12-30T20:43:46Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/worker-notes/demand-29ed1034f6af4b3a9bcc233a1ff4eced.md, tests/data/plain_api.tsv, tests/edge_inputs.rs, tests/plain_api.rs.
- 2026-12-30T20:44:47Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: docs/worker-notes/demand-29ed1034f6af4b3a9bcc233a1ff4eced.md, tests/data/plain_api.tsv, tests/edge_inputs.rs, tests/plain_api.rs.
