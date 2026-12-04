Previously not caught: 16; killed by this row: 15; equivalent: 1.

The tests are in `capi/tests/mutants_1_green_graph.rs`; the small-buffer text
checks are in the `#[cfg(test)]` module of `capi/src/lib.rs`.
Graph values and 128-bit arithmetic results are compared with the core crate.
Odd endpoint lengths have no core representation and are checked against the C
contract. Error checks include the exact code, kind, name, untouched output,
field, reason, numeric bits and payloads; successful calls clear dirty details.

| Location | Mutation | Test or equivalence reason |
|---|---|---|
| `green_graph_from_flat` entry | return `Ok(0)` | `flat_graph_values_match_core_at_inclusive_limit` compares a grounded stalk with the core. |
| `green_graph_from_flat` entry | return `Ok(1)` | `flat_graph_values_match_core_at_inclusive_limit` compares an empty graph with the core. |
| Length guard | `>` to `<` | `flat_graph_values_match_core_at_inclusive_limit` requires short valid graphs to succeed. |
| Length guard | `>` to `==` | `flat_graph_values_match_core_at_inclusive_limit` requires exactly 512 endpoints to succeed. |
| Length guard | `>` to `>=` | `flat_graph_values_match_core_at_inclusive_limit` requires exactly 512 endpoints to succeed. |
| Length guard | `\|\|` to `&&` | `flat_graph_rejects_odd_and_oversized_lengths` rejects both a short odd array and 514 endpoints. |
| Parity guard | `%` to `+` | `flat_graph_values_match_core_at_inclusive_limit` requires even valid lengths to succeed. |
| Parity guard | `%` to `/` | `flat_graph_rejects_odd_and_oversized_lengths` rejects a single endpoint. |
| Parity guard | `!=` to `==` | `flat_graph_values_match_core_at_inclusive_limit` requires even valid lengths to succeed. |
| Pair slice length | `/` to `%` | `flat_graph_values_match_core_at_inclusive_limit` compares a single grounded edge with the core. |
| Pair slice length | `/` to `*` | `flat_graph_values_match_core_at_inclusive_limit` requires the maximum-size stalk to succeed. |
| `u128_of` entry | return `0` | `u128_inputs_preserve_both_halves_through_c_exports` checks nonzero arguments against the core. |
| `u128_of` entry | return `1` | `u128_inputs_preserve_both_halves_through_c_exports` checks zero arguments against the core. |
| `u128_of` shift | `<<` to `>>` | `u128_inputs_preserve_both_halves_through_c_exports` checks values with a nonzero high half against the core. |
| `u128_of` join | `\|` to `&` | `u128_inputs_preserve_both_halves_through_c_exports` checks nonzero arguments against the core. |
| `u128_of` join | `\|` to `^` | Equivalent: shifting a widened `u64` left by 64 leaves its low 64 bits zero, while widening the low `u64` leaves its high bits zero, so OR and XOR always agree. |

The timeout at `copy_text`, `end -= 1` to `end /= 1`, has no loop limit:
when truncation lands inside a multibyte character, division by one leaves
`end` unchanged and `is_char_boundary(end)` stays false forever. The real
subtraction reaches a boundary after at most three decrements for UTF-8.
Production code is unchanged; the mutation runner must impose its timeout.
`copy_text_zero_short_and_exact_capacity` checks lengths zero and one,
a truncated multibyte character, and the final nul at exact capacity.

Verification with `cargo-mutants 27.1.0` (offline, `-j 2` to follow the
repository CPU limit):

- Before the tests: 77 tested; 16 missed, 45 caught, 15 unviable, one timeout.
- After the tests: 77 tested; one missed, 60 caught, 15 unviable, one timeout.
- The only remaining missed mutant is the equivalent `u128_of` OR-to-XOR
  mutation listed above; all 15 other original survivors are now caught.
- The five new integration tests completed together in under one second; the
  new private helper test completed in under one hundredth of a second.

- `tools/gate.sh` exited 0 with final line `GATE GREEN`, including workspace,
  host `no_std`, firmware, C, Go, Perl, WebAssembly and Python checks. The run
  used `/usr/bin` first in `PATH` to avoid a filename-truncating environment
  shim, and writable `XDG_CACHE_HOME`, `STATICCHECK_CACHE` and
  `GOLANGCI_LINT_CACHE` directories under `target/tool-cache`.
