"""Validate the combined Maven jar's resource input without external packages."""
from pathlib import Path

EXPECTED = {
    "linux-x86_64/libricemath_cgt_capi.so",
    "linux-aarch64/libricemath_cgt_capi.so",
    "macos-x86_64/libricemath_cgt_capi.dylib",
    "macos-aarch64/libricemath_cgt_capi.dylib",
    "windows-x86_64/ricemath_cgt_capi.dll",
    "windows-aarch64/ricemath_cgt_capi.dll",
}
root = Path("java/src/main/resources/native")
actual = {path.relative_to(root).as_posix() for path in root.rglob("*") if path.is_file()}
if actual != EXPECTED:
    message = f"Native resource mismatch: missing={EXPECTED - actual}, extra={actual - EXPECTED}"
    raise SystemExit(message)
if any((root / name).stat().st_size == 0 for name in EXPECTED):
    message = "Empty native library resource"
    raise SystemExit(message)
print("Maven native resources: all six platforms present")
