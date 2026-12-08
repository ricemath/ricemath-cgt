# Worker notes: CGT-PYPI-PAGE-FILES

Plan: write docs/python-install.md, docs/python-wheels.md, docs/python-notes.md from facts in
pyproject, wheels.yml, _native.py, _errors.py, _functions.py, pyo3 code and tests; add the three
[project.urls] keys plus Changelog (CHANGELOG.md exists); one README sentence; a plain pytest
python/tests/test_pypi_docs.py that checks the files and runs the python blocks.

- Read pyproject, gate.sh, wheels.yml, release.yml, README, _native.py, _errors.py. Facts: abi3 cp311,
  wheels on tag v*, no publish step, no sdist; env RICEMATH_CGT_LIB.
