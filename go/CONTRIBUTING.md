# Contributing

The Go code is a port. Behaviour comes from the Rust crate and from spec/ of this repository. A change starts there.

## Test

- In go/, run `go test ./...`.
- In the repository root, run `tools/gate.sh` for everything.

## Format and lint

The gate runs `gofumpt`, `goimports`, `staticcheck` and `golangci-lint`. The lint rules are in .golangci.yml.

## Fixtures

The files in testdata/fixtures are copies of tests/fixtures. The gate checks this. Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-cgt/issues.
