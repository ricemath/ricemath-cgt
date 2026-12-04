I will inspect the repository rules and the two named C API mutation sites.
I will distinguish equivalent mutations from observable faults using the exported API and core results.
I will add only permitted test/documentation changes and keep production code unchanged.
I will run focused verification and the configured project gate, recording any limits here.
Inspection proves OR-to-XOR equivalent on disjoint halves; existing tests already cover exported boundary cases and the infinite-loop timeout case. Added the equivalence/timeout report; the offline mutation run is active with two workers.
Focused verification passed: all five existing C regression tests in 0.32 seconds and the private UTF-8 capacity test in 0.00 seconds. Mutation baseline passed; next run the project gate while mutation checks continue.
The gate has passed fixture/spec/doc checks, formatting and Rust lint checks; it is building C checks. No production edits or new tests are needed for the sole equivalent survivor; mutation verification is still running.
Language lint checks passed and the gate reached workspace tests. The mutation runner has reported no additional survivor yet; await its summary before recording counts.
- 2026-12-04T05:53:33Z launcher: no commit for 60 s; 273 s elapsed. Files changed so far: docs/mutants/capi-2-u128-of.md, docs/worker-notes/demand-cfddf9ccccc8403494bef562decb2dd6.md.
Mutation sweep 1 finished with exit 3.
Project gate remains active; waiting for the offline verification summary.
Mutation sweep 2 remains active; waiting for the offline verification summary.
Project gate remains active; waiting for the offline verification summary.
Mutation sweep 2 remains active; waiting for the offline verification summary.
Project gate remains active; waiting for the offline verification summary.
Mutation sweep 2 remains active; waiting for the offline verification summary.
Project gate remains active; waiting for the offline verification summary.
Mutation sweep 2 remains active; waiting for the offline verification summary.
Project gate remains active; waiting for the offline verification summary.
Mutation sweep 2 remains active; waiting for the offline verification summary.
Mutation sweep 2 finished with exit 3.
Project gate remains active; waiting for the offline verification summary.
Project gate remains active; waiting for the offline verification summary.
Project gate remains active; waiting for the offline verification summary.
Project gate remains active; waiting for the offline verification summary.
