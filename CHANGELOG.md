# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1 from the first commit).
- Shared API: the exact type `Dyadic` (dyadic rationals `m / 2^k` in lowest terms, checked
  arithmetic, order, text form) and `Error`.
- `nim` (`nim_product`, `nim_square`, `nim_power`, `nim_inverse`): the field of the nimbers below
  `2^64`. Unit tests, route P field laws and the replay of every fixture row.
- Stub modules and specs for the other 22 functions; fixtures for all 26 functions (exact values in
  `exact.tsv`); fixture, spec and lint checks in the gate.
