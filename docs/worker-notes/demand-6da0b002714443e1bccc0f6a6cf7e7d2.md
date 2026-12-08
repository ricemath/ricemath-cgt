# Worker notes: CGT-PYPI-PAGE-FILES

Plan: write docs/python-install.md, docs/python-wheels.md, docs/python-notes.md from facts in
pyproject, wheels.yml, _native.py, _errors.py, _functions.py, pyo3 code and tests; add the three
[project.urls] keys plus Changelog (CHANGELOG.md exists); one README sentence; a plain pytest
python/tests/test_pypi_docs.py that checks the files and runs the python blocks.

- Read pyproject, gate.sh, wheels.yml, release.yml, README, _native.py, _errors.py. Facts: abi3 cp311,
  wheels on tag v*, no publish step, no sdist; env RICEMATH_CGT_LIB.
- Wrote the three docs (no trusted-publishing claim: wheels.yml has no PyPI step; no python-release.md).
- Added urls + Changelog, README sentence, test_pypi_docs.py; 19 tests pass with test_readme; ruff clean.
- Example outputs checked by hand against the ctypes layer. Next: full tools/gate.sh.
- 2026-12-08T19:20:49Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/python-install.md, docs/python-notes.md, docs/python-wheels.md, docs/worker-notes/demand-6da0b002714443e1bccc0f6a6cf7e7d2.md, python/README.md, python/pyproject.toml, python/tests/test_pypi_docs.py.
- 2026-12-08T19:21:49Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: docs/python-install.md, docs/python-notes.md, docs/python-wheels.md, docs/worker-notes/demand-6da0b002714443e1bccc0f6a6cf7e7d2.md, python/README.md, python/pyproject.toml, python/tests/test_pypi_docs.py.
- 2026-12-08T19:22:50Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: docs/python-install.md, docs/python-notes.md, docs/python-wheels.md, docs/worker-notes/demand-6da0b002714443e1bccc0f6a6cf7e7d2.md, python/README.md, python/pyproject.toml, python/tests/test_pypi_docs.py.
- 2026-12-08T19:23:50Z launcher: no commit for 60 s; 422 s elapsed. Files changed so far: docs/python-install.md, docs/python-notes.md, docs/python-wheels.md, docs/worker-notes/demand-6da0b002714443e1bccc0f6a6cf7e7d2.md, python/README.md, python/pyproject.toml, python/tests/test_pypi_docs.py.
- First gate run failed: lint forbids noqa; replaced exec with runpy (as test_readme.py does).
- Second gate run: exit 0, last line GATE GREEN. Done.
- 2026-12-08T19:24:50Z launcher: no commit for 60 s; 482 s elapsed. Files changed so far: docs/python-install.md, docs/python-notes.md, docs/python-wheels.md, docs/worker-notes/demand-6da0b002714443e1bccc0f6a6cf7e7d2.md, python/README.md, python/pyproject.toml, python/tests/test_pypi_docs.py.
