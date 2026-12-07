Task CGT-PYTHON-WHEEL-PYRMCGT rev3: fix gate wheel step.
Review: pip wheel treats `python` as a requirement name (no ./), fails with --no-index.
Plan: use ./python path, rerun gate, commit.
- changed pip wheel arg to ./python (line 349); running gate next
