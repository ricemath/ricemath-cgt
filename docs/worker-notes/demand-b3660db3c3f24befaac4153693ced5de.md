Plan: fix the retained review findings: (1) tests/doc_examples.rs readme example cannot find crate ricemath_cgt; (2) go/NOTICE differs from root NOTICE (Go licence test). Check git status, then fix the smallest failing items, run focused tests only, commit.
Note: not running whole gate (refused/too slow).
- go/NOTICE copied from root NOTICE; go licence test run
- last: committed; focused tests pass (number unit tests 4/4, doc_examples 19/19, go licence test ok)
