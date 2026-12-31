Starting by checking the number type implementation against the pinned base and retained review failures.
I will inspect only the named module, crate exports, manifests, and relevant gate checks.
Then I will make the smallest in-scope correction and run focused Rust and lint checks.
Inspection found the API exports and number core patch already present; retained errors point to crate packaging and the README example test's rlib discovery.
I am reproducing the named test first, then will adjust only the test/gate behavior if the current base still fails.
The focused README test reproduces E0463. I am checking the artifact chosen by its timestamp-based lookup; this should isolate whether stale or ambiguous build artifacts cause the failure.
Updated the README example harness to give rustc all discovered rlib directories while retaining crate-specific selection for `--extern`.
Next I am running rustfmt and the formerly failing focused test, then the lint check.
The README regression passes after adding all dependency artifact directories; removed one unused local from that helper.
I will now verify number unit tests, clippy on the affected test target, and the repository lint baseline checker.
Final focused checks passed: the README test, four `number::tests`, clippy for `doc_examples`, lint baseline checker, and offline cargo package creation with the local patch.
The full gate was not run because the run instructions prohibit it and its measured duration exceeds the session budget; I am reviewing the final diff and recording that limit.
