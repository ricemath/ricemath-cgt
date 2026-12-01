Implement the nim field functions using the seed arithmetic and the documented methods.
Write replay and algebraic property tests first; confirm the missing functions fail.
Keep changes within the three task files plus this required worker note.
Run focused tests, no_std tests, and the declared project gate before handing off.
Confirmed the new tests fail with unresolved imports for all three missing functions; implemented the documented methods and added minimality checks for the order.
Focused tests passed: 9 tests in 4.31 seconds, including every fixture row. Fixed formatting and moved the prime constant before statements to satisfy the gate's lint rules; rerunning the full gate.
Final: tools/gate.sh exited 0 with GATE GREEN; default and no_std suites, documentation, lint, fixture integrity, and thumbv7em-none-eabihf build all passed. No fixture or protected source changes were needed.
