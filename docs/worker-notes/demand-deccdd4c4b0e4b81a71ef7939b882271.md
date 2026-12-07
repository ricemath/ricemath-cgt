# Worker notes demand-deccdd4c

Plan: add python/pyo3 cargo package (cdylib, pyo3 0.30.1 abi3-py311, root lints copied), exception classes built at module init with type() to match _errors.py (multi-base), a status-conversion from ricemath_cgt::Error mirroring capi status codes, gate step building/clippy of python/pyo3 that places the .so in target/pyo3, and plain pytest test python/tests/test_bdd_pyo3_errors.py (owner: no pytest-bdd).
- built pyo3 package; clippy check rerun after underscore rename
- squashed wip commits to drop python/pyo3/target build output; added python/.gitignore entry
