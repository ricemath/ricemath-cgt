#!/usr/bin/env python3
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


def problems_in_line(text, where, line_no, out):
    if PLAN_ROW.search(text):
        out.append(f"{where}:{line_no}: 'plan row' is work words, not user text")
    if TASK_NAME.search(text):
        out.append(f"{where}:{line_no}: task name in user text")
    if ROW_BEFORE_CGT.search(text):
        out.append(f"{where}:{line_no}: 'Row' or 'task' before a task name")


def check_markdown(path, rel, out):
    in_code = False
    for n, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if line.lstrip().startswith("```"):
            in_code = not in_code
            continue
        if not in_code:
            problems_in_line(line, rel, n, out)


def check_spec(path, rel, out):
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


def check_doc_comments(path, rel, out):
    for n, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        s = line.lstrip()
        if s.startswith("///") or s.startswith("//!"):
            problems_in_line(s, rel, n, out)


def collect(root):
    """Yield (kind, path, relative name) for every scanned file."""
    def rel(p):
        return p.relative_to(root).as_posix()

    skip = {rel(root / p) for p, _ in WORK_NOTES}
    files = []
    for name in ("README.md", "CHANGELOG.md"):
        if (root / name).is_file():
            files.append(("md", root / name))
    for p in sorted(root.glob("*/README.md")):
        files.append(("md", p))
    for p in sorted(root.glob("docs/*.md")):
        files.append(("md", p))
    for folder in ("docs/pages", "docs/guide", "docs/validation"):
        d = root / folder
        if d.is_dir():
            for p in sorted(d.rglob("*")):
                if p.is_file() and p.suffix in (".md", ".txt", ".html", ".json", ".toml"):
                    files.append(("md", p))
    for p in sorted(root.glob("spec/*.yaml")):
        files.append(("spec", p))
    for p in sorted(root.glob("src/**/*.rs")):
        files.append(("rs", p))
    return [(k, p) for k, p in files if rel(p) not in skip]


def run(root):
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


def self_test():
    failures = []

    def expect(label, text, want_fail):
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            (root / "docs" / "pages").mkdir(parents=True)
            (root / "docs" / "pages" / "page.md").write_text(text + "\n", encoding="utf-8")
            found = run(root)
        if bool(found) != want_fail:
            failures.append(f"self-test {label}: expected fail={want_fail}, got {found}")

    expect("plan row fails", "See the plan row for this.", True)
    expect("plan rows fails", "Two plan rows differ.", True)
    expect("task name fails", "CGT-C-EXPORT-1-THERMOGRAPH is skipped.", True)
    expect("Row before task name fails", "Row CGT-NIMBER-FIELD-2-128 is open.", True)
    expect("task before task name fails", "the task CGT-NIMBER-FIELD-2-128 is open.", True)
    expect("COBOL name passes", "The COBOL name RM-ADD-OK is kept.", False)
    expect("plain text passes", "The thermograph export is not yet in the C layer.", False)
    expect("code block is not scanned", "```\nCGT-C-EXPORT-1-THERMOGRAPH\n```", False)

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


def main(argv):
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
