# CGT-OWNER-FIX-CI-RUNS-THE-GATE-SCRIPT

Goal: make `tools/gate.sh` exit 0 with last line `GATE GREEN`. Review says it exits 1 (missing `x86_64-pc-windows-gnu`, and a later prettier warning on `excel/tests/dispatch.test.ts`).

Plan: read AGENTS.md and PLAN.md, inspect `tools/gate.sh` and `.github/workflows/gate-prerequisites.mjs`, reproduce the gate failure, then fix only inside the allowed paths (gate script and workflows) unless a test-only follow-up is required for the prettier finding.

Scope stays `tools/gate.sh` and `.github/workflows/*`. No push, no publish, no Petri change.
