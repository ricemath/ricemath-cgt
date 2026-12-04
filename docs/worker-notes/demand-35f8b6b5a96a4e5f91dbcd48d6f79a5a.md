Implement the thermograph C export within the named binding files.
Read the core representation and existing pointer/error conventions first.
Write failing unit tests, add the export, regenerate the header, and extend C smoke/replay coverage.
Run focused C API tests and the project gate; record any scope blocker.
Confirmed the scoped signature is unchanged; Thermograph has private fields and only read accessors. Applied the explicit skip rule rather than change the protected core or reinterpret its Rust layout. Documented the reason; next regenerate the header and run focused tests and the gate.
Header regeneration made no change and --check passed. Existing C API unit tests passed (20 tests); integration replay is running, followed by the full gate. No export or new test is applicable to the explicitly skipped function.
Focused C API suite passed: 20 unit tests, 5 integration tests, and 2 replay/thread tests. Gate passed lint checks and reached workspace tests; no failures so far.
Workspace tests are passing so far, including core thermograph coverage. Full gate remains in progress; the documented skip is the only task change.
Workspace suite and validation report checks passed. Gate now checks no_std and the remaining language bindings; no implementation is added under the explicit unrepresentable-function exception.
Gate stopped during no_std test compilation: rustc-LLVM reported No space left on device (exit 101). Focused C API tests, header check, workspace tests, lint, and validation report had passed. Remaining gate checks are blocked by machine storage; task rules forbid deleting files outside named paths.
Disk space became available again (1.9 GiB). Retrying the unchanged gate with CARGO_PROFILE_DEV_DEBUG=0, CARGO_PROFILE_TEST_DEBUG=0, and CARGO_INCREMENTAL=0 to reduce storage, without deleting any files or changing repository configuration.
Reduced-storage gate retry is running; lint and focused checks remain green. Waiting for full gate completion.
