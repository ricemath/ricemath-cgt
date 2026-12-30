Task text assumes a float crate (SnCurve, libm); this crate is exact integer, no libm, no floats. I adapt the four test files to the real public API (nim, nimfield, nimpos, octal, subtraction, surreal, thermograph, wythoff, hackenbush, Dyadic).
- Plan: tests/plain_api.rs + tests/data/plain_api.tsv, tests/edge_inputs.rs (u64/i64 extremes, wrong lengths, no panic), tests/properties.rs (laws), tests/api_names.rs, gates step tools/gate.d/, CHANGELOG.d part.
- libm pin test removed (no libm). Gate not run (24 min); run focused tests only.
