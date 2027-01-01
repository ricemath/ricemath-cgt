Integrate the Blood gate through its own part and enforce native package isolation.
Read the repository plan and rules before changing implementation.
Use focused checks and workspace tests; leave the complete gate to external acceptance.
Keep compiler stores and comparison mutations inside target/blood.
Blood is installed; 35 native tests and the replay already exist. Add a numbered gate part, a standard-library isolation checker, and Node acceptance checks; do not introduce pytest files.
Wrote failing acceptance checks first, then the isolation checker and Blood gate part. Fixing the isolated shell harness before running the real Blood step twice.
The Node acceptance harness passes 60 checks, including isolated missing compiler, cached counts and invalid replay diagnostics. Started workspace Rust tests and the real Blood gate part; two checker lint findings remain.
The real Blood step passed: 35 picked/executed/passed tests, zero failures/skips/refusals, 113 replay comparisons, all three independent mutations rejected with the required diagnostic. Running it a second time plus package and repository checks.
Repository generators, exact-number, fixture, spec, page, basics, bibliography check, lint and format checks pass. An attempted bibliography --self-test is unsupported; its real --check passed. Investigating a harness regression in the isolated PATH test before the second Blood run.
The second real Blood execution also ran all 35 tests freshly and passed lint. Hardened the isolated PATH harness against shell startup environment files; continuing package checks and Rust lint verification.
Both real Blood runs passed completely with 113 comparisons and the three expected rejection diagnostics. Expanded the mock tests so every mutation separately rejects accidental acceptance and unrelated failure, and checks exactly one correctly ordered Blood step.
Workspace tests found only the existing SONAME tests missing their built debug shared library. Building the workspace prerequisite and rerunning the requested workspace command; no test or library change is needed. Rust clippy passed.
Expanded acceptance checks pass all 67 cases. The missing-tool harness now disables shell startup files, and replay mutation checks verify the gate's exact failure reason. The workspace build prerequisite succeeded and the full workspace test command is rerunning.
Package checks pass: 71 allowed files and 286 tests passed after unpacking. Workflow/version/notice checks and 16 bibliography checker tests passed. Added interpolation cases so prohibited calls cannot hide inside Blood strings.
The native-isolation tests now cover forbidden calls in interpolation expressions, with a failing check observed before the fix. Verified Blood scope ownership for blood/, docs/blood.md and Blood step titles; running final changed-file checks and the gate part after the scanner update.
