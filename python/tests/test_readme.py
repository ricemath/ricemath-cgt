"""Check the package page that PyPI shows: `python/README.md` and its metadata."""

import contextlib
import io
import re
import runpy
import tomllib
from pathlib import Path

PACKAGE = Path(__file__).resolve().parents[1]
README = (PACKAGE / "README.md").read_text(encoding="utf-8")


def test_example_prints_the_documented_output(tmp_path: Path) -> None:
    """The first python block prints the text block that follows it."""
    found = re.search(r"```python\n(.*?)```.*?```text\n(.*?)```", README, re.DOTALL)
    assert found is not None
    code, expected = found.groups()
    assert code == README.split("```python\n", 1)[1].split("```", 1)[0]
    script = tmp_path / "readme_example.py"
    script.write_text(code, encoding="utf-8")
    stdout = io.StringIO()
    with contextlib.redirect_stdout(stdout):
        runpy.run_path(str(script), run_name="__main__")
    assert stdout.getvalue() == expected


def test_pyproject_names_the_readme_and_urls() -> None:
    """The readme is the file, and the project has its four links."""
    text = (PACKAGE / "pyproject.toml").read_text(encoding="utf-8")
    project = tomllib.loads(text)["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    assert {"Homepage", "Documentation", "Repository", "Issues"} <= project["urls"].keys()


def test_every_link_is_absolute() -> None:
    """PyPI does not resolve relative links."""
    inline = re.findall(r"\]\(\s*([^)\s]+)", README)
    reference = re.findall(r"^\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE)
    assert inline
    assert [link for link in inline + reference if not link.startswith("https://")] == []


def test_no_repository_work_text() -> None:
    """The page holds no text about the work on the repository."""
    # Case matters: the lower-case form of the class name `UnknownError` holds "owner".
    banned = ("factory-progress", "dev-0", "owner", "Owner", "path/to/")
    assert [word for word in banned if word in README] == []
