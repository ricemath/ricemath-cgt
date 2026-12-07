# Worker notes demand-deccdd4c

Plan: add python/pyo3 cargo package (cdylib, pyo3 0.30.1 abi3-py311, root lints copied), exception classes built at module init with type() to match _errors.py (multi-base), a status-conversion from ricemath_cgt::Error mirroring capi status codes, gate step building/clippy of python/pyo3 that places the .so in target/pyo3, and plain pytest test python/tests/test_bdd_pyo3_errors.py (owner: no pytest-bdd).
- built pyo3 package; clippy check rerun after underscore rename
- squashed wip commits to drop python/pyo3/target build output; added python/.gitignore entry
- 2026-12-07T20:09:18Z launcher: no commit for 60 s; 372 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-deccdd4c4b0e4b81a71ef7939b882271.md, python/.gitignore, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/test_bdd_pyo3_errors.py, tools/gate.sh.
- focused tests 5 pass; ruff fixed; next run full gate
- rebuilt; running full gate
- 2026-12-07T20:11:52Z launcher: no commit for 60 s; 526 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-deccdd4c4b0e4b81a71ef7939b882271.md, python/.gitignore, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/test_bdd_pyo3_errors.py, tools/gate.sh.
- 2026-12-07T20:12:58Z launcher: no commit for 60 s; 592 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-deccdd4c4b0e4b81a71ef7939b882271.md, python/.gitignore, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/test_bdd_pyo3_errors.py, tools/gate.sh.
- 2026-12-07T20:14:03Z launcher: no commit for 64 s; 657 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-deccdd4c4b0e4b81a71ef7939b882271.md, python/.gitignore, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/test_bdd_pyo3_errors.py, tools/gate.sh.
- 2026-12-07T20:15:11Z launcher: no commit for 64 s; 725 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-deccdd4c4b0e4b81a71ef7939b882271.md, python/.gitignore, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/test_bdd_pyo3_errors.py, tools/gate.sh.
- 2026-12-07T20:16:26Z launcher: no commit for 60 s; 800 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-deccdd4c4b0e4b81a71ef7939b882271.md, python/.gitignore, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/test_bdd_pyo3_errors.py, tools/gate.sh.
