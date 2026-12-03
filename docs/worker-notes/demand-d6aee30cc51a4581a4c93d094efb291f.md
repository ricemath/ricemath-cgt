Will fix the reported Python export and argument typing findings within the existing binding implementation.
Read PLAN.md and repository rules first; preserve the task plan and core behavior.
Run focused Python validation and the configured project gate before handing back the change.
Reproduced eight Pyright errors and one warning; replaced dynamic __all__ with the stub's explicit exports and clarified ctypes input annotations. Ruff lint and format checks pass; running Python tests, Pyright, and Refurb next.
Explicit __all__ also required explicit bindings for static analysis; added assignments from the existing function factory. Pyright now reports zero errors and warnings; all 99 Python tests, Ruff lint/format, and Refurb pass. Full gate is running.
Verified all 36 factory functions remain exported as identical callable objects, with no missing or extra public names. Gate continues through Rust and C replay checks without failures; no further code changes are needed.
Gate passed Rust, no_std, C smoke, and Go build/vet, then Staticcheck failed writing its external read-only cache. Rerunning the unchanged gate with tool caches directed into target/.
Gate retry is progressing with writable caches; repeated Rust checks remain green. Waiting for the remaining language checks and final Python gate step.
Gate retry has completed both Rust test modes and is advancing to the remaining language checks; no failures reported on retry so far.
Writable caches resolved the environment failure: Staticcheck and golangci-lint pass with zero issues. Gate is running Go race tests before its remaining bindings checks.
Go race-test phase is still running without new failure output; continuing to wait for the full gate completion.
Continued waiting on the unchanged full gate; Python lint, type checks, tests, and export parity have already passed independently.
Go race tests and benchmark smoke runs passed; gate is checking cross-platform Go builds next.
Cross-platform Go builds continue without failure output; retaining the completed Python fixes while the full gate runs.
Gate retry passed Go checks but the launcher's find shim truncated the NUL-separated Perl file list into an invalid filename. Confirmed via subprocess output; rerunning unchanged gate with find delegated to /usr/bin/find and writable caches retained.
Final gate retry is progressing through the Rust checks with both environment workarounds in effect; no repository configuration changes were made.
Repeated standard Rust, C, and WebAssembly tests passed; no_std Rust checks are in progress in the final gate retry.
Final gate retry passed Rust/no_std, C checks, and Go linters; Go race tests are running again as required by the unmodified gate.
Waiting for the final gate's Go race phase to finish; no new code changes or failures.
Go race/cross builds and all Perl checks passed, including 4,146 Perl tests. Gate is now running WebAssembly and final Python validation.
Finished: reported typing/export findings are fixed; Pyright has zero errors/warnings, Refurb and Ruff pass, and the full gate exits 0 with GATE GREEN (99 Python tests passed in 0.66 seconds). Gate required writable target caches and system find because of launcher environment issues; no gate or core changes.
