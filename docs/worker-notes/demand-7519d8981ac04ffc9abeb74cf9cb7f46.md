Task CGT-PYTHON-WHEEL-PYRMCGT rev3: fix gate wheel step.
Review: pip wheel treats `python` as a requirement name (no ./), fails with --no-index.
Plan: use ./python path, rerun gate, commit.
- changed pip wheel arg to ./python (line 349); running gate next
- 2026-12-07T19:28:43Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-7519d8981ac04ffc9abeb74cf9cb7f46.md, tools/gate.sh.
- 2026-12-07T19:29:43Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-7519d8981ac04ffc9abeb74cf9cb7f46.md, tools/gate.sh.
- 2026-12-07T19:30:43Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/worker-notes/demand-7519d8981ac04ffc9abeb74cf9cb7f46.md, tools/gate.sh.
- 2026-12-07T19:31:44Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: docs/worker-notes/demand-7519d8981ac04ffc9abeb74cf9cb7f46.md, tools/gate.sh.
- 2026-12-07T19:32:44Z launcher: no commit for 60 s; 331 s elapsed. Files changed so far: docs/worker-notes/demand-7519d8981ac04ffc9abeb74cf9cb7f46.md, tools/gate.sh.
- 2026-12-07T19:33:44Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: docs/worker-notes/demand-7519d8981ac04ffc9abeb74cf9cb7f46.md, tools/gate.sh.
- 2026-12-07T19:34:46Z launcher: no commit for 60 s; 453 s elapsed. Files changed so far: docs/worker-notes/demand-7519d8981ac04ffc9abeb74cf9cb7f46.md, tools/gate.sh.
- 2026-12-07T19:35:46Z launcher: no commit for 60 s; 514 s elapsed. Files changed so far: docs/worker-notes/demand-7519d8981ac04ffc9abeb74cf9cb7f46.md, tools/gate.sh.
- 2026-12-07T19:36:47Z launcher: no commit for 60 s; 574 s elapsed. Files changed so far: docs/worker-notes/demand-7519d8981ac04ffc9abeb74cf9cb7f46.md, tools/gate.sh.
- gate running (>10 min so far, moved to background); waiting for result
- wheel step passed (pyrmcgt installed in target/wheel-venv); gate in XLL steps
