"""Check that the version of python/pyproject.toml is the version of the root Cargo.toml.

The Python package pyrmathcgt has the version of the crate ricemath-cgt. Run with --self-test to
check that the rule accepts equal versions and rejects a different or a missing version.
"""

from __future__ import annotations

import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def table_version(text: str, table: str) -> str | None:
    """Return the version string of the [table] section of a TOML text, or None."""
    try:
        data = tomllib.loads(text)
    except tomllib.TOMLDecodeError:
        return None
    section = data.get(table)
    if not isinstance(section, dict):
        return None
    version = section.get("version")
    return version if isinstance(version, str) else None


def check(cargo: str, pyproject: str) -> list[str]:
    """Return the errors for the root Cargo.toml text and the python/pyproject.toml text."""
    crate = table_version(cargo, "package")
    python = table_version(pyproject, "project")
    if crate is None:
        return ["root Cargo.toml has no [package] version"]
    if python is None:
        return ["python/pyproject.toml has no [project] version"]
    if python != crate:
        return [
            f"python/pyproject.toml version {python} differs from root Cargo.toml version {crate}"
        ]
    return []


def self_test() -> list[str]:
    """Return a message for each case where check() gives the wrong answer."""
    cargo = '[package]\nname = "ricemath-cgt"\nversion = "1.2.3"\n'
    pyproject = '[project]\nname = "pyrmathcgt"\nversion = "1.2.3"\n'
    failures = []
    if check(cargo, pyproject):
        failures.append("equal versions were rejected")
    if not check(cargo, pyproject.replace("1.2.3", "1.2.4")):
        failures.append("a different pyproject version was accepted")
    if not check(cargo.replace("1.2.3", "1.3.0"), pyproject):
        failures.append("a different Cargo.toml version was accepted")
    if not check(cargo, re.sub(r"version = .*\n", "", pyproject)):
        failures.append("a missing pyproject version was accepted")
    if not check(re.sub(r"version = .*\n", "", cargo), pyproject):
        failures.append("a missing Cargo.toml version was accepted")
    return failures


def main() -> int:
    """Check the repository, or run the self-test with --self-test."""
    if "--self-test" in sys.argv[1:]:
        failures = self_test()
        for failure in failures:
            print(f"check_python_version self-test: {failure}", file=sys.stderr)
        if failures:
            return 1
        print("check_python_version self-test: 5 cases correct")
        return 0
    cargo = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    pyproject = (ROOT / "python" / "pyproject.toml").read_text(encoding="utf-8")
    errors = check(cargo, pyproject)
    for error in errors:
        print(f"gate: ERROR: {error}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
