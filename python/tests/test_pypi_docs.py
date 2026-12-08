"""Check the documents that the PyPI page links: install guide, wheel notes and Python notes."""

import contextlib
import io
import re
import runpy
import tomllib
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
DOCS = {
    "Install": ROOT / "docs" / "python-install.md",
    "Wheels": ROOT / "docs" / "python-wheels.md",
    "Python notes": ROOT / "docs" / "python-notes.md",
}
BASE = "https://github.com/ricemath/ricemath-cgt/blob/main/"
BLOCK = re.compile(r"^```python\n(.*?)^```", re.DOTALL | re.MULTILINE)


def read(path: Path) -> str:
    """Return the text of a file of the repository."""
    return path.read_text(encoding="utf-8")


def code_blocks() -> list[tuple[str, int, str]]:
    """Return each python block of the install guide and the notes, except `# not run` blocks."""
    blocks = []
    for key in ("Install", "Python notes"):
        for number, code in enumerate(BLOCK.findall(read(DOCS[key]))):
            if not code.startswith("# not run"):
                blocks.append((DOCS[key].name, number, code))
    return blocks


def test_documents_exist_and_start_with_a_title() -> None:
    """Given the head, when each document is read, then it starts with a level-one title."""
    for path in DOCS.values():
        assert read(path).startswith("# "), path


def test_relative_links_point_to_files() -> None:
    """Given the documents, when each relative link is resolved, then the file exists."""
    for path in DOCS.values():
        for link in re.findall(r"\]\(\s*([^)\s]+)", read(path)):
            if link.startswith(("https://", "http://", "#")):
                continue
            target = (path.parent / link.split("#", 1)[0]).resolve()
            assert target.exists(), f"{path.name}: {link}"


def test_pyproject_has_the_document_urls() -> None:
    """Given pyproject.toml, when [project.urls] is read, then it links the documents."""
    urls = tomllib.loads(read(ROOT / "python" / "pyproject.toml"))["project"]["urls"]
    for key, path in DOCS.items():
        assert urls[key] == BASE + path.relative_to(ROOT).as_posix()
    if (ROOT / "CHANGELOG.md").is_file():
        assert urls["Changelog"] == BASE + "CHANGELOG.md"
    assert all(url.startswith("https://") for url in urls.values())


def test_readme_links_the_documents() -> None:
    """Given python/README.md, when it is read, then it links the three documents."""
    readme = read(ROOT / "python" / "README.md")
    for path in DOCS.values():
        assert f"]({BASE}{path.relative_to(ROOT).as_posix()})" in readme


def test_no_repository_work_text() -> None:
    """Given the documents, when they are read, then they hold no text about repository work."""
    # Case matters: the lower-case form of the class name `UnknownError` holds "owner".
    banned = ("factory-progress", "dev-0", "owner", "path/to/")
    for path in DOCS.values():
        text = read(path)
        assert [word for word in banned if word in text] == [], path


def test_there_are_python_blocks() -> None:
    """Given the install guide and the notes, when blocks are found, then each file has one."""
    names = {name for name, _, _ in code_blocks()}
    assert names == {"python-install.md", "python-notes.md"}


@pytest.mark.parametrize(("name", "number", "code"), code_blocks())
def test_python_block_runs(name: str, number: int, code: str, tmp_path: Path) -> None:
    """Given a python block, when it runs, then it raises no error."""
    script = tmp_path / f"{Path(name).stem.replace('-', '_')}_block{number}.py"
    script.write_text(code, encoding="utf-8")
    with contextlib.redirect_stdout(io.StringIO()):
        runpy.run_path(str(script), run_name="__main__")
