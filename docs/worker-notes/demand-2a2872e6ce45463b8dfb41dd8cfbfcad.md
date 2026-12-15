I will update the release workflow to use the organisation token only in the publish step.
I will first adjust the release-workflow checks and prove rejection of a misplaced token.
I will preserve the existing release safeguards and run the focused checks and project gate.
Only the workflow, its test files, and this required work record will change.
The focused test rejected the original OIDC workflow; the workflow now uses the organisation secret, and I am checking the positive and misplaced-token cases before the full gate.
The three focused release tests pass, including duplicate and moved tokens at job level and in another step; all 78 prerequisite tests pass, and the full offline gate is progressing through the language checks.
- 2026-12-15T01:37:03Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-2a2872e6ce45463b8dfb41dd8cfbfcad.md.
The offline gate has passed workflow checks, fixture/spec validation, formatting and linting; Rust test suites are passing so far, and I am waiting for the remaining gate stages.
The default Rust tests, C-wrapper tests, wasm tests and doctests passed; the gate now checks no_std mode and the remaining ports. No scope changes or external inputs were needed.
- 2026-12-15T01:39:05Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-2a2872e6ce45463b8dfb41dd8cfbfcad.md.
The no_std host suites continue to pass; the full gate is still running, with no failures reported and no further implementation changes needed.
The no_std tests, documentation checks, embedded builds and C API checks passed; the gate is now running the Go checks and remaining port checks.
Go formatting and static analysis passed with zero issues; the gate is running race-detector tests and benchmarks before the remaining language checks.
- 2026-12-15T01:42:39Z launcher: no commit for 60 s; 486 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-2a2872e6ce45463b8dfb41dd8cfbfcad.md.
Go race-detector tests are still running without new output; I am waiting for the required gate rather than skipping its checks.
The Go core and cgo race-detector tests passed; the gate remains active and I am waiting for its remaining checks.
Go benchmarks passed and cross-platform Go builds are running; all implementation work is complete, pending the required full-gate result.
The gate stopped at the standalone Go-module copy: tar rejected its archive. All earlier checks passed; I am inspecting that gate command to identify an environment issue without changing unrelated files.
The worker Git shim produced a non-tar stream, while /usr/bin/git produced a valid 51-entry archive. I am rerunning the unchanged gate with /usr/bin first on PATH so the archive check uses real Git.
The gate rerun with system Git again passed all prerequisite and lint checks and is progressing through the cached Rust tests.
- 2026-12-15T01:47:13Z launcher: no commit for 60 s; 761 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-2a2872e6ce45463b8dfb41dd8cfbfcad.md.
The rerun continues through Rust verification without failures; system Git remains the only environment adjustment, and repository scope is unchanged.
The rerun passed default Rust, C-wrapper, wasm and doctest suites again; the unchanged gate is continuing through no_std verification.
The rerun is completing no_std verification with no failures; I am keeping the gate intact and waiting for the standalone Go archive check and later port checks.
The rerun passed no_std, embedded and C checks, plus Go static analysis; Go race-detector tests are running again before the archive check.
- 2026-12-15T01:51:17Z launcher: no commit for 60 s; 1005 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-2a2872e6ce45463b8dfb41dd8cfbfcad.md.
System Git resolved the archive failure: the rerun passed Go race tests, benchmarks and cross builds and entered standalone-module tests successfully.
Standalone Go tests passed. Ada build, formatting, proofs and tests passed (gnatcheck unavailable and skipped by the gate); Perl syntax, lint and formatting passed, with Perl tests running now.
The rerun passed standalone Go, Ada, Perl (including its standalone tarball) and wasm fixture replay, then npm pack failed because the home cache is read-only. I will rerun with npm_config_cache under target/ and npm offline mode, retaining system Git.
The third gate run uses real Git and a writable offline npm cache. Its prerequisite and lint checks passed; cached Rust test binaries are running without failures.
- 2026-12-15T01:55:19Z launcher: no commit for 60 s; 1247 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-2a2872e6ce45463b8dfb41dd8cfbfcad.md.
The third run has passed core Rust tests and is finishing the C-wrapper tests; no failures or further code changes have occurred.
The third run passed no_std tests, doctests, documentation builds and C smoke checks; it is proceeding to the ports with the environment fixes retained.
Go race-detector tests are still running on the third gate attempt; no new errors have been reported, and the patch remains unchanged.
The third run passed all Go checks, including standalone-module tests, then passed Ada checks and reached Perl formatting; npm cache validation is still ahead.
- 2026-12-15T01:59:52Z launcher: no commit for 60 s; 1519 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-2a2872e6ce45463b8dfb41dd8cfbfcad.md.
The writable offline npm cache resolved the packaging failure: all wasm README tests now pass. Perl standalone packaging also passed, and the gate has reached Python/PyO3 checks.
Python ctypes tests passed (165 passed, 3 skipped); the PyO3 wheel built successfully and its installed-package replay is running. All workflow tests remain green.
Installed-wheel tests and user-page checks passed. MATLAB/Octave replay reported zero differences and all tests passed; the gate is now checking Excel metadata, TypeScript, lint and formatting.
The third run passed Python, MATLAB and Excel lint but Excel runtime tests failed because /usr/bin-first PATH selected Node without TypeScript support. I am checking the installed default Node to retain it while selecting real Git.
The default /usr/local/bin/node has TypeScript stripping support. The next full gate run keeps /usr/local/bin ahead of /usr/bin, selecting that Node and real Git, with the same writable offline npm cache.
The fourth full run passed prerequisite and lint checks with the intended Node and Git binaries; Rust tests are progressing, with no implementation changes since the focused tests passed.
The fourth run passed default Rust and wrapper suites and continues through no_std verification; no new failures have appeared with the corrected tool selection.
- 2026-12-15T02:05:24Z launcher: no commit for 60 s; 1852 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-2a2872e6ce45463b8dfb41dd8cfbfcad.md.
The fourth run passed no_std, embedded, C and Go static checks. Go race-detector tests are still running; the release patch and its passing focused tests remain unchanged.
The fourth run passed standalone Go and available Ada checks and is running Perl validation; no new environment or code failures have appeared.
The fourth run passed Perl repository and standalone-package tests and has reached wasm validation; corrected Node selection will be exercised by the later Excel runtime tests.
- 2026-12-15T02:08:56Z launcher: no commit for 60 s; 2064 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-2a2872e6ce45463b8dfb41dd8cfbfcad.md.
The fourth run passed wasm packaging/examples and Python ctypes tests (165 passed, 3 skipped); the installed-wheel checks are running before MATLAB and Excel validation.
About five minutes remain. Python and installed-wheel tests passed, and MATLAB tests are running; I am waiting for Excel/XLL and the final gate result, with all task changes already complete.
MATLAB/Octave tests passed with zero replay differences. Excel metadata and TypeScript checks passed; lint and runtime tests are next with the TypeScript-capable Node binary.
- 2026-12-15T02:11:59Z launcher: no commit for 60 s; 2247 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-2a2872e6ce45463b8dfb41dd8cfbfcad.md.
The corrected Node selection resolved the Excel failure: all 20 Excel runtime tests and the add-in build passed. XLL Windows static and cross builds passed; XLL C lint is running now.
All gate stages through XLL build and lint passed. The final Wine harness could not start because wineserver tried to create its runtime directory on read-only /run/user/1000; I am checking whether a writable runtime directory lets that last check run.
The gate already sets XDG_RUNTIME_DIR under target/ for Wine, but the selected launcher still attempted /run/user/1000. I am checking binary selection and directory permissions before the final report; the full gate has not reached GATE GREEN.
Final: the workflow uses only secrets.CARGO_REGISTRY_TOKEN in its conditional publish step, and focused positive/misplaced-token tests pass. Every full-gate stage before the final Wine harness passed with corrected tool/cache selection; Wine remains blocked by read-only /run/user/1000 despite the gate providing a writable mode-0700 runtime directory. No publishing, tagging, pushing or unrelated source edits were performed; GATE GREEN was not reached.
