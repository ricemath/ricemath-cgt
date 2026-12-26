# CI template

This repository holds its own full workflow files. No workflow calls a workflow of another repository.
The files `release-ci.yml`, `wheels.yml` and `c-release.yml` in `.github/workflows/` come from a template.
The template files are kept as evidence in `docs/sources/ci-template/`. This repository does not read the source repository again.

## Values to change

Each file has one `env` block at the top. Change only these values for another library.

| Name | Meaning | Value here | Files |
| --- | --- | --- | --- |
| `LIB_CRATE` | Name of the main crate | `ricemath-cgt` | `release-ci.yml` |
| `LIB_CAPI_PACKAGE` | Cargo package of the C library | `ricemath-cgt-capi` | all three |
| `LIB_CAPI_FILE` | File stem of the C library | `ricemath_cgt_capi` | all three |
| `LIB_HEADER` | Name of the C header | `ricemath_cgt.h` | `c-release.yml` |
| `LIB_WASM_PACKAGE` | Cargo package of the wasm crate | `ricemath-cgt-wasm` | `release-ci.yml`, `wheels.yml` |
| `LIB_PYTHON_PACKAGE` | Name of the Python package | `pyrmathcgt` | `release-ci.yml`, `wheels.yml` |
| `LIB_REPLAY_EXAMPLE` | Example that writes the fixture replay | `fixture_results` | `release-ci.yml`, `wheels.yml` |

The `publish` job of `wheels.yml` has fixed text, because PyPI and `tools/gate.sh` check it.
Change its package name and URL by hand.

## Layers a library may lack

- No C library: delete `c-release.yml` and the C steps of `release-ci.yml`.
- No wasm crate: remove `LIB_WASM_PACKAGE` and the replay steps that use it in `wheels.yml`.
- No Python package: delete `wheels.yml`.

## Fixed rules

- Pin each action to a full commit id.
- Do not use `-march=native` or `target-cpu=native`.
- Do not use `macos-13` or `macos-14`.
- Line ends stay LF: the `GIT_CONFIG_*` values in `env` set `core.autocrlf` and `core.eol` before the checkout.

## Changes from the template

- `wheels.yml`: the replay steps run `python/tests/test_pyo3_wheel.py` and `python/tests/test_replay.py` against the built wheel. The publish job is the one that PyPI already trusts.
- `wheels.yml`: the C library is built and copied into the wheel package before `maturin build`.
- `release.yml` is not part of the template here. This repository keeps its own file.
- `release-ci.yml`: each job packs the core crate with `cargo package`, unpacks the one `.crate` file and runs its tests there (`cross test` with `.github/cross.toml` for the emulated targets). Other crates run only their function tests.
