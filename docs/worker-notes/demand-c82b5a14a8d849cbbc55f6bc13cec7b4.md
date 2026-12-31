Starting by checking the number type implementation against the pinned base and retained review failures.
I will inspect only the named module, crate exports, manifests, and relevant gate checks.
Then I will make the smallest in-scope correction and run focused Rust and lint checks.
Inspection found the API exports and number core patch already present; retained errors point to crate packaging and the README example test's rlib discovery.
I am reproducing the named test first, then will adjust only the test/gate behavior if the current base still fails.
The focused README test reproduces E0463. I am checking the artifact chosen by its timestamp-based lookup; this should isolate whether stale or ambiguous build artifacts cause the failure.
