I will inspect the retained wheel-test failure and the gate prerequisite checks.
I will keep the existing task plan and fail-fast gate behavior, and update the focused regression coverage as needed.
I will run the affected tests and relevant checks without running the full gate, as the session requires.
The retained assertion requires an old local maturin check; startup already checks maturin. The first test attempt could not collect without the C library, so I am building that prerequisite before reproducing the assertion and updating its coverage.
