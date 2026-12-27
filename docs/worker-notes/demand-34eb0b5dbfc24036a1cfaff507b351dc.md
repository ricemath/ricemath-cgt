I will inspect the repository rules and the existing sdist implementation, gate wiring, and workflow jobs.
I will add only the missing pieces for safe license-file handling and focused regression coverage.
I will run the targeted tests and file-level checks, avoiding the full gate per the session limit.
The gate has a real sdist build and archive inspection, so I will route it through the new wrapper and strengthen its archive and restoration assertions. I will also extend the existing workflow checker and update its stale notice-copy test.
The workflow self-test passed, but the existing notice test exposed that this checkout had no licence copy in the wheel workflow at all; only the sdist step copied files. I will add the copy to each wheel-building path and leave the source-package job copy-free.
The actual sdist wrapper passed with the three pre-existing copies, archive contents and restoration verified; the focused Rust workflow test, workflow checker/self-test, shell syntax checks and diff whitespace check pass. I did not run the full gate because the session instruction limits this run to focused checks.
I also forced maturin to fail and verified the EXIT trap restored all three copies. The task changes are complete; the full gate remains for the factory run as directed.
