I will inspect the specified C API mutations and the repository validation rules.
I will document any equivalent mutation and check the timeout loop's termination.
I will add only tests needed to expose observable faults, then run focused tests and the gate.
Confirmed disjoint halves make OR-to-XOR equivalent; copy_text division by one removes loop progress. Starting offline mutation scan with two workers per CPU guardrail.
Added mixed-half exported product checks and the equivalence/timeout report. Focused tests are compiling; the first mutation scan is running.
- 2026-12-06T04:56:40Z launcher: no commit for 61 s; 185 s elapsed. Files changed so far: capi/tests/mutants_17_u128_of.rs, docs/mutants/capi-17-u128-of.md, docs/worker-notes/demand-aaea2dad156a4d8ea418b0542c8a1ab0.md.
Focused test passed in 0.00 seconds and rustfmt passed. Mutation baseline passed; waiting for the scan before the complete gate.
Focused Clippy passed with warnings denied. Full mutation scan continues; no production source changes are needed.
The first scan reproduced the copy_text division-by-one TIMEOUT at 130 seconds; other mutations are still being processed.
Mutation scan remains active after the expected timeout. The equivalent-mutant proof and focused test are complete; next steps are the repeat scan and full gate.
The first scan reports exactly the expected OR-to-XOR MISSED so far, consistent with disjoint-bit equivalence. Waiting for its final summary.
First scan finished: 77 tested, 60 caught, 15 unviable, one equivalent MISSED and one TIMEOUT. Started the required second scan with two workers.
- 2026-12-06T05:01:46Z launcher: no commit for 60 s; 490 s elapsed. Files changed so far: capi/tests/mutants_17_u128_of.rs, docs/mutants/capi-17-u128-of.md, docs/worker-notes/demand-aaea2dad156a4d8ea418b0542c8a1ab0.md.
Second mutation baseline passed; auto-selected timeout is 141 seconds. Gate already uses a writable Wine runtime directory, so no repository workaround is needed.
Second scan continues without additional findings so far. Production sources remain untouched; validation is the remaining work.
Waiting for the second scan, including its deliberately bounded timeout run; focused test, format and Clippy checks remain green.
Second scan reproduced the same copy_text TIMEOUT at its 141-second limit. No original-code bug has been identified.
Checked file scope and line count: only the new test, report and required worker notes are present, well below 400 lines. Awaiting final repeat-scan summary.
Second scan finished with identical counts and findings. Starting full workspace tests, then the declared project gate.
Workspace and gate validation are running; gate uses /usr/bin/find through an exported function to preserve NUL-delimited filenames from the installed wrapper.
Full workspace tests are progressing successfully, including the core integer and boundary suites. Waiting for gate completion.
Workspace tests finished and gate passed prerequisite regressions, fixture integrity, specs, rustdoc and formatting; remaining gate checks are running.
Gate passed full-workspace Clippy, lint-baseline self-tests, C/JavaScript/Python/shell lint, and is progressing through its Rust test suites.
Gate Rust tests and doctests passed; validation report matches. The no_std and language-binding checks are next.
Gate no_std host tests are progressing without failures. Continuing to wait for cross-target and binding checks.
Gate passed no_std host tests, docs, microcontroller builds, C header/symbol checks, C smoke tests and C examples. Language-port checks are running.
Go lint reports zero issues; race-detector tests are running. No validation failure has required changes.
Go race-detector tests passed for both pure Go and C interop. Continuing the unchanged project gate.
Go tests and benchmarks passed. Cross-platform builds are now running, including WebAssembly and a big-endian target.
Go cross-builds and all 5,191 Perl assertions passed. WebAssembly build and type checks passed; fixture replay is running.
WebAssembly replay matched 2,331 rows; all 104 Python binding tests passed. MATLAB generation and lint passed; compiled gateway tests are running.
MATLAB tests and replay passed with zero differences; all 19 Excel tests passed. Final XLL compilation, lint and runtime harness remain.
Gate passed through XLL lint but Wine could not create its server directory under read-only /run/user/1000 despite the gate's runtime override. Checking executable resolution for a test-environment fix.
TMPDIR override did not fix Wine startup. The resolved wine command is a shell wrapper; trying the installed native Wine loader and server directly without reading external source.
Native Wine loader/server also fails at the same read-only runtime directory. All gate stages through XLL lint passed; the XLL harness remains blocked by the environment.
Finished: test and report complete; both mutation scans agree; workspace tests, formatting and Clippy pass. Gate passed through XLL lint but cannot run the final Wine harness because its runtime directory is read-only; documented the limitation, with production sources unchanged.
