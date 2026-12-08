# Worker notes CGT-CAPI-MUTANTS-20-U128-OF
Plan: read u128_of (lib.rs ~516) and copy_text (~99), write test killing | -> ^ mutant in capi/tests/mutants_20_u128_of.rs,
document timeout mutant in docs/mutants/capi-20-u128-of.md, run gate.
- wrote test capi/tests/mutants_20_u128_of.rs and doc; mutant is equivalent (disjoint bits). Next: run tests, mutants, gate.
