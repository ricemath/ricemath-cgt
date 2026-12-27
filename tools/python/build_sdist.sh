#!/usr/bin/env bash
# Build the Python source distribution without duplicate root licence files.
set -euo pipefail

if [ "$#" -ne 1 ]; then
  printf 'usage: build_sdist.sh OUT_FOLDER\n' >&2
  exit 2
fi

script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
repo_root=$(cd -- "$script_dir/../.." && pwd)
python_dir="$repo_root/python"
out_folder=$1
case "$out_folder" in
  /*) ;;
  *) out_folder="$PWD/$out_folder" ;;
esac

saved=$(mktemp -d "${TMPDIR:-/tmp}/cgt-sdist.XXXXXX")
restore_licences() {
  local result=$?
  trap - EXIT
  for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
    if [ -e "$saved/$name" ]; then
      mv -- "$saved/$name" "$python_dir/$name" || result=1
    fi
  done
  rmdir "$saved" || result=1
  exit "$result"
}
trap restore_licences EXIT

for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ -e "$python_dir/$name" ]; then
    mv -- "$python_dir/$name" "$saved/$name"
  fi
done

cd "$python_dir"
"${MATURIN:-maturin}" sdist --out "$out_folder"
