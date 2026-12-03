Continue the retained Python ctypes implementation without changing the task plan.
Resolve reported Python type issues and verify the C export gate checks.
Preserve generated fixtures and existing public API behavior.
Run focused Python checks, then the configured project gate; record remaining blockers.
Baseline: 44 Python tests pass; pyright reproduces ten errors and an export warning. Added concrete output types, static exports, AST narrowing, and checks of required metadata and C prototypes.
Concrete output typing removes the original pyright errors. Made generated functions explicit re-exports for static analysis; corrected the new unknown-kind test to use C kind 5 rather than arbitrary low byte 255.
Python checks: 46 tests pass; ruff check/format, vulture, and refurb pass. Gate has passed Rust clippy, C export/header comparison, and 113 C smoke checks; continuing through language gates.
Gate stopped at Go staticcheck: its default cache is outside the writable checkout. Re-running unchanged gate with XDG_CACHE_HOME and tool caches under target/.
