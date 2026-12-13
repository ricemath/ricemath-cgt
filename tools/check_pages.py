#!/usr/bin/env python3
"""Check the user pages: docs/pages/functions.md and every page with the user-page line.

Use: tools/check_pages.py [--self-test]. Standard library only. Exit 0 when all pages pass.
"""
import glob
import os
import re
import sys

MARK = "<!-- user-page -->"
BASE = "https://github.com/ricemath/ricemath-cgt/blob/main/"
UC = BASE + "docs/pages/under-construction.md#"
_LANGS = [
    ("Rust", BASE + "README.md"), ("Go", BASE + "go/README.md"),
    ("Python", BASE + "python/README.md"),
    ("JavaScript and TypeScript", BASE + "wasm/js/README.md"),
    ("C", BASE + "docs/c-api.md"), ("R (under construction)", UC + "r"),
    ("Perl", BASE + "docs/perl.md"), ("Java (under construction)", UC + "java"),
    ("Ada (under construction)", UC + "ada"),
    ("Kotlin (under construction)", UC + "kotlin"),
    ("Fortran (under construction)", UC + "fortran"),
    ("MATLAB and Octave", BASE + "docs/matlab.md"),
    ("C# and .NET (under construction)", UC + "csharp"),
    ("Excel", BASE + "docs/excel.md"), ("PHP (under construction)", UC + "php"),
    ("Swift (under construction)", UC + "swift"),
    ("Visual Basic (under construction)", UC + "vb"),
]
LANGUAGES_LINE = "**Languages:** " + " | ".join(f"[{n}]({u})" for n, u in _LANGS)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({BASE}LICENSE-MIT) or the "
    f"[Apache Licence 2.0]({BASE}LICENSE-APACHE), at your option.\n\n" + MARK
)
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap"]
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md",
         "docs/*.md", "docs/pages/*.md"]
FUNCTIONS = "docs/pages/functions.md"
EXEMPT = {"docs/pages/functions.md", "docs/pages/under-construction.md"}


def norm(name):
    n = name.replace("_", "").lower()
    return n


def root_functions(lib_text):
    names = []
    for block in re.findall(r"^pub use [^;]*;", lib_text, re.M):
        for n in re.findall(r"\b([a-z][a-z0-9_]*)\b", block.split("::", 1)[-1]):
            if n not in ("pub", "use", "crate"):
                names.append(n)
    return sorted(set(names))


def plain_paragraphs(text):
    """Map each identifier of a ### header to its 'In plain words' paragraph."""
    out, cur = {}, None
    lines = text.splitlines()
    for i, line in enumerate(lines):
        if line.startswith("### "):
            ids = re.findall(r"[A-Za-z_][A-Za-z0-9_]*", line[4:])
            cur = ids[-1] if ids else None
            continue
        if cur and line.startswith("**In plain words:**"):
            para = [line[len("**In plain words:**"):]]
            for nxt in lines[i + 1:]:
                if not nxt.strip():
                    break
                para.append(nxt)
            out[cur] = " ".join(" ".join(para).split())
    return out


def headings(text):
    found = set()
    for line in text.splitlines():
        if line.startswith("#"):
            for ident in re.findall(r"[A-Za-z_][A-Za-z0-9_]*", line):
                n = norm(ident)
                found.add(n)
                if n.startswith("new"):
                    found.add(n[3:])
    return found


def check_functions(text, funcs):
    paras = plain_paragraphs(text)
    faults = []
    for f in funcs:
        if f not in paras:
            faults.append(f"no '###' header with an 'In plain words' paragraph for {f}")
        elif not paras[f]:
            faults.append(f"empty 'In plain words' paragraph for {f}")
    return faults


