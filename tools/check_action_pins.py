"""Gate check: GitHub Actions pins in .github/workflows/*.yml.

Fails when a workflow pins pypa/gh-action-pypi-publish to the commit that does
not exist (the bad pin below), or when a `uses: owner/repo@<ref>` line has a ref
that is not 40 lowercase hex characters. The gate has no network, so it never
asks GitHub whether a sha exists.

Standard library only. `--self-test` checks the rules on built-in samples.
"""

import re
import sys
from pathlib import Path

BAD_PYPI_PIN = "aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
GOOD_PYPI_PIN = "7245906fb61fa33a13554f9d5fb856fe61758086"
USES_RE = re.compile(r"^\s*(?:-\s*)?uses:\s*([^\s#]+)")
FULL_SHA_RE = re.compile(r"^[0-9a-f]{40}$")


def check_text(name: str, text: str) -> list[str]:
    """Return 'file:line: message' problems for one workflow text."""
    problems = []
    for number, line in enumerate(text.splitlines(), start=1):
        if BAD_PYPI_PIN in line:
            problems.append(
                f"{name}:{number}: pypa/gh-action-pypi-publish is pinned to "
                f"{BAD_PYPI_PIN}, which does not exist; use {GOOD_PYPI_PIN} (v1.14.3)"
            )
            continue
        match = USES_RE.match(line)
        if not match:
            continue
        target = match.group(1)
        if target.startswith(("./", "docker://")) or "@" not in target:
            continue
        ref = target.rsplit("@", 1)[1]
        if not FULL_SHA_RE.match(ref):
            problems.append(
                f"{name}:{number}: `uses: {target}` has a ref that is not a 40 lowercase hex sha"
            )
    return problems


def check_tree(root: Path) -> list[str]:
    """Check every workflow file under .github/workflows of the repository root."""
    problems: list[str] = []
    for path in sorted(Path(root, ".github", "workflows").glob("*.y*ml")):
        text = path.read_text(encoding="utf-8")
        problems.extend(check_text(str(path), text))
    return problems


def self_test() -> int:
    """Run the three sample cases: bad pin, short sha, correct file."""
    good = (
        "steps:\n"
        "  - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n"
        f"  - uses: pypa/gh-action-pypi-publish@{GOOD_PYPI_PIN} # v1.14.3\n"
    )
    bad_pin = (
        "steps:\n"
        f"  - uses: pypa/gh-action-pypi-publish@{BAD_PYPI_PIN} # v1.14.3\n"
    )
    short_sha = (
        "steps:\n"
        "  - uses: actions/checkout@3d3c42e # v7.0.1\n"
    )
    cases = [
        ("bad pin", bad_pin, True),
        ("short sha", short_sha, True),
        ("correct file", good, False),
    ]
    failures = []
    for label, text, want_fail in cases:
        found = check_text("sample.yml", text)
        if bool(found) != want_fail:
            failures.append(f"self-test '{label}': expected failure={want_fail}, got {found}")
    if failures:
        for line in failures:
            print(line, file=sys.stderr)
        return 1
    print("check_action_pins self-test: 3 cases ok")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test with --self-test, otherwise check the repository tree."""
    if "--self-test" in argv:
        return self_test()
    root = Path(__file__).resolve().parent.parent
    problems = check_tree(root)
    for line in problems:
        print(line, file=sys.stderr)
    if problems:
        return 1
    print("action pins: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
