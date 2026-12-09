KEY_TAIL: SVERIF-FIX-R3-1-FUZZ-AND-FLOAT-INPUTS
TITLE: SVERIF recheck 3 fix 1: bounded fuzz and float-input matrix
SIZE: m
DEPENDS_ON: none
TEXT: F1: close D3.15 and D3.9. No ignored test exists to turn on. Add deterministic bounded fuzz cases over the public functions with the oracle random generator, and one run of the float-binding inputs NaN, infinity, -1, 0.5, 2^53+1 and f64::MAX. Report the actual call counts; if 100000 calls per function do not fit under five seconds per test, record the measured bound and keep D3.15 open. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a seeded generator, when each fuzz test in tests/sverif.rs runs, then every call returns Ok or Err without a panic and each test ends in under 5 seconds.
2. Given NaN, infinity, -1, 0.5, 2^53+1 and f64::MAX as integer arguments, when the wasm and Python tests run, then each call gives the InvalidInput mapping and no value is rounded.
3. Given docs/sverif/report.md, when it is read, then D3.15 and D3.9 show the actual call counts and a result of yes or S with the reason.

KEY_TAIL: SVERIF-FIX-R3-2-OCTAL-BOOK-SOURCE
TITLE: SVERIF recheck 3 fix 2: octal classics against a read source
SIZE: m
DEPENDS_ON: none
TEXT: F1: close D4.9. No ignored test exists to turn on. D4.9 asks for Winning Ways tables; none was read, so only oracle evidence exists. Read a table that PROVENANCE.md lists (add a row to PROVENANCE.md first through the owner), then compare the generated oracle values for 0.77 and 0.137 with it and cite only a locator that was read. Without such a source the statement stays S. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a read table for 0.77 and 0.137, when tests/sverif.rs compares the oracle rows with it, then every compared value is equal.
2. Given docs/sverif/report.md, when D4.9 is read, then it is yes with a read citation, or S with the missing source named.

KEY_TAIL: SVERIF-FIX-R3-3-C-EXPORT-COUNT
TITLE: SVERIF recheck 3 fix 3: reconcile the C export count of D5.1
SIZE: m
DEPENDS_ON: none
TEXT: F2: close D5.1. No ignored test exists to turn on. The statement lists 40 exports and the header has 39; every export has an executed test, so the gap is a count in docs/sverif/dod.md. Compare the names of the statement with the 39 exports of the header and record the one name or count that differs, as a note for the owner; do not edit dod.md or the header. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the names listed in D5.1 and the exports of capi/include/ricemath_cgt.h, when tests/sverif.rs compares them, then the differing name or count is reported by name.
2. Given docs/sverif/report.md, when D5.1 is read, then it is yes if the owner corrected the count, or no with the difference named.