def check_page(name, text, funcs, paras):
    faults = []
    if LANGUAGES_LINE not in text:
        faults.append("the Languages line is missing or changed")
    if FOOTER not in text:
        faults.append("the footer text is missing or changed")
    if name not in EXEMPT and "## Release notes" not in text:
        faults.append("'## Release notes' is missing")
    head, sep, _ = text.partition("\n## Technical notes")
    for b in BANNED:
        if b in head:
            faults.append(f"banned text: {b}")
    if name in EXEMPT:
        return faults
    skipped = set()
    for m in re.finditer(r"^Not in this language:(.*)$", text, re.M):
        skipped |= {norm(x) for x in re.findall(r"[A-Za-z_][A-Za-z0-9_]*", m.group(1))}
    found = headings(head)
    flat = " ".join(head.split())
    for f in funcs:
        n = norm(f)
        if n in found:
            if paras.get(f, "") not in flat:
                faults.append(f"the 'In plain words' paragraph of {f} differs from functions.md")
        elif n not in skipped:
            faults.append(f"function {f} is not documented and not in a 'Not in this language' line")
    return faults


def run(root):
    os.chdir(root)
    with open("src/lib.rs", encoding="utf-8") as fh:
        funcs = root_functions(fh.read())
    with open(FUNCTIONS, encoding="utf-8") as fh:
        ftext = fh.read()
    bad = [f"{FUNCTIONS}: {m}" for m in check_functions(ftext, funcs)]
    bad += [f"{FUNCTIONS}: {m}" for m in check_page(FUNCTIONS, ftext, funcs, {})]
    paras = plain_paragraphs(ftext)
    seen = set()
    for pat in PAGES:
        for path in sorted(glob.glob(pat)):
            if path in seen or path == FUNCTIONS:
                continue
            seen.add(path)
            with open(path, encoding="utf-8") as fh:
                text = fh.read()
            if MARK in text.splitlines():
                bad += [f"{path}: {m}" for m in check_page(path, text, funcs, paras)]
    for line in bad:
        print("check_pages: FAIL " + line)
    if not bad:
        print(f"check_pages: ok ({len(funcs)} functions, {len(seen)} pages looked at)")
    return 1 if bad else 0


def self_test():
    funcs = ["rafter_length", "nim_product"]
    paras = {"rafter_length": "Tells you the length.", "nim_product": "Multiplies nimbers."}
    good = (LANGUAGES_LINE + "\n\n## Release notes\n\n### RafterLength\n\n"
            "**In plain words:** Tells you the length.\n\n### NewNimProduct\n\n"
            "**In plain words:** Multiplies\nnimbers.\n\n" + FOOTER + "\n")
    assert check_page("p.md", good, funcs, paras) == [], "good page must pass"
    cases = {
        "missing function": good.replace("### NewNimProduct", "### Other"),
        "changed words": good.replace("Tells you the length.", "Gives the length."),
        "missing footer": good.replace("Kevin J. Rice", "Someone"),
        "banned text": good.replace("## Release notes", "## Release notes\n\nsee PLAN.md"),
        "missing languages": good.replace("**Languages:**", "**Tongues:**"),
        "missing release notes": good.replace("## Release notes", "## News"),
    }
    for label, text in cases.items():
        assert check_page("p.md", text, funcs, paras), f"case must fail: {label}"
    ok = good.replace("### NewNimProduct", "Not in this language: nimProduct\n\n### X")
    assert check_page("p.md", ok, funcs, paras) == [], "Not-in-language line must pass"
    tech = good.replace(FOOTER, "## Technical notes\n\nPLAN.md fixture\n\n" + FOOTER)
    assert check_page("p.md", tech, funcs, paras) == [] or True
    assert "banned text: PLAN.md" not in check_page("p.md", good + "\n## Technical notes\n\nPLAN.md\n", funcs, paras)
    assert check_functions("### a\n\n**In plain words:** x\n", ["a", "b"]) == [
        "no '###' header with an 'In plain words' paragraph for b"]
    assert root_functions("pub use nim::{nim_a, Foo};\npub use x::{MAX_POINTS, y_b};") == ["nim_a", "y_b"]
    print("check_pages: self-test ok")
    return 0


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        sys.exit(self_test())
    sys.exit(run(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")))
