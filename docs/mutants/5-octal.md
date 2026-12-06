Mutants not caught before this row: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `src/octal.rs:261`, `hex_grundy` | `digit - b'0'` to `digit + b'0'` | Validation restricts this branch to ASCII bytes 48 through 57, so neither expression overflows, and their difference of 96 preserves the low four bits, the only digit bits consumed by `fill_grundy` and `mark_splits` through masks `1`, `2`, `4`, and `8`. |

The original conversion produces values 0 through 9; the mutation produces
96 through 105. The extra bits cannot affect reachable moves, the mex,
errors, or output writes. The initial digit and the alphabetic-digit branch
are unchanged. Thus no test through the public API can distinguish this
mutation, and no regression test is added for it.

Validation with `cargo-mutants 27.1.0` completed all 102 candidates:
68 caught, 33 unviable, one missed (the equivalent mutation above), and no
timeouts. The run used `CARGO_NET_OFFLINE=true` and two workers (`-j 2`)
to follow the repository CPU limit.

A repeat run with `--iterate` excluded the 101 caught or unviable candidates
and tested the remaining mutation again; it reported the same single miss.
Both runs passed their unmutated baselines.

The focused octal and hexadecimal tests, workspace tests, and `no_std` tests
passed. The full gate reached the XLL Wine harness after all preceding
checks passed, then stopped because Wine tried to create its server directory
under read-only `/run/user/1000`, even with `XDG_RUNTIME_DIR` set to a private,
writable build directory. The gate script and production code are unchanged.
