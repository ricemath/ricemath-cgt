I will inspect the repository rules and the existing verification repairs.
I will repair the two Python static-type findings without weakening checks or runtime coverage.
I will run focused Python checks and relevant verification tests; the full gate belongs to factory checks.
Reproduced both reported Pyright errors. Added typing.cast for deliberately invalid inputs; it preserves the float object and both runtime rejection checks. Next: run static checks and the binding tests.
Pyright now passes. Ruff requested a quoted cast type; corrected it without a lint exception. The focused mw-test invocation is running; next verify runtime coverage and disposition tests.
The complete affected Python file passed: 62 tests in 0.65 seconds. Pyright reports zero errors and Ruff check/format pass. mw-test also misroutes the Rust node id to a zero-test filter; next use the explicit focused Cargo command.
Finished: the focused Cargo disposition test passed (1 passed), and parts regeneration succeeded. Both reported lint findings are fixed; the affected Python file has 62 passing tests, Pyright zero errors, and Ruff check/format pass. The full gate remains for factory validation as required.
