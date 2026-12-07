# Worker notes: CGT-SVERIF-FIX-R2-1-NIM-PROOFS deconflict

Plan: resolve merge conflicts of origin/dev-001 into this branch in
tools/sverif/fresh_points.py and tests/sverif/generated/fresh_points.tsv.
Keep both sides' intent; regenerate the TSV from the merged generator if possible
rather than typing values (fixture rule). Then run tests/sverif.rs and the gate.

- start: inspecting conflict hunks.
- merge already committed (4ca8b4c1), no markers; verifying generator --check and sverif test
