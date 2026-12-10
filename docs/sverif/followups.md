KEY_TAIL: SVERIF-FIX-R4-1-BINDING-FLOAT-INPUTS
TITLE: SVERIF recheck 4 fix 1: run float inputs through the bindings
SIZE: m
DEPENDS_ON: none
TEXT: F1: close D3.9. No ignored test exists to turn on. Run NaN, infinity, -1, 0.5, 2^53+1 and f64::MAX through the wasm and Python binding tests themselves, not only through the rule in tests/sverif.rs, and record the mapping of each call. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the six float inputs, when the wasm binding tests run, then each call gives the InvalidInput mapping and no value is rounded.
2. Given the six float inputs, when the Python binding tests run, then each call gives the InvalidInput mapping and no value is rounded.
3. Given docs/sverif/report.md, when D3.9 is read, then it is yes with the test names.

KEY_TAIL: SVERIF-FIX-R4-2-FUZZ-CALL-COUNTS
TITLE: SVERIF recheck 4 fix 2: 100000 fuzz calls per function
SIZE: m
DEPENDS_ON: none
TEXT: F1: close D3.15. No ignored test exists to turn on. Reach 100000 calls per public function in split fuzz tests, each test under 5 seconds, or record a measured bound per function if it cannot fit. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a seeded generator, when each fuzz test runs, then every call returns Ok or Err without a panic and the test ends in under 5 seconds.
2. Given docs/sverif/report.md, when D3.15 is read, then it shows the actual call count per function and is yes, or S with the measured bound.

KEY_TAIL: SVERIF-FIX-R4-3-OCTAL-BOOK-AND-COUNT
TITLE: SVERIF recheck 4 fix 3: octal book source and C export count
SIZE: m
DEPENDS_ON: none
TEXT: F1 and F2: close D4.9 and D5.1. No ignored test exists to turn on. D4.9 needs a Winning Ways table that PROVENANCE.md lists as read (the owner adds the row first); compare the oracle values of 0.77 and 0.137 with it. D5.1 needs the owner to correct 40 to 39 in docs/sverif/dod.md; then re-run the name comparison with capi/include/ricemath_cgt.h. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a read table for 0.77 and 0.137, when tests/sverif.rs compares the oracle rows with it, then every compared value is equal.
2. Given the corrected count in docs/sverif/dod.md, when tests/sverif.rs compares the names with the header exports, then the counts are equal.
3. Given docs/sverif/report.md, when D4.9 and D5.1 are read, then each is yes with evidence, or names the source still missing.
