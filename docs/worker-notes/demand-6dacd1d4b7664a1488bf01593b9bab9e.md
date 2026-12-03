Port the Rust replay helpers and Hackenbush API into the three authorized Go files.
Write tests first and confirm they fail before implementing the API.
Preserve exact fixture comparisons, error names, validation order, and standard-library-only dependencies.
Run focused Go race tests, a deliberate replay mutation, and the project gate.
CodeGraph status verified this checkout, but the index contains zero files; direct repository reads are the fallback. Rust replay uses exact text equality with no floating-point tolerances. Read API validation and all source property tests.
