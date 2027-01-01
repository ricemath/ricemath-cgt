Integrate the Blood gate through its own part and enforce native package isolation.
Read the repository plan and rules before changing implementation.
Use focused checks and workspace tests; leave the complete gate to external acceptance.
Keep compiler stores and comparison mutations inside target/blood.
Blood is installed; 35 native tests and the replay already exist. Add a numbered gate part, a standard-library isolation checker, and Node acceptance checks; do not introduce pytest files.
Wrote failing acceptance checks first, then the isolation checker and Blood gate part. Fixing the isolated shell harness before running the real Blood step twice.
