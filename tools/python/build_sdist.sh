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
python3 -I - "$out_folder" <<'PY'
import os
import sys
import tarfile
import tempfile
from pathlib import Path

folder = Path(sys.argv[1])
archives = list(folder.glob("*.tar.gz"))
if len(archives) != 1:
    raise SystemExit(f"expected one source package, found {archives}")
archive = archives[0]
temporary = None
try:
    with tempfile.NamedTemporaryFile(dir=folder, suffix=".tar.gz", delete=False) as output:
        temporary = Path(output.name)
    with tarfile.open(archive, "r:gz") as source, tarfile.open(temporary, "w:gz") as target:
        for member in source.getmembers():
            parts = Path(member.name).parts
            vendored = "vendor" in parts and "generated" in parts and "num-core" in parts
            if vendored and (Path(member.name).name.startswith("LICENSE-") or Path(member.name).name == "NOTICE"):
                continue
            body = source.extractfile(member) if member.isfile() else None
            target.addfile(member, body)
    os.replace(temporary, archive)
except BaseException:
    if temporary is not None:
        temporary.unlink(missing_ok=True)
    raise
PY
