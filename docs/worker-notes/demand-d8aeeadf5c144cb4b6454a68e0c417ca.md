# Worker notes: CGT-MUTANTS-7-WYTHOFF-NIMFIELD-NIMPOS-SURREAL-NIM

Plan: read the 6 source files at the mutant lines, write tests in tests/mutants_7_wythoff_nimfield.rs
(or #[cfg(test)] modules for private fns) that kill the 14 MISSED mutants, document equivalent and
TIMEOUT mutants in docs/mutants/7-wythoff-nimfield.md, run cargo test and tools/gate.sh.
Reference values come from repository data files (tests/data/*.tsv) or exact mathematics.

- start: reading source around mutant lines.
- all 14 MISSED re-checked against code: all equivalent (same facts as review 6). cargo-mutants run was refused by the permission layer; skipped.
- wrote tests/mutants_7_wythoff_nimfield.rs (6 tests, 2.2 s, pass) and docs/mutants/7-wythoff-nimfield.md. Next: commit, gate.
- 2026-12-08T03:52:02Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: docs/mutants/7-wythoff-nimfield.md, docs/worker-notes/commit-msg.txt, docs/worker-notes/demand-d8aeeadf5c144cb4b6454a68e0c417ca.md, tests/mutants_7_wythoff_nimfield.rs.
- 2026-12-08T03:53:02Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/mutants/7-wythoff-nimfield.md, docs/worker-notes/commit-msg.txt, docs/worker-notes/demand-d8aeeadf5c144cb4b6454a68e0c417ca.md, tests/mutants_7_wythoff_nimfield.rs.
- 2026-12-08T03:54:03Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: docs/mutants/7-wythoff-nimfield.md, docs/worker-notes/commit-msg.txt, docs/worker-notes/demand-d8aeeadf5c144cb4b6454a68e0c417ca.md, tests/mutants_7_wythoff_nimfield.rs.
- 2026-12-08T03:55:03Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: docs/mutants/7-wythoff-nimfield.md, docs/worker-notes/commit-msg.txt, docs/worker-notes/demand-d8aeeadf5c144cb4b6454a68e0c417ca.md, tests/mutants_7_wythoff_nimfield.rs.
- 2026-12-08T03:56:04Z launcher: no commit for 60 s; 423 s elapsed. Files changed so far: docs/mutants/7-wythoff-nimfield.md, docs/worker-notes/commit-msg.txt, docs/worker-notes/demand-d8aeeadf5c144cb4b6454a68e0c417ca.md, tests/mutants_7_wythoff_nimfield.rs.
- 2026-12-08T03:57:05Z launcher: no commit for 60 s; 483 s elapsed. Files changed so far: docs/mutants/7-wythoff-nimfield.md, docs/worker-notes/commit-msg.txt, docs/worker-notes/demand-d8aeeadf5c144cb4b6454a68e0c417ca.md, tests/mutants_7_wythoff_nimfield.rs.
- fixed rustfmt in the test file; tools/gate.sh ends GATE GREEN. Last line: done; the cargo-mutants re-run was not possible (permission refused).
