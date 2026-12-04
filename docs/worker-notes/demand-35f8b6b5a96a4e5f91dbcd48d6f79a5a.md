Implement the thermograph C export within the named binding files.
Read the core representation and existing pointer/error conventions first.
Write failing unit tests, add the export, regenerate the header, and extend C smoke/replay coverage.
Run focused C API tests and the project gate; record any scope blocker.
Confirmed the scoped signature is unchanged; Thermograph has private fields and only read accessors. Applied the explicit skip rule rather than change the protected core or reinterpret its Rust layout. Documented the reason; next regenerate the header and run focused tests and the gate.
