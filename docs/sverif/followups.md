KEY_TAIL: SVERIF-FIX-R2-1-NIM-PROOFS
TITLE: SVERIF recheck fix 1: complete fresh nim arithmetic proofs
SIZE: m
DEPENDS_ON: none
TEXT: F1: close D2.6, D2.7 and the nim portion of D3.15. Add generated fresh u128 and logarithm/primitive comparisons using the existing independent oracle definitions; do not type expected values. No ignored test exists to turn on. Keep each new test below five seconds and the suite below one minute; split deterministic fuzz into bounded cases and report any unmet 100000-call requirement honestly. Record the unavailable public-api comparison without installing dependencies. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given fresh generated u128 inputs absent from existing fixtures, when tests/sverif.rs compares product, square, power and inverse, then every output/error agrees exactly with the independent oracle.
2. Given fresh logarithm and primitive inputs including zero and subgroup failures, when tests/sverif.rs runs, then oracle equality and the power round trip hold or a failing regression is retained with its finding id.
3. Given bounded nim fuzz cases, when tests/sverif.rs runs, then each case meets the runtime limit and docs/sverif/report.md records the actual call counts and remaining D3.15 gap.

KEY_TAIL: SVERIF-FIX-R2-2-GAME-PROOFS
TITLE: SVERIF recheck fix 2: complete fresh position and heap-game proofs
SIZE: m
DEPENDS_ON: none
TEXT: F1: cover D2.9 to D2.16, D4.9, the unproved additivity part of D4.14 and the relevant D3.15 calls. Use the available oracle modules for misere/Moore, staircase/Lasker, subtraction, octal/hex, surreal and Hackenbush. Generate values; do not copy unread tables or claim a book comparison without a read citation. No ignored test exists to turn on. Stop at a useful boundary and request a dependent continuation if writing exceeds 40 minutes. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given fresh generated positions and heap codes absent from old fixtures, when tests/sverif.rs runs, then all scoped position, subtraction and octal/hex results match the oracle, including period minimality and error cases.
2. Given fresh dyadics, strings, trees and cyclic graphs, when tests/sverif.rs runs, then all five surreal functions and both Hackenbush routes match independent generated values exactly.
3. Given octal classics and independent-string sums, when tests/sverif.rs runs, then 0.77 and 0.137 agree with generated oracle values and the sum property holds; docs/sverif/report.md distinguishes oracle evidence from unread book tables.

KEY_TAIL: SVERIF-FIX-R2-3-THERMOGRAPH-PROOFS
TITLE: SVERIF recheck fix 3: complete thermograph limits and pointwise proofs
SIZE: m
DEPENDS_ON: none
TEXT: F1: close D2.19, D3.6 and D4.16 using formulas.py Pointwise and thermograph_o without calling Rust to generate expected values. Construct a wall-capacity witness through public constructors; do not edit production code if it fails. D4.17 is a criterion-versus-PLAN mismatch handled by the documentation row. No ignored test exists to turn on. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given fresh numbers and nested games, when tests/sverif.rs replays generated oracle points, then mast, temperature and every wall point agree exactly with route O and independent pointwise evaluations.
2. Given a game requiring more than MAX_POINTS wall points, when tests/sverif.rs calls the public constructor, then it returns NoValue; a failing check remains ignored with its finding id.
3. Given hot games and hidden-number forms, when tests/sverif.rs runs, then minimal scaffold meeting and the documented NoValue limitation are proved separately.

KEY_TAIL: SVERIF-FIX-R2-4-C-BINDING-PROOFS
TITLE: SVERIF recheck fix 4: complete C binding coverage and buffer proofs
SIZE: m
DEPENDS_ON: none
TEXT: F2: close C portions of D5.1, D5.3, D5.8 and D5.9. Reuse existing helper/error-kind tests; do not repeat withdrawn missing-helper claims. Add oracle-backed checks for nim_discrete_log, nim_is_primitive and nim_inverse_128 and audit all 39 exports. Check exact, empty and short buffers with canaries under sanitizers; document the actual required-length contract. Mutate only temporary expected data to prove replay rejection. No ignored test exists to turn on. Files it may change: capi/tests/, docs/sverif/report.md, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the 39 current C exports, when capi/tests/replay.rs and C regression tests run, then each export has an identified executed test and the three missing arithmetic calls agree with independent oracle values.
2. Given short, exact and empty caller buffers with sentinels, when capi/tests/smoke.c runs under address/undefined sanitizers, then sentinels survive and statuses, output preservation and length fields match the header contract.
3. Given a fresh oracle stream and a temporary wrong expected result, when capi replay tests run, then the correct stream passes and the corrupted stream fails.

KEY_TAIL: SVERIF-FIX-R2-5-LANGUAGE-BINDINGS
TITLE: SVERIF recheck fix 5: complete Go wasm and Python binding proofs
SIZE: m
DEPENDS_ON: none
TEXT: F2 and D3.9: close D5.5 to D5.9 for pure Go, the intentionally 25-function cgo surface, wasm and Python. Inventory public wrapper/runtime names and all status mappings; preserve integer bit transport rather than treating f64 storage as numeric integers. Replay generated fresh oracle values and deliberately corrupt temporary expectations. No ignored test exists to turn on. Keep production binding files unchanged; report any real defect for a separate row. Files it may change: go/*_test.go, go/cgo/*_test.go, wasm/tests/, python/tests/, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the declared wrapper surfaces and C status kinds, when Go tests, wasm/tests/replay.mjs and Python binding tests run, then a named executed check covers every scoped function and documented error mapping.
2. Given fresh generated oracle points absent from exact.tsv, when each language replay runs, then every output field agrees exactly and a corrupted temporary expectation is rejected.
3. Given invalid numerical Python inputs and wasm integer-bit payloads, when binding transport tests run, then range/type errors and exact full-width transport follow the documented contract without silent rounding.

KEY_TAIL: SVERIF-FIX-R2-6-DOCS-AND-AUDIT
TITLE: SVERIF recheck fix 6: reconcile documentation and finish validation audits
SIZE: m
DEPENDS_ON: none
TEXT: F1/F2: close D1.13, D6.1, D6.3, D6.5 and remaining D7.1, D7.2 and D7.5 scope. Preserve PLAN adjustment 3 and all owner decisions; explicitly explain why D4.17's hidden-number expectation does not apply to the existing constructor. Reconcile the 26 root functions, 37 specified functions and 39 C exports. Audit every public item's units/range/source/type and example, then regenerate fixtures only in temporary destinations and complete the expected-value audit. Extend mutation evidence beyond the targeted nim-square experiment. No ignored test exists to turn on. Files it may change: src/ rustdoc only, README.md, CHANGELOG.md, docs/, tests/sverif.rs. It may read PLAN.md, spec/, tools/oracle/ and fixtures but may not edit them; unresolved PLAN wording is reported to the owner, never silently countermanded.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every public item, when rustdoc builds and examples run, then each item's units, range, cited provenance, number type and passing example are identified in docs/sverif/report.md.
2. Given README, CHANGELOG and PLAN, when documentation checks run in tests/sverif.rs, then counts distinguish original-release and current surfaces, and the hidden-number limitation is stated consistently with PLAN.
3. Given all oracle-generated data, when temporary regeneration and three-tests-per-module audits run, then generated payloads match and each numerical replay expectation has an independent source; any remaining gap stays open with evidence.
4. Given representative mutants from every scoped module, when mutation tests run, then caught and surviving counts are recorded in docs/sverif/report.md with reproducible commands and no unsupported full-coverage claim.
