#!/usr/bin/env bash
# Usage: sdist_install_check.sh <folder with the .tar.gz> <results file>
# Install the source package in a new virtual environment with NO built C library, then replay.
set -euo pipefail
dir=${1:?folder with the .tar.gz}
results=${2:?results file}
root=$(cd "$(dirname "$0")/../.." && pwd)
dir=$(cd "$dir" && pwd)
results=$(cd "$(dirname "$results")" && pwd)/$(basename "$results")
unset RICEMATH_CGT_LIB RICEMATH_CGT_PYO3 PYTHONPATH
export PYTHONDONTWRITEBYTECODE=1
# The run is offline unless the caller sets CARGO_NET_OFFLINE=false.
export CARGO_NET_OFFLINE=${CARGO_NET_OFFLINE:-true}
offline=(--offline)
[ "$CARGO_NET_OFFLINE" = false ] && offline=()
archives=("$dir"/*.tar.gz)
[ "${#archives[@]}" -eq 1 ] || { echo "expected one .tar.gz in $dir" >&2; exit 1; }
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
python3 -m venv --system-site-packages "$tmp/venv"
py="$tmp/venv/bin/python"
[ -x "$py" ] || py="$tmp/venv/Scripts/python.exe"
if "$py" -c 'import maturin' >/dev/null 2>&1; then
  "$py" -m pip install --quiet --no-deps --no-build-isolation "${archives[0]}"
else
  # maturin is only a program: build the wheel from the unpacked archive.
  mkdir "$tmp/src"
  tar xzf "${archives[0]}" -C "$tmp/src"
  (cd "$tmp/src"/*/ && maturin build --quiet --release "${offline[@]}" --out "$tmp/wheels")
  "$py" -m pip install --quiet --no-deps --no-index "$tmp"/wheels/*.whl
fi
site=$("$py" -c 'import sysconfig; print(sysconfig.get_paths()["purelib"])')
if [ -e "$site/pyrmathcgt/_lib" ]; then
  echo "_lib/ exists in the install: $site/pyrmathcgt/_lib" >&2
  exit 1
fi
mkdir "$tmp/run"
cd "$tmp/run"
"$py" -I - <<'PY'
import importlib.util
import pyrmathcgt._native as native

spec = importlib.util.find_spec("pyrmathcgt._native_pyo3")
assert spec is not None and spec.origin, "the pyo3 module file is not installed"
assert native.LIB._name == spec.origin, f"ctypes loaded {native.LIB._name}, not {spec.origin}"
print("ctypes layer loaded", spec.origin)
PY
RICEMATH_CGT_RESULTS="$results" "$py" -m pytest -q -p no:cacheprovider "$root/python/tests/test_replay.py"
