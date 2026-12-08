# Python release: pyrmathcgt on PyPI

The workflow `.github/workflows/wheels.yml` builds the wheels and publishes them to PyPI when a
tag `py-v*` is pushed. It uses PyPI trusted publishing: there is no API token and no secret.
Nothing is uploaded by a change to the repository alone.

## One-time setup (owner)

Create a trusted publisher for the PyPI project `pyrmathcgt` with these fields:

| Field | Value |
|---|---|
| PyPI project | `pyrmathcgt` |
| Owner | `ricemath` |
| Repository | `ricemath-cgt` |
| Workflow | `wheels.yml` |
| Environment | `pypi` |

The trusted publisher must exist before the first tag is pushed.

## Release steps

1. Bump `version` in `python/pyproject.toml` (for example `version = "0.1.1"`).
2. Merge the change to the main branch.
3. Push the tag `py-v<version>` on the main branch, for example `py-v0.1.1`.
4. The workflow builds the wheels on all platforms. The job `publish` then checks that the
   `version` in `python/pyproject.toml` equals the tag without `py-v`, checks that every file in
   `dist` starts with `pyrmathcgt-`, and uploads the wheels with `pypa/gh-action-pypi-publish`.

A tag `v*` (for the Rust crate) does not start this workflow.
