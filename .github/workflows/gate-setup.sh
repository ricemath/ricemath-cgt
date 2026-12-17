#!/usr/bin/env bash
# Provision the CI runner before the offline gate starts.
set -euo pipefail
cd "$(dirname "$0")/../.."
export CARGO_BUILD_JOBS=2 GOMAXPROCS=2 GOFLAGS=-p=2

sudo apt-get update
sudo apt-get install -y binutils build-essential clang-tidy cppcheck \
  gcc-mingw-w64-x86-64 octave-dev libperl-critic-perl libtest2-suite-perl \
  octave perltidy r-base r-cran-testthat wine wine64
# Ada tools: compiler, builder, AUnit, then the Alire tools for format, rules and proof.
sudo apt-get install -y gnat gprbuild libaunit-dev
# gnatformat, gnatcheck and gnatprove: the gate prints SKIPPED when a host lacks them.
sudo apt-get install -y gnatformat gnatcheck gnatprove || true
rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu
sudo npm install --global typescript@5.9.3
python3 -m pip install --user --break-system-packages \
  ruff==0.17.6 pytest==9.2.0 miss_hit==0.9.44 maturin==1.9.6

# The gate and the Excel lint configuration share this external tool directory.
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
npm install --prefix "$JS_TOOLS" --no-audit --no-fund \
  eslint@9 prettier@3 typescript@5.9.3 typescript-eslint@8 @types/node@22

go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0

cargo fetch --locked
cargo fetch --locked --manifest-path capi/Cargo.toml
cargo fetch --locked --manifest-path python/pyo3/Cargo.toml
