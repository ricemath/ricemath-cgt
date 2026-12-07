# Release checklist: 0.1.0

This is an unpublished release dry run. Only the owner performs the publishing steps below.
The checked-in manifest keeps `publish = false`. No tag, push or publish command was run here.

## Owner steps

Run these steps from the repository root, in order. Stop if an expected result is absent.

| Step | Command | Expected output or review result |
|---|---|---|
| Licence and provenance review | `cat LICENSE-MIT LICENSE-APACHE NOTICE PROVENANCE.md CITATION.cff` | Both licence texts are present; metadata says `MIT OR Apache-2.0`; copyright and citation details are correct; provenance has no unapproved material. The owner confirms the review. |
| Package contents review | `cargo package --list --allow-dirty --offline` | Exit 0 and a file list containing all fixture and documentation inputs used by tests and the example; review the entire list for unintended files. |
| Enable owner publishing | Edit `Cargo.toml` to remove `publish = false`; then `git diff -- Cargo.toml` | The diff removes only the publishing guard. This edit has not been made in the dry run. |
| Registry dry run | `cargo publish --dry-run` | Packaging and verification succeed, with an abort notice because this is a dry run; nothing uploads. This owner step may need registry access. |
| Final verification and release commit | `nice -n 10 tools/gate.sh`, then `git add Cargo.toml` and `git commit -m "Prepare 0.1.0 for publication"` | Gate ends with `GATE GREEN`; the owner commits the publishing change after reviewing all release files. |
| Publish, when approved | `cargo publish` | The registry confirms publication of `ricemath-cgt v0.1.0`. This is an owner-only action. |
| Tag the published commit | `git tag -a v0.1.0 -m "ricemath-cgt 0.1.0"`; `git show --no-patch v0.1.0` | Tag creation succeeds; inspection identifies the reviewed release commit and version. |
| Push the release | `git push origin HEAD`; `git push origin v0.1.0` | The owner's configured remote accepts the release commit and the `v0.1.0` tag. |

The owner must approve publication and choose the remote and target branch before the final steps.

## Decisions retained from PLAN.md

The dry run preserves all five adjustments to the original plan:

1. Exact integer arithmetic only: no floating point, `Float`, `libm` or dependencies.
2. Finite-birthday surreals use `Dyadic = m / 2^k`, with `m: i64`, `k <= 62`;
   unrepresentable results return `Error::NoValue`.
3. Thermographs use scaffold construction for `t >= -1`, including negative number temperatures.
   General short games need allocation and remain a possible owner-approved `alloc` feature.
   Hidden numbers whose scaffolds do not meet at `t = -1` return `NoValue`.
4. Wythoff, Hackenbush and nim variants (misere nim and Moore's `Nim_k`) remain in scope.
5. Octal codes are `0.d1...dt`, up to 32 digits. First digit 4 (splitting without taking)
   and hexadecimal games remain deferred.

Later work remains an owner decision, not part of 0.1.0: general short games (canonical forms,
comparison, sums, infinitesimals, atomic weights) with `alloc`; loopy games; misere quotients;
hexadecimal games and first digit 4; nimber fields above `2^64` and discrete logarithms;
Green Hackenbush on general graphs (fusion); the Python package in its own repository;
calculator pages, a C ABI and other languages; and the owner platform matrix.

The thermograph limitation in PLAN.md's "Not measured or not done in the seed" remains open:
the breakpoint and pointwise routes implement the same scaffold definition. No independent game
engine checked the cooling definition from the books, which were not read. No CGSuite was used.
MSRV 1.85 is declared and lint-checked, but was not built with a 1.85 toolchain in this row.
CI setup and speed measurement remain owner work; the microcontroller target check depends on
whether the target is installed. The gate output below records this host's result.

## Commands run for this row

- `nice -n 10 cargo test --offline --locked -j 2 --lib version_is_set`:
  failed as expected with `VERSION = 0.0.0` after asserting `0.1.0`, then passed after the metadata
  update (1 passed, 0 failed, 8 filtered out). Last nonempty line of the passing run:
  `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 8 filtered out; finished in 0.00s`.
- `nice -n 10 cargo package --list --allow-dirty --offline`: exit 0.
  Last line: `tools/oracle/gen_fixtures.py`.
  The package contains `tests/fixtures/exact.tsv`, `tests/fixtures/MANIFEST`,
  `tests/common/mod.rs`, `examples/validation_report.rs`, and `docs/validation-report.json`.
  Every current file under `tests/fixtures/` and `docs/` is present, including this checklist.
  No fixture or documentation input needed by the tests or example is missing.
- An in-memory release consistency check confirmed all 26 README function names and exact/error
  counts match the report; all three metadata versions are 0.1.0 and `publish = false` remains set.
  It also compared every fixture/documentation path against the successful package listing.
- `nice -n 10 tools/gate.sh`: exit 0. Last line: `GATE GREEN`.
  Fixture/spec checks, formatting, clippy, lint checks, default and `no_std` Rust tests,
  validation-report comparison, doctests and warning-free documentation passed.
  The installed `thumbv7em-none-eabihf` target also built successfully without default features.
  The C lint step reported `SKIPPED: no C files`.

## crates.io package

- Gate step `crates.io package: file list and size` prints: `crates.io package: 79 files, archive 161743 bytes`.
- Extra paths of the `include` list of `Cargo.toml` (`EXTRA` of the gate step), each with the test that reads it:
  - `/PLAN.md`: `tests/doc_examples.rs` (`include_str!`).
  - `/docs/metadata.toml`: `tests/doc_examples.rs` (`include_str!`).
  - `/docs/guide/*.md`: `tests/doc_examples.rs` (`include_str!` of the guide pages, `read_dir` of `docs/guide`).
  - `/docs/sverif/report.md`, `/docs/sverif/followups.md`: `tests/sverif.rs` (`include_str!`).
  - `/tools/lint/**`: `tests/fn_docs.rs` (`tools/lint/check_fn_docs.py`) and `tests/lint_standard.rs` (`tools/lint/check_lints.py`).
  - Not packable: `capi/include/ricemath_cgt.h` (read by `tests/sverif.rs`). Cargo leaves out each folder of another package (`capi/` is a workspace member), so `include` cannot add it.
- Trusted publishing, owner steps after the first publish by hand:
  1. crates.io: crate `ricemath-cgt`, Settings, Trusted Publishing: add GitHub repository `ricemath/ricemath-cgt-rust`, workflow `release.yml`, environment `crates-io`.
  2. GitHub: repository settings, Environments: make the environment `crates-io` with required reviewers.
  3. Later versions: push the tag `v<version>`; `.github/workflows/release.yml` publishes only a version that is not on crates.io.
- Proof (step 7), run once on 2026-12-07:
  - `cargo package --allow-dirty --offline`, last line: `    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.39s` (pass).
  - `cargo test --offline` in a copy of `target/package/ricemath-cgt-0.1.0/` outside the repository, last line:
    `warning: build failed, waiting for other jobs to finish...` (FAIL). The first error is
    `couldn't read tests/../capi/include/ricemath_cgt.h` in `tests/sverif.rs`. With that header copied by hand into
    the copy, `tests/doc_examples.rs` (`readme_and_guide_links_resolve`, README links to files outside the package)
    and `tests/lint_standard.rs` (two tests: the lint checker reads the whole repository) still fail. A change to
    these tests is outside the file set of this row; the open point is in `NEEDS_OWNER.json`.
