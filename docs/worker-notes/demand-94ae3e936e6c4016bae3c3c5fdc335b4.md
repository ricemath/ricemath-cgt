# Worker notes: CGT-PYTHON-PYO3-PYRMCGT-2

Plan: add the 36 public functions of python/pyrmcgt/_functions.py TABLE to python/pyo3/src/lib.rs,
calling ricemath_cgt directly (mapping read from capi wrappers), same names and parameter names.
__init__.py selects _native_pyo3 when importable. Parity test as plain pytest in python/tests/
(project has no pytest-bdd; owner rule 0). CGT has integer functions only, so there are no f64/f32 forms.

- start: read _functions.py, lib.rs, __init__.py.
