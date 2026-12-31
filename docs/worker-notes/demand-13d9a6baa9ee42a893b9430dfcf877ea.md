Plan: create docs/pages/examples.md (missing on branch), make tests/doc_examples.rs pass; run focused tests only.
Cause of gate fail: examples_page.rs included by crate package but docs/ not in Cargo include. Plan: move its tests into tests/doc_examples.rs (excluded from package) and delete examples_page.rs.
Committed move; doc_examples 22 pass. Next: final report.
Fixed: rustfmt reordered use items, breaking guide_blocks_are_mirrored; restored and re-merged. doc_examples 22 pass. Final.
