# ricemath-cgt Excel XLL

The XLL provides the `CGT` worksheet functions for 64-bit Excel on Windows.
See the [XLL guide](../docs/excel-xll.md) for installation, argument types,
the function table and examples.

## version

`=CGT.VERSION()` takes no arguments and returns the linked C library version
as text. It calls `rm_cgt_version`; it does not read the workbook or use a
network connection. The returned text uses the same storage lifetime as the
other XLL results: Excel consumes it before the next call on that thread.

The standalone test in `tests/harness.c` checks registration with no arguments.
Its replay helper in `tests/replay.h` compares repeated calls with the C library version.
