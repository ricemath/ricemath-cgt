# Worker notes: CGT-MUTANTS-7-WYTHOFF-NIMFIELD-NIMPOS-SURREAL-NIM

Plan: read the 6 source files at the mutant lines, write tests in tests/mutants_7_wythoff_nimfield.rs
(or #[cfg(test)] modules for private fns) that kill the 14 MISSED mutants, document equivalent and
TIMEOUT mutants in docs/mutants/7-wythoff-nimfield.md, run cargo test and tools/gate.sh.
Reference values come from repository data files (tests/data/*.tsv) or exact mathematics.

- start: reading source around mutant lines.
