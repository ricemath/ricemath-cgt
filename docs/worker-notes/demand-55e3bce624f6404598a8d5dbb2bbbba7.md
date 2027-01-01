Integrate the Blood gate through its own part and enforce native package isolation.
Read the repository plan and rules before changing implementation.
Use focused checks and workspace tests; leave the complete gate to external acceptance.
Keep compiler stores and comparison mutations inside target/blood.
Blood is installed; 35 native tests and the replay already exist. Add a numbered gate part, a standard-library isolation checker, and Node acceptance checks; do not introduce pytest files.
Wrote failing acceptance checks first, then the isolation checker and Blood gate part. Fixing the isolated shell harness before running the real Blood step twice.
The Node acceptance harness passes 60 checks, including isolated missing compiler, cached counts and invalid replay diagnostics. Started workspace Rust tests and the real Blood gate part; two checker lint findings remain.
The real Blood step passed: 35 picked/executed/passed tests, zero failures/skips/refusals, 113 replay comparisons, all three independent mutations rejected with the required diagnostic. Running it a second time plus package and repository checks.
