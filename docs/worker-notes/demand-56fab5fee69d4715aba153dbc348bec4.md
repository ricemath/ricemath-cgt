Implement the exact-number checker and in-memory self-tests required by the work packet.
Keep all library source and existing test/lint files unchanged.
Build the sorted scope from tracked handwritten Rust files and add the requested gate part and rule.
Run focused self-tests, scope checking and strict Ruff; the factory runs the full gate.
The initial rounded-decimal test failed against the stub as required; implemented lexical masking, exact decimal arithmetic and mark handling next.
Required self-tests pass; strict Ruff found two quote issues, now fixed. An added range-endpoint regression exposed tuple-index confusion; range tokens now stay distinct. Added scope, gate part, rules and change log.
The real scope exposed an integer-suffix edge case (usize contains e); fixed classification and added suffix regressions. All 12 source files and strict Ruff now pass; checking CLI failures and gate-hook execution next.
- 2026-12-31T21:35:17Z launcher: no commit for 60 s; 305 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.d/exact-numbers.md, docs/worker-notes/demand-56fab5fee69d4715aba153dbc348bec4.md, tools/check_exact_numbers.py, tools/exact_scope.txt, tools/gate.d/15-exact-numbers.sh.
CLI checks passed with in-memory file-content substitutions: rounded decimal exits 1 with file/line/literal, fraction exits 0, missing path exits 1. Gate hook and strict Ruff pass. Final invariants verify all 12 scope paths, unchanged protected paths and 3263 exactness comparisons against Fraction; used git diff for the AGENTS check because git show output is clipped.
Complete: checker, required self-tests, 12-file scope, exact gate part, two AGENTS lines and change log are written. Focused CLI, scope, arithmetic, Ruff, formatting and diff checks pass. The full gate is intentionally deferred to the factory per session instructions.
