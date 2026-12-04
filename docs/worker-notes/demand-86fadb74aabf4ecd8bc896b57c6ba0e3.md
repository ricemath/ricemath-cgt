# CGT-OWNER-FIX-CI-RUNS-THE-GATE-SCRIPT

Goal: make `tools/gate.sh` exit 0 with last line `GATE GREEN`. Review says it exits 1 (missing `x86_64-pc-windows-gnu`, and a later prettier warning on `excel/tests/dispatch.test.ts`).

Plan: read AGENTS.md and PLAN.md, inspect `tools/gate.sh` and `.github/workflows/gate-prerequisites.mjs`, reproduce the gate failure, then fix only inside the allowed paths (gate script and workflows) unless a test-only follow-up is required for the prettier finding.

Scope stays `tools/gate.sh` and `.github/workflows/*`. No push, no publish, no Petri change.

18:56Z: gate.sh already has require_tool/require_target and the node tests. `rustup target list --installed` lacks `x86_64-pc-windows-gnu`, which is why the gate exits 1 before cargo. Installing that target on the stable toolchain, then running the gate.
19:05Z: `rustup target add` cannot write `/home/kevin/.rustup/downloads` (Permission denied). Toolchain `1.100.1` is the same rustc commit and already contains the Windows target. gate.sh now selects that install when the channel install omits a required target. Next: node prerequisite tests, then the full gate.
19:10Z: node prerequisite tests 50/50 passed. A 45s gate smoke passed the Windows target check and reached cargo test. Starting the full gate.
19:14Z: full gate exited 101. `tests/lint_standard.rs` self-test raced a vanishing `.codegraph/codegraph.db-shm` during copytree. The same test passed in the smoke. Re-running the full gate.
19:20Z: second full gate reached Go staticcheck and died: `~/.cache/staticcheck` is not writable. `STATICCHECK_CACHE` and `GOLANGCI_LINT_CACHE` under TMPDIR pass. Gate now uses those when the home cache is not writable. Re-running the full gate.
19:25Z: `test -w` treated the cache as writable, so the override did not run. The gate now always points both caches at TMPDIR. Re-running the full gate.
19:50Z: full gate reached Perl perltidy and the time limit stopped it. A continuation passed through Python pytest. `mh_style` died creating a semaphore. Gate now passes `--single` to miss_hit. Continuing from MATLAB.
- 2026-12-04T18:55:10Z launcher: no commit for 60 s; 122 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-86fadb74aabf4ecd8bc896b57c6ba0e3.md.
- 2026-12-04T18:57:15Z launcher: no commit for 61 s; 247 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-86fadb74aabf4ecd8bc896b57c6ba0e3.md.
- 2026-12-04T18:58:17Z launcher: no commit for 60 s; 309 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-86fadb74aabf4ecd8bc896b57c6ba0e3.md.
- 2026-12-04T18:59:21Z launcher: no commit for 61 s; 373 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-86fadb74aabf4ecd8bc896b57c6ba0e3.md.
- 2026-12-04T19:00:24Z launcher: no commit for 60 s; 436 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-86fadb74aabf4ecd8bc896b57c6ba0e3.md.
- 2026-12-04T19:01:25Z launcher: no commit for 60 s; 497 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-86fadb74aabf4ecd8bc896b57c6ba0e3.md.
- 2026-12-04T19:02:27Z launcher: no commit for 60 s; 558 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-86fadb74aabf4ecd8bc896b57c6ba0e3.md.
- 2026-12-04T19:03:59Z launcher: no commit for 60 s; 650 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-86fadb74aabf4ecd8bc896b57c6ba0e3.md, tools/gate.sh.
- 2026-12-04T19:06:32Z launcher: no commit for 61 s; 803 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-86fadb74aabf4ecd8bc896b57c6ba0e3.md, tools/gate.sh.
- 2026-12-04T19:07:32Z launcher: no commit for 60 s; 864 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-86fadb74aabf4ecd8bc896b57c6ba0e3.md, tools/gate.sh.
- 2026-12-04T19:08:33Z launcher: no commit for 60 s; 924 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-86fadb74aabf4ecd8bc896b57c6ba0e3.md, tools/gate.sh.
- 2026-12-04T19:09:34Z launcher: no commit for 60 s; 985 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-86fadb74aabf4ecd8bc896b57c6ba0e3.md, tools/gate.sh.
- 2026-12-04T19:10:34Z launcher: no commit for 60 s; 1046 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-86fadb74aabf4ecd8bc896b57c6ba0e3.md, tools/gate.sh.
- 2026-12-04T19:12:09Z launcher: no commit for 60 s; 1141 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-86fadb74aabf4ecd8bc896b57c6ba0e3.md, tools/gate.sh.
- 2026-12-04T19:14:42Z launcher: no commit for 60 s; 1294 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-86fadb74aabf4ecd8bc896b57c6ba0e3.md, tools/gate.sh.
- 2026-12-04T19:15:43Z launcher: no commit for 60 s; 1354 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-86fadb74aabf4ecd8bc896b57c6ba0e3.md, tools/gate.sh.
- 2026-12-04T19:16:43Z launcher: no commit for 60 s; 1415 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-86fadb74aabf4ecd8bc896b57c6ba0e3.md, tools/gate.sh.
- 2026-12-04T19:17:44Z launcher: no commit for 60 s; 1476 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-86fadb74aabf4ecd8bc896b57c6ba0e3.md, tools/gate.sh.
- 2026-12-04T19:18:46Z launcher: no commit for 61 s; 1537 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-86fadb74aabf4ecd8bc896b57c6ba0e3.md, tools/gate.sh.
- 2026-12-04T19:19:47Z launcher: no commit for 60 s; 1599 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-86fadb74aabf4ecd8bc896b57c6ba0e3.md, tools/gate.sh.
- 2026-12-04T19:20:48Z launcher: no commit for 60 s; 1660 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-86fadb74aabf4ecd8bc896b57c6ba0e3.md, tools/gate.sh.
- 2026-12-04T19:22:55Z launcher: no commit for 60 s; 1787 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-86fadb74aabf4ecd8bc896b57c6ba0e3.md, tools/gate.sh.
- 2026-12-04T19:23:55Z launcher: no commit for 60 s; 1847 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-86fadb74aabf4ecd8bc896b57c6ba0e3.md, tools/gate.sh.
- 2026-12-04T19:25:57Z launcher: no commit for 60 s; 1969 s elapsed. Files changed so far: docs/mutants/capi-5-u128-of.md, docs/worker-notes/demand-86fadb74aabf4ecd8bc896b57c6ba0e3.md, tools/gate.sh.
