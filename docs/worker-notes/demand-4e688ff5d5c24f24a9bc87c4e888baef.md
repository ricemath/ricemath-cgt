Start: inspect blood/ state, port wythoff, add example blood_table, check replay.
t1: wythoff.blood written and blood check ok; next: example, check, tests
t2: example blood_table.rs + check/cases.blood generated (gen script in /tmp). next: check.blood, tests, clippy
t3: check.blood replay works on valid+6 damaged tables; wythoff tests pass. next: blood lint, static rust test tests/blood_replay.rs, commit
t4: static rust test tests/blood_replay.rs passes; Cargo include excludes it. final commit next
