# Worker notes: CGT-SVERIF-FIX-R2-1-NIM-PROOFS deconflict

Plan: resolve merge conflicts of origin/dev-001 into this branch in
tools/sverif/fresh_points.py and tests/sverif/generated/fresh_points.tsv.
Keep both sides' intent; regenerate the TSV from the merged generator if possible
rather than typing values (fixture rule). Then run tests/sverif.rs and the gate.

- start: inspecting conflict hunks.
- merge already committed (4ca8b4c1), no markers; verifying generator --check and sverif test
- 2026-12-07T05:28:33Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-e550bbb53cad426c9c4487db48eb2ad4.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
