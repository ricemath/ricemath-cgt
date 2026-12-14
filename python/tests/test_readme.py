"""Check the package page that PyPI shows: `python/README.md` and its metadata."""

import contextlib
import importlib
import io
import re
import runpy
import sys
import textwrap
import tomllib
from pathlib import Path

PACKAGE = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(PACKAGE))

pyrmathcgt = importlib.import_module("pyrmathcgt")

README = (PACKAGE / "README.md").read_text(encoding="utf-8")
FENCE = re.compile(r"^( *)```(\w*)\n(.*?)^\1```$", re.DOTALL | re.MULTILINE)
SECTIONS = [
    "## Install",
    "## Quick start",
    "## Functions",
    "## Errors",
    "## Number types",
    "## Accuracy",
    "## Release notes",
    "## Help",
]
FIELDS = [
    "**In plain words:**",
    "**Call:**",
    "**Inputs:**",
    "**Result:**",
    "**Errors:**",
    "**Example:**",
    "**Method:**",
]


def blocks() -> list[tuple[str, str]]:
    """Return (language, dedented text) of each fenced block, in page order."""
    return [(m.group(2), textwrap.dedent(m.group(3))) for m in FENCE.finditer(README)]


def run(code: str, folder: Path) -> str:
    """Run one example as a script in `folder` and return what it prints."""
    script = folder / "readme_example.py"
    script.write_text(code, encoding="utf-8")
    stdout = io.StringIO()
    with contextlib.redirect_stdout(stdout):
        runpy.run_path(str(script), run_name="__main__")
    return stdout.getvalue()


def test_sections_are_in_the_documented_order() -> None:
    """The top-level sections follow the order of the task."""
    found = [line for line in README.splitlines() if line.startswith("## ")]
    assert found == SECTIONS
    assert README.startswith("# pyrmathcgt\n")


def test_every_python_example_prints_the_documented_output(tmp_path: Path) -> None:
    """Each python block runs. The text block after it holds the printed output."""
    found = blocks()
    compared = 0
    for index, (language, code) in enumerate(found):
        if language != "python":
            continue
        printed = run(code, tmp_path)
        following = found[index + 1] if index + 1 < len(found) else ("", "")
        if following[0] == "text":
            assert printed == following[1], code
            compared += 1
        else:
            assert printed == "", code
    assert compared >= 38


def test_every_function_has_a_complete_section() -> None:
    """Each public function has a section with all seven fields, in order."""
    names = [
        name
        for name in pyrmathcgt.__all__
        if callable(getattr(pyrmathcgt, name)) and name[0].islower()
    ]
    assert len(names) == 36
    for name in names:
        match = re.search(rf"^### `{name}`\n(.*?)(?=^### |^## )", README, re.DOTALL | re.MULTILINE)
        assert match is not None, name
        positions = [match.group(1).find(field) for field in FIELDS]
        assert -1 not in positions, name
        assert positions == sorted(positions), name
        assert f"{name}(" in match.group(1), name


def test_pyproject_names_the_readme_and_urls() -> None:
    """The readme is the file, and the project has its links, keywords and classifiers."""
    text = (PACKAGE / "pyproject.toml").read_text(encoding="utf-8")
    project = tomllib.loads(text)["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    assert project["keywords"]
    assert not [c for c in project["classifiers"] if c.startswith("License ::")]
    urls = project["urls"]
    assert {"Homepage", "Documentation", "Repository", "Issues", "Changelog"} <= urls.keys()
    assert urls["Repository"] == "https://github.com/ricemath/ricemath-cgt"
    assert urls["Issues"] == "https://github.com/ricemath/ricemath-cgt/issues"


def test_every_link_is_absolute() -> None:
    """PyPI does not resolve relative links. A link is absolute or a `#` link in the page."""
    inline = re.findall(r"\]\(\s*([^)\s]+)", README)
    reference = re.findall(r"^\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE)
    assert inline
    bad = [link for link in inline + reference if not link.startswith(("https://", "#"))]
    assert bad == []
    headings = set(re.findall(r"^#+ `?([\w ]+?)`?$", README, re.MULTILINE))
    anchors = {h.lower().replace(" ", "-") for h in headings}
    assert [link for link in inline if link.startswith("#") and link[1:] not in anchors] == []


def test_no_repository_work_text() -> None:
    """The page holds no text about the work on the repository."""
    # Case matters: the lower-case form of the class name `UnknownError` holds "owner".
    banned = ("factory-progress", "dev-0", "owner", "Owner", "path/to/", "ctypes", "pyo3")
    assert [word for word in banned if word in README] == []
