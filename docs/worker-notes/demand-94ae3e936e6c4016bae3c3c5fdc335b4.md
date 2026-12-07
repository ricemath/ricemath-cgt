# Worker notes: CGT-PYTHON-PYO3-PYRMCGT-2

Plan: add the 36 public functions of python/pyrmcgt/_functions.py TABLE to python/pyo3/src/lib.rs,
calling ricemath_cgt directly (mapping read from capi wrappers), same names and parameter names.
__init__.py selects _native_pyo3 when importable. Parity test as plain pytest in python/tests/
(project has no pytest-bdd; owner rule 0). CGT has integer functions only, so there are no f64/f32 forms.

- start: read _functions.py, lib.rs, __init__.py.
- 2026-12-07T21:19:39Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-94ae3e936e6c4016bae3c3c5fdc335b4.md, python/pyrmcgt/_dyadic.py, python/pyrmcgt/_functions.py.
