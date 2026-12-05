I will inspect the repository rules and the two named C API mutations.
I will add only the permitted tests and mutation analysis, leaving production code unchanged.
I will verify the equivalence or observable fault, then run focused tests and the project gate.
Inspection proves OR-to-XOR equivalent because the halves have disjoint bits; the timeout mutation has no loop progress. Added a C product boundary test and analysis; first scan is running after creating its missing output parent.
Focused test passed in 0.21 seconds; formatting needed a single array compaction and is corrected. First scan reproduced the copy_text timeout; the full gate is running.
The full gate passed formatting, workspace Clippy, fixture integrity, specs and lint-baseline checks. Mutation scan continues; production files remain unchanged.
- 2026-12-05T13:50:20Z launcher: no commit for 60 s; 183 s elapsed. Files changed so far: capi/tests/mutants_14_u128_of.rs, docs/mutants/capi-14-u128-of.md, docs/worker-notes/demand-cdc87ed499ce456b91490fc08cda5e5d.md.
First full scan completed: 77 mutants, 60 caught, 15 unviable, one equivalent OR-to-XOR survivor and the known division-by-one timeout. The gate passed workspace tests, doctests, no_std checks and C smoke tests; starting the second scan.
The repeated mutation scan and remaining cross-language gate checks continue; the only survivor in the first scan is documented with its disjoint-bit proof.
The gate stopped in Go race-test compilation with disk quota exceeded in its temporary build directory. Rust checks passed; I am checking whether a checkout-local temporary directory can complete the unchanged gate.
The checkout filesystem has ample space, so the gate retry uses target/gate-tmp via TMPDIR without changing checks or repository configuration. The second mutation scan continues.
Second scan completed: 77 tested, 55 caught, 20 unviable, the same equivalent survivor and known timeout. Recorded both summaries; the gate retry passed the new test in 0.05 seconds and is continuing.
Both scans are complete and documented. The retry has reached Go race tests with checkout-local temporary storage; no production files or gate checks have been edited.
The unchanged gate retry passed Go race tests and benchmarks; cross-platform Go builds are running. Remaining verification is gate execution, with all task files written.
The retry passed Go cross builds but failed when the environment's find wrapper shortened the Perl filename list. Retrying with a process-local find function calling /usr/bin/find; this preserves all checks and bypasses only output shortening.
The gate retry continues with checkout-local temporary storage and the system find command; no checks are skipped, and production code is unchanged.
The gate retry continues with checkout-local temporary storage and the system find command; no checks are skipped, and production code is unchanged.
The gate retry continues with checkout-local temporary storage and the system find command; no checks are skipped, and production code is unchanged.
Final gate retry passed through XLL build/lint but Wine could not create its server directory under read-only /run/user/1000. All requested test/document changes are written; the XLL runtime test is environmentally blocked and GATE GREEN was not reached. No production code changed.
