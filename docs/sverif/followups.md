# Open follow-ups after independent recheck 5

Grade B, checked 2027-01-01 against base `3a5ca6203cb80722aff8a02ed698e9b89bba64c4`.
Only current open findings and limits are listed here. Closed findings F1a (D3.9)
and F2 (D5.1) and their executable evidence are recorded in report.md.

KEY_TAIL: SVERIF-FIX-R4-2-FUZZ-CALL-COUNTS

- D3.15: cannot be closed (F1b, B). `r3_fuzz_*` and `fuzz_thermograph_never_panics` pass with measured bounds, but most functions are below the specified 100000 calls. A follow-up must meet that sampling requirement within the short test budget or obtain an owner-approved criterion change. Finite fuzzing still cannot prove every input. The recheck changes no criterion.

KEY_TAIL: SVERIF-FIX-R4-3-OCTAL-BOOK-AND-COUNT

- D4.9: cannot be closed (F1c, B, source limit). `PROVENANCE.md` and `spec/octal.yaml` record no read Winning Ways table. Supply a permitted edition, the relevant table for 0.77 and 0.137 and its locator, record provenance before reading, and compare through generated data. GPL/LGPL engines and Numerical Recipes are forbidden. Existing route O/S checks are not book evidence.

KEY_TAIL: SVERIF-FIX-R4-4-REMAINING-VERIFICATION

- F3 (B, tool limit): `cargo public-api --version` must succeed before an exhaustive API diff can be recorded. The current compile probe and source-item audit are narrower evidence.
- F4 (B, source limit): non-Wythoff upstream comparisons need an authorized independent source. `tools/sverif/fresh_points.py --check` validates internal routes and five mpmath Wythoff comparisons, without filling missing upstream values.
- F6 / D1.17 (B): `Cargo.toml` declares the approved num_core dependency and checked vendor patch. Obtain owner-approved alignment of the dependency-free statement with the explicit exception in `AGENTS.md`; the recheck changes no plan, criterion or implementation.
- F5 / D7.6 (B): the factory must run `tools/gate.sh` on the final head, exit 0 and observe GATE GREEN as its last line. This session explicitly forbids a whole-gate command. Historical passes do not prove this head.
