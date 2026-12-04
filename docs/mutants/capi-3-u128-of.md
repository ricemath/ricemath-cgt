Previously uncaught: 1; killed by this row: 0; equivalent: 1.

The sole listed survivor is equivalent for every input; no additional test can
distinguish it, so this row changes no Rust code or tests.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:516`, `u128_of` | `\|` to `^` | Widening `hi: u64` to `u128` and shifting it left 64 leaves bits 0–63 zero, while widening `lo: u64` leaves bits 64–127 zero, so the operands are disjoint and OR equals XOR for every pair of inputs. |

The four exported 128-bit nimber operations use `u128_of` for their input
halves; replacing this operator cannot change their core inputs, outputs,
status codes or error details.

| Timeout location | Mutation | Termination assessment |
|---|---|---|
| `capi/src/lib.rs:99`, `copy_text` | `end -= 1` to `end /= 1` | The mutated loop has no iteration limit and division by one leaves `end` unchanged, so truncation inside a UTF-8 character loops forever. |

For example, the existing unit test `tests::copy_text_zero_short_and_exact_capacity`
copies `"é"` into a two-byte buffer: `end` starts at 1, inside the two-byte
character, and stays there under the mutation. The original decrement reaches
the character boundary at 0 and terminates; the original loop is bounded by
its initial `end`. The existing `tests::core_faults_and_utf8` also exercises
truncation inside a multibyte character. Production code is unchanged.

Validation uses cargo-mutants 27.1.0, run twice with:

```sh
CARGO_NET_OFFLINE=true cargo mutants -p ricemath-cgt-capi -f capi/src/lib.rs --no-shuffle -j 4 -o target/mutants-capi-3
```

Both runs tested 77 mutants: 60 caught, 15 unviable, the one equivalent
`u128_of` survivor above and the one `copy_text` timeout above (automatic
timeouts of 61 and 70 seconds, respectively). Both mutation runs returned
exit code 3 because the equivalent mutant remains missed.

`cargo test --offline --locked -j 2 --workspace` passed, including both existing
UTF-8 truncation tests and the existing integration test
`u128_inputs_preserve_both_halves_through_c_exports`.

The full `tools/gate.sh` run passed through Excel tests, then failed in the
existing XLL clang-tidy check with `misc-include-cleaner` errors:

| Location | Gate finding |
|---|---|
| `excel-xll/src/xll.c:31` | No header providing `size_t` is directly included. |
| `excel-xll/tests/harness.c:23` | No header providing `size_t` is directly included. |

These files are outside the permitted file set; they were not changed. The
gate did not reach `GATE GREEN`. Its earlier environment failures were resolved
without repository edits: compiler/linter caches were directed under `target/`,
the output-shortening command shim was excluded from `PATH`, and the gate
variable `J` was exported with its existing value `-j 2` for the Excel test
that executes a gate excerpt in a subprocess.
