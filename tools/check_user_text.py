"""Check that the text that users read has no work-planning words.

Standard library only. Fails, with file and line, on:
  - "plan row" and "plan rows";
  - a task name: "CGT-" followed by at least three more words in capitals,
    each joined by "-";
  - "Row " or "task " before a word that starts with "CGT-".

Scanned: README.md, CHANGELOG.md, */README.md, docs/*.md, docs/pages/,
docs/guide/, docs/validation/, the citation fields of spec/ (source, via,
read, locator, note), and the doc comments of src/ (lines with ///, //!).
Not scanned: code blocks, cobol/, PROVENANCE.md, PLAN.md, docs/planning/,
docs/expansion/, docs/sources/. The key "row:" of a spec file is not scanned.

Usage:
  python3 -I tools/check_user_text.py            # check the repository
  python3 -I tools/check_user_text.py --self-test
"""

import pathlib
import re
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent

# Work notes in docs/ that no page links to. Each entry is (path, reason).
# They are not scanned. Empty: every file in the scanned folders is user text.
WORK_NOTES = []

PLAN_ROW = re.compile(r"\bplan rows?\b")
TASK_NAME = re.compile(r"\bCGT-[A-Z0-9]+(?:-[A-Z0-9]+){3,}\b")
ROW_BEFORE_CGT = re.compile(r"\b(?:Row|row|task|Task) +CGT-")
CITATION_KEY = re.compile(r"^(\s*(?:-\s+)?)(source|via|read|locator|note):")
YAML_KEY = re.compile(r"^\s*(?:-\s+)?[A-Za-z_][A-Za-z0-9_]*:")


def problems_in_line(text: str, where: str, line_no: int, out: list[str]) -> None:
    """Add a problem for each forbidden pattern found in one line."""
    if PLAN_ROW.search(text):
        out.append(f"{where}:{line_no}: 'plan row' is work words, not user text")
    if TASK_NAME.search(text):
        out.append(f"{where}:{line_no}: task name in user text")
    if ROW_BEFORE_CGT.search(text):
        out.append(f"{where}:{line_no}: 'Row' or 'task' before a task name")


def check_markdown(path: pathlib.Path, rel: str, out: list[str]) -> None:
    """Check the text lines of a Markdown file, skipping code blocks."""
    in_code = False
    for n, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if line.lstrip().startswith("```"):
            in_code = not in_code
            continue
        if not in_code:
            problems_in_line(line, rel, n, out)


def check_spec(path: pathlib.Path, rel: str, out: list[str]) -> None:
    """Check the citation fields of a spec file."""
    lines = path.read_text(encoding="utf-8").splitlines()
    for i, line in enumerate(lines):
        m = CITATION_KEY.match(line)
        if not m:
            continue
        indent = len(m.group(1))
        problems_in_line(line, rel, i + 1, out)
        # Continuation lines: indented more than the key, until the next key.
        for j in range(i + 1, len(lines)):
            nxt = lines[j]
            if not nxt.strip():
                continue
            if len(nxt) - len(nxt.lstrip()) <= indent or YAML_KEY.match(nxt):
                break
            problems_in_line(nxt, rel, j + 1, out)


def check_doc_comments(path: pathlib.Path, rel: str, out: list[str]) -> None:
    """Check the doc comments of a Rust file."""
    for n, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        s = line.lstrip()
        if s.startswith(("///", "//!")):
            problems_in_line(s, rel, n, out)


PAGE_SUFFIXES = (".md", ".txt", ".html", ".json", ".toml")


def page_files(root: pathlib.Path) -> list[tuple[str, pathlib.Path]]:
    """Markdown and page files that users read."""
    found = [root / n for n in ("README.md", "CHANGELOG.md") if (root / n).is_file()]
    found += sorted(root.glob("*/README.md")) + sorted(root.glob("docs/*.md"))
    for folder in ("docs/pages", "docs/guide", "docs/validation"):
        found += sorted(
            p for p in (root / folder).rglob("*")
            if p.is_file() and p.suffix in PAGE_SUFFIXES
        )
    return [("md", p) for p in found]


def collect(root: pathlib.Path) -> list[tuple[str, pathlib.Path]]:
    """Yield (kind, path) for every scanned file, minus the work notes."""
    skip = {(root / p).as_posix() for p, _ in WORK_NOTES}
    files = page_files(root)
    files += [("spec", p) for p in sorted(root.glob("spec/*.yaml"))]
    files += [("rs", p) for p in sorted(root.glob("src/**/*.rs"))]
    return [(k, p) for k, p in files if p.as_posix() not in skip]


def run(root: pathlib.Path) -> list[str]:
    """Return every problem found in the scanned files."""
    out = []
    for kind, path in collect(root):
        rel = path.relative_to(root).as_posix()
        if kind == "md":
            check_markdown(path, rel, out)
        elif kind == "spec":
            check_spec(path, rel, out)
        else:
            check_doc_comments(path, rel, out)
    return out


def self_test() -> int:
    """Check that the rules fail and pass the cases they should."""
    failures = []

    def expect(label: str, text: str, *, want_fail: bool) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            (root / "docs" / "pages").mkdir(parents=True)
            (root / "docs" / "pages" / "page.md").write_text(text + "\n", encoding="utf-8")
            found = run(root)
        if bool(found) != want_fail:
            failures.append(f"self-test {label}: expected fail={want_fail}, got {found}")

    expect("plan row fails", "See the plan row for this.", want_fail=True)
    expect("plan rows fails", "Two plan rows differ.", want_fail=True)
    expect("task name fails", "CGT-C-EXPORT-1-THERMOGRAPH is skipped.", want_fail=True)
    expect("Row before task name fails", "Row CGT-NIMBER-FIELD-2-128 is open.",
           want_fail=True)
    expect("task before task name fails", "the task CGT-NIMBER-FIELD-2-128 is open.",
           want_fail=True)
    expect("COBOL name passes", "The COBOL name RM-ADD-OK is kept.", want_fail=False)
    expect("plain text passes",
           "The thermograph export is not yet in the C layer.", want_fail=False)
    expect("code block is not scanned", "```\nCGT-C-EXPORT-1-THERMOGRAPH\n```", want_fail=False)

    # A spec citation field fails; the row key does not.
    with tempfile.TemporaryDirectory() as tmp:
        root = pathlib.Path(tmp)
        (root / "spec").mkdir()
        (root / "spec" / "x.yaml").write_text(
            "row: CGT-NIMBER-FIELD-2-128\n"
            "citation:\n"
            "  source: Some book\n"
            "  note: from the plan row of CGT-NIMBER-FIELD-2-128\n",
            encoding="utf-8",
        )
        found = run(root)
        if len(found) != 2 or any(":4:" not in f for f in found):
            failures.append(f"self-test spec citation: got {found}")

    if failures:
        for f in failures:
            print(f, file=sys.stderr)
        return 1
    print("check_user_text self-test: ok")
    return 0


def main(argv: list[str]) -> int:
    """Run the check, or its self-test with --self-test."""
    if "--self-test" in argv:
        return self_test()
    found = run(ROOT)
    for f in found:
        print(f, file=sys.stderr)
    if found:
        print(f"check_user_text: {len(found)} problem(s) in user text", file=sys.stderr)
        return 1
    print("check_user_text: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
