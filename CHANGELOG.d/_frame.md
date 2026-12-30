# Changelog

These are the release notes of `ricemath-cgt`.

## Unreleased

- A review (`SKYBUILD_REVIEW_BASE` set to the base commit) runs only the gate steps of the languages that the change touches (`tools/gate_scope.py`); the merge gate runs every step.

<!-- parts -->
- The GitHub check runs with corrected tool versions in the updated shared gate image.

- The Ada gate fails when `gprbuild` is missing, so missing Ada build and test tools cannot produce a green gate.

- `bash csharp/pack.sh` builds the NuGet package `RiceMath.Cgt` and replays the fixtures against it. The workflow `nuget.yml` builds and tests it and uploads the artifact `nuget-package`; it does not publish.

- New pages for Kotlin, PHP, Swift and Visual Basic say that each package is in preparation and name the page to use now.

- The C shared library no longer names the folder where it was built. A program that links it finds it in the folder where it is installed, on Linux and macOS.

- The wheel, the npm package and the C archive carry NOTICE, with the licence texts of the crates they compile in (`tools/third_party_notices.py`; the gate checks NOTICE).

- The crate builds with the minimum Rust version of `Cargo.toml` (`rust-version`, 1.85): `push_point` no longer uses a let chain (stable since 1.88). The gate runs `cargo check --workspace --lib` with that toolchain before the tests; without the toolchain the step says it was not run, and with `CI=true` a missing toolchain fails the gate.
- The README examples test skips with the reason `skipped: rustc builds for <host>; this program runs on <arch> <os>` only when rustc builds for another processor or system than the running test program; with `RICEMATH_REPO_TESTS=1` that skip is a failure, and a native machine builds and checks every example.
- The gate and `release-ci.yml` test the crate package as a user gets it: the gate unpacks it with no python3, node or git, and each CI job runs `cargo test` in the unpacked folder; tests of the repository (documents, lint, generators) are left out of the package.
- The gate puts `$HOME/.local/opt/gnatcheck/gate-bin` on the PATH, runs gnatcheck with the four rules of `ada/gnatcheck.rules` and fails on any finding or unknown rule; a missing AUnit is an error when gprbuild is found. `Simplest_Between` is split into a helper, and the two bounded recursions are exempted.

- The GitHub workflow `gate` runs for pushes to `main`, `dev-*`, `release/**` and tags, and for pull requests; task branches are no longer run on GitHub.
- Ada has `Hex_Grundy` (`hex_grundy`) in `Ricemath_Cgt.Octal`, with a replay test on `tests/data/hex_games.tsv`.
- The workflow `wheels.yml` builds a Python source package and wheels for free-threaded Python 3.14t as extra artifacts (`extra-*`); they are not published.
- The C release has archives for Windows on ARM64 and for the levels x86-64-v3 and x86-64-v4 (Linux and Windows); the normal archives stay baseline.
- The C library `capi/` has 25 functions (not `thermograph`), status codes and error details. The header is `capi/include/ricemath_cgt.h`.
- Eleven more functions are available in their modules, not at the crate root: `nim_discrete_log`, `nim_is_primitive`, `nim_product_128`, `nim_square_128`, `nim_power_128`, `nim_inverse_128`, `staircase_nim_winning_move`, `lasker_nim_grundy`, `lasker_nim_is_p_position`, `hex_grundy` and `green_graph_value`. The library has 37 functions in all.
- The C header declares 39 exports: 36 functions (all 37 except `thermograph`) and 3 helpers (`rm_cgt_error_kind`, `rm_cgt_error_kind_name` and `rm_cgt_version`).

## 0.1.2 (2026-12-14)

- Rust crate `ricemath-cgt` and Python package `pyrmathcgt`.
- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- The pages also show the eleven functions that are in their modules, not at the crate root: `nim_discrete_log`, `nim_is_primitive`, `nim_product_128`, `nim_square_128`, `nim_power_128`, `nim_inverse_128`, `staircase_nim_winning_move`, `lasker_nim_grundy`, `lasker_nim_is_p_position`, `hex_grundy` and `green_graph_value`. The library has 37 functions in all.
- The README states a limit of `thermograph`: a game that hides a number, such as `{-5 | 5}`, gives `NoValue`.

## 0.1.1 (2026-12-08)

- Rust crate `ricemath-cgt` on crates.io. Python package `pyrmathcgt` (0.1.1, 2026-12-11) and JavaScript package `@ricemath/cgt` (0.1.1, 2026-12-12) have the same functions.

## 0.1.0 (2026-12-07)

First release of the Rust crate `ricemath-cgt` on crates.io. Every result is exact. The library has no dependency.

- `Dyadic`: exact fractions `m / 2^k`, with checked arithmetic, ordering and text form. `Error` and `VERSION`.
- `nim`: `nim_product`, `nim_square`, `nim_power`, `nim_inverse` for nimbers below 2^64.
- `nimfield`: `nim_sqrt`, `nim_trace`, `nim_order`.
- `nimpos`: `nim_winning_move`, `misere_nim_is_p_position`, `moore_nim_is_p_position`.
- `subtraction`: `subtraction_grundy`, `subtraction_period`.
- `octal`: `octal_grundy`, `octal_period`, with a proof of the repeat.
- `surreal`: `birthday`, `simplest_between`, `sign_expansion`, `from_sign_expansion`, `canonical_options`.
- `hackenbush`: `blue_red_string_value`, `green_tree_value`.
- `wythoff`: `wythoff_pair`, `is_wythoff_p_position`, `wythoff_winning_move`.
- `thermograph`: `Thermograph`, `thermograph_of_number`, `thermograph` and `MAX_POINTS`.
- All 26 functions are available at the crate root. The crate also works without `std`.
