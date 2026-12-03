"""Check the Python example and the documented public API against the package."""

import re
import subprocess
import sys
from pathlib import Path

import ricemath_cgt as cgt

ROOT = Path(__file__).resolve().parents[2]


def output_block(document: str, example: str) -> str:
    """Require a nonempty text block immediately after the example marker."""
    marker = f"<!-- expected output of {example} -->"
    match = re.search(re.escape(marker) + r"\n```text\n(.+?)```", document, re.DOTALL)
    assert match is not None, marker
    block = match.group(1)
    assert block.strip(), marker
    return block


def test_example_matches_python_and_c_docs() -> None:
    """Given the example, when run, then its output equals both documented blocks."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    expected = output_block(document, "python/examples/example.py")
    c_document = (ROOT / "docs/c-api.md").read_text(encoding="utf-8")
    assert expected == output_block(c_document, "capi/examples/example.c")
    completed = subprocess.run(
        [sys.executable, str(ROOT / "python/examples/example.py")],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    )
    assert completed.stdout == expected
    assert completed.stderr == ""


def test_document_covers_public_api() -> None:
    """Given the guide, when checked, then its sections and API cover every export."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    for section in ("Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example"):
        assert f"## {section}\n" in document
    api = document.split("## API\n", 1)[1].split("\n## ", 1)[0]
    names = set(re.findall(r"^\| `([^`]+)` \|", api, re.MULTILINE))
    assert names == set(cgt.__all__)
