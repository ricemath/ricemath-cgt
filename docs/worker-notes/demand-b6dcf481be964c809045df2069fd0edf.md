Continue the retained Python ctypes implementation and resolve gate review failures.
Inspect C export linting and the expected export list before editing.
Preserve binding acceptance tests; run focused checks and the full project gate.
The C symbol comparison omitted digits in header names, excluding the added 128-bit exports; expanded its name pattern.
Workspace Clippy passes. Python Ruff exposed PYI056 in __all__.extend; changed it to list augmentation and started focused binding tests.
Focused tests found five assertions using a spaced error kind name; the C API returns invalid_input. Corrected the binding test expectation without changing error propagation.
