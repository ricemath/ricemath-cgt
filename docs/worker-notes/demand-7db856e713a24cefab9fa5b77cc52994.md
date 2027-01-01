I will inspect the repository rules and the existing verification repairs.
I will repair the two Python static-type findings without weakening checks or runtime coverage.
I will run focused Python checks and relevant verification tests; the full gate belongs to factory checks.
Reproduced both reported Pyright errors. Added typing.cast for deliberately invalid inputs; it preserves the float object and both runtime rejection checks. Next: run static checks and the binding tests.
Pyright now passes. Ruff requested a quoted cast type; corrected it without a lint exception. The focused mw-test invocation is running; next verify runtime coverage and disposition tests.
