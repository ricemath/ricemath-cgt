Task CGT-CAPI-MUTANTS-5-U128-OF: kill the missed mutant in `u128_of` (`|` to `^` at capi/src/lib.rs:516) with a new integration test, and record the copy_text TIMEOUT mutant.

Why: cargo-mutants left one survivor in `u128_of` because no test distinguishes bitwise OR of the two u64 halves from XOR. A C-facing test that compares the packed u128 against the core result for inputs where both halves have overlapping bits will fail under XOR and pass under OR.

Plan: read AGENTS.md, PLAN.md, docs/c-api.md, and `u128_of` / `copy_text`; add `capi/tests/mutants_5_u128_of.rs`; write `docs/mutants/capi-5-u128-of.md`; run the new test and `tools/gate.sh`.

Limits: tests and the mutants doc only. No production edits. No target/ commit.

Read `u128_of` at capi/src/lib.rs:515. `(hi as u128) << 64` and `lo as u128` occupy disjoint bits, so `|` and `^` agree for every input. The missed mutant is equivalent. `copy_text` `end -= 1` to `end /= 1` does not move `end`, so a non-boundary offset loops with no limit. Next: write the doc, then run mutants and the gate.

cargo-mutants 27.1.0 on `capi/src/lib.rs`: 77 tested, 1 missed (`u128_of` `|` to `^`), 60 caught, 15 unviable, 1 timeout (`copy_text` `-=` to `/=`, auto timeout 71s). Exit 3. Doc written. Next: repeat the mutants command, then `tools/gate.sh`.

Second mutants run: same 77 counts, same two locations, timeout 76s, exit 3. Starting `tools/gate.sh` with caches under `target/task-cache`.

Gate reached MATLAB `mh_style` and died with `PermissionError` on `SemLock` (`/dev/shm` is writable; POSIX semaphores are denied). Retrying miss_hit with `--single`, then the full gate.

miss_hit `--single` passes. Full gate then failed in the Excel excerpt: `J: unbound variable` because that excerpt starts after `J="-j 2"`. Next gate run exports `J=-j 2` and keeps the miss_hit workaround.

With `J` exported, Excel passed and XLL lint passed. Wine then failed: it cannot create `/run/user/1000/wine/server-*` (permission denied despite mode 0700). A wine-only path redirect to `/tmp/capi5-wine` made `wine hostname` work. Re-running the gate with that wrapper, `J`, and the miss_hit workaround.
- 2026-12-04T17:49:40Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-5b1a127dc32b451fbc6c06ee89fee4cb.md.
- 2026-12-04T17:50:40Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-5b1a127dc32b451fbc6c06ee89fee4cb.md.
- 2026-12-04T17:53:12Z launcher: no commit for 60 s; 303 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-5b1a127dc32b451fbc6c06ee89fee4cb.md.
- 2026-12-04T17:54:13Z launcher: no commit for 60 s; 364 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-5b1a127dc32b451fbc6c06ee89fee4cb.md.
- 2026-12-04T17:55:15Z launcher: no commit for 61 s; 426 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-5b1a127dc32b451fbc6c06ee89fee4cb.md.
- 2026-12-04T17:56:48Z launcher: no commit for 60 s; 519 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-5b1a127dc32b451fbc6c06ee89fee4cb.md.
- 2026-12-04T17:57:51Z launcher: no commit for 60 s; 582 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-5b1a127dc32b451fbc6c06ee89fee4cb.md.
- 2026-12-04T18:00:23Z launcher: no commit for 60 s; 734 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-5b1a127dc32b451fbc6c06ee89fee4cb.md.
- 2026-12-04T18:01:24Z launcher: no commit for 60 s; 795 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-5b1a127dc32b451fbc6c06ee89fee4cb.md.
- 2026-12-04T18:02:25Z launcher: no commit for 60 s; 855 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-5b1a127dc32b451fbc6c06ee89fee4cb.md.
- 2026-12-04T18:03:25Z launcher: no commit for 60 s; 916 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-5b1a127dc32b451fbc6c06ee89fee4cb.md.
- 2026-12-04T18:04:26Z launcher: no commit for 60 s; 977 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-5b1a127dc32b451fbc6c06ee89fee4cb.md.
- 2026-12-04T18:05:28Z launcher: no commit for 61 s; 1038 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-5b1a127dc32b451fbc6c06ee89fee4cb.md.
- 2026-12-04T18:06:58Z launcher: no commit for 60 s; 1129 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-5b1a127dc32b451fbc6c06ee89fee4cb.md.
- 2026-12-04T18:08:00Z launcher: no commit for 60 s; 1190 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-5b1a127dc32b451fbc6c06ee89fee4cb.md.
- 2026-12-04T18:09:01Z launcher: no commit for 60 s; 1251 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-5b1a127dc32b451fbc6c06ee89fee4cb.md.
- 2026-12-04T18:10:01Z launcher: no commit for 60 s; 1312 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-5b1a127dc32b451fbc6c06ee89fee4cb.md.
- 2026-12-04T18:12:03Z launcher: no commit for 60 s; 1433 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-5b1a127dc32b451fbc6c06ee89fee4cb.md.
- 2026-12-04T18:13:03Z launcher: no commit for 60 s; 1494 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-5b1a127dc32b451fbc6c06ee89fee4cb.md.
- 2026-12-04T18:14:04Z launcher: no commit for 60 s; 1555 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-5b1a127dc32b451fbc6c06ee89fee4cb.md.
- 2026-12-04T18:15:04Z launcher: no commit for 60 s; 1615 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-5b1a127dc32b451fbc6c06ee89fee4cb.md.
- 2026-12-04T18:16:05Z launcher: no commit for 60 s; 1675 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-5b1a127dc32b451fbc6c06ee89fee4cb.md.
- 2026-12-04T18:17:05Z launcher: no commit for 60 s; 1736 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-5b1a127dc32b451fbc6c06ee89fee4cb.md.
- 2026-12-04T18:18:05Z launcher: no commit for 60 s; 1796 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-5b1a127dc32b451fbc6c06ee89fee4cb.md.
- 2026-12-04T18:19:06Z launcher: no commit for 60 s; 1857 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-5b1a127dc32b451fbc6c06ee89fee4cb.md.
- 2026-12-04T18:20:06Z launcher: no commit for 60 s; 1917 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-5b1a127dc32b451fbc6c06ee89fee4cb.md.
- 2026-12-04T18:21:07Z launcher: no commit for 60 s; 1977 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-5b1a127dc32b451fbc6c06ee89fee4cb.md.
- 2026-12-04T18:22:07Z launcher: no commit for 60 s; 2038 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-5b1a127dc32b451fbc6c06ee89fee4cb.md.
