# demand-2f8ce2fecc6a4428ba4df1f5a58dfd0c worker notes
- Plan: read AGENTS.md and ada/ layout; find the 5 missing Ada functions.
- Then: add tests first (reference data compare, one invalid input), then native Ada code per function.
- Then: folder coverage test vs C header; docs in ada page and functions.md; CHANGELOG line.
- Run only focused tests; skip full gate (time limit).
- 07:51 nimpos ads/adb: added Staircase_Nim_Winning_Move, Lasker_Nim_Grundy, Lasker_Nim_Is_P_Position. next: compile + test
- 07:52 LAST: stopping. Done: staircase, lasker grundy, lasker p-position (Ada + tests, run_tests all OK). Open: hex_grundy (Ada octal needs fill_grundy port), thermograph_of_number, coverage test, docs, CHANGELOG.
