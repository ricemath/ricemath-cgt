KEY_TAIL: SVERIF-FIX-1-SKIPPED-CHECKS
TITLE: SVERIF fix 1: add the checks that SVERIF-2 marked SKIPPED (finding F1)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md. Add tests to tests/sverif.rs for the dod.md statements that the report marks SKIPPED: error variants and argument names (D3.1 to D3.14), field and game properties (D4.1 to D4.18), and the Rust-side function list (D1.x). It may change tests/sverif.rs and docs/sverif/report.md only. No ignored test exists yet; if a new test fails, mark it `#[ignore = "SVERIF F<n>: <one line>"]` and name it in the report. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tests/sverif.rs, when `cargo test --offline --test sverif` runs, then each new test of a D3 error statement passes or is ignored with a finding id.
2. Given the nim field laws of D4.1 to D4.4, when the property tests run, then they pass for fresh inputs.
3. Given docs/sverif/report.md, when it is read, then no statement of D1, D3 and D4 is SKIPPED without a reason.

KEY_TAIL: SVERIF-FIX-2-BINDINGS-DOCS-CHECKS
TITLE: SVERIF fix 2: check the binding replay tests and the docs (finding F1)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md. Read each replay test of capi/, go/, go/cgo/, wasm/ and python/ that is on the base, name any function or error variant it does not cover (D5.1 to D5.11), and read the docs of each public item (D6.1 to D6.6, D7.1 to D7.6). It may change docs/sverif/report.md and tests/sverif.rs only. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each binding surface on the base, when its replay test is read, then the report lists the functions and error variants it does not cover.
2. Given each public item of src/, when its doc is read, then the report states whether units, range and citation are present.
3. Given the report, when it is read, then D5, D6 and D7 have yes or no with evidence.
