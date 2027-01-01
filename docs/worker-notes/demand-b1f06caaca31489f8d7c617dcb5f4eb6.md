I will inspect the plan and number-form generator, then complete the nine assigned module lists.
I will preserve existing signatures and fixtures and adjust only readers affected by generated forms.
I will run focused Rust tests and applicable lint/generator checks; the factory owns the full gate.
The generator found 37 exact-only functions and emitted nine lists, with no generated wrappers or source changes. I clarified reasons by module and added a coverage test; checking it and generator consistency next.
Coverage test and number-form consistency passed. Rustfmt requested layout changes in the new test, which are applied; workspace Clippy, exact fixture tests, lint self-tests and ruff are running. No wrapper exists, so downstream readers need no changes.
