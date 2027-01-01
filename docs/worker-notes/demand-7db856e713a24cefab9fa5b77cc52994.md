Review the independent verification findings against the current implementation.
Repair reproducible offline gaps, starting with a failing focused test where code changes.
Record proof or an explicit remaining limitation for every finding.
Run focused tests and generator checks; leave the whole gate to factory validation.
Identified four current open statements; package guards are also needed in the verification test. Starting with an export-count regression that rejects the current incorrect statement.
The focused test wrapper supplies Cargo flags itself; corrected its invocation. Replaced compile-time repository reads in the verification suite with runtime reads and package-folder guards.
Added real wasm and ctypes float matrices plus exact-large-integer controls. Corrected the verification statement to the documented bad_call/ValueError conversion mappings and corrected the C export count to 39.
