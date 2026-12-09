# Milestone CGT-MS-RELEASE-8fbcc767: Release: the next version

- CGT-GATE-PREFIX-CHECK-SKIPS-PLANNING | Gate prefix check skips docs/planning records | 164d7986726bb2a3adc5091ac18e1970e0c8af98
- CGT-OWNER-FIX-CRATES-IO-PACKAGE-AND-RELEASE-WORKFLOW | Owner fix: crates.io package of ricemath-cgt: include list in Cargo.toml, gate step for the package file list and size, release workflow with trusted publishing | a23b0dd9677690b49c460de89b288788f21656e1
- CGT-PYTHON-PYO3-PYRMCGT | Python pyrmcgt by pyo3: a compiled module with the same names as the ctypes package, inside the same wheel | none (closed without a recorded merge)
  - CGT-PYTHON-PYO3-PYRMCGT-1 | pyrmcgt pyo3 (a): Cargo package python/pyo3 and exception classes | 35bade380fb1bb2043ffa147c2d109c0275f958d
    - CGT-PYTHON-WHEEL-PYRMCGT | Python wheel pyrmcgt: the Rust C library inside a platform wheel, import package pyrmcgt, gate step, wheel workflow | 9a61b40fbc49af26892716866be8dce8301a51bd
  - CGT-PYTHON-PYO3-PYRMCGT-2 | pyrmcgt pyo3 (b): public functions by source module, import selection and name parity | 8330e93f03a0efe7315fb5db03c5c6d971f2f69f
  - CGT-PYTHON-PYO3-PYRMCGT-3 | pyrmcgt pyo3 (c): replay through pyo3, maturin wheel switch, CI workflow and docs | eace8a8603fec0a857fc01957110fe2ab66d7e85
- CGT-SVERIF-4-RECHECK-2 | Cgt SVERIF recheck 2: check the open findings again after the fix rows, write the new grade and the next follow-ups | e5a055e3853b2941695fd7df6992189a13fbfb14
  - CGT-SVERIF-FIX-R2-1-NIM-PROOFS | SVERIF recheck fix 1: complete fresh nim arithmetic proofs | 87b2805fa3669179dce176251b4e3ef3793e6332
  - CGT-SVERIF-FIX-R2-2-GAME-PROOFS | SVERIF recheck fix 2: complete fresh position and heap-game proofs | c9a3f0b6956f1d001e5d01bb987d17d85d0b3d89
  - CGT-SVERIF-FIX-R2-3-THERMOGRAPH-PROOFS | SVERIF recheck fix 3: complete thermograph limits and pointwise proofs | 7aaa2836ee775811e6f8c18dd759c4b6c763209a
  - CGT-SVERIF-FIX-R2-4-C-BINDING-PROOFS | SVERIF recheck fix 4: complete C binding coverage and buffer proofs | b7f5b987b76c8a0103bd58eef8057e3da7b76c50
  - CGT-SVERIF-FIX-R2-5-LANGUAGE-BINDINGS | SVERIF recheck fix 5: complete Go wasm and Python binding proofs | 48277fad55bd0a975d7f8fe46ac49fc6cb9cee12
  - CGT-SVERIF-FIX-R2-6-DOCS-AND-AUDIT | SVERIF recheck fix 6: reconcile documentation and finish validation audits | ad2ac932e69673a05d7405315c0a05cd7f74361f
