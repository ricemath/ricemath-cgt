"""Check the user pages: docs/pages/functions.md and every page with the user-page line.

Use: tools/check_pages.py [--self-test]. Standard library only. Exit 0 when all pages pass.
"""
import os
import re
import sys
from pathlib import Path

MARK = "<!-- user-page -->"
BASE = "https://github.com/ricemath/ricemath-cgt/blob/main/"
_LANGS = [
    ("Rust", BASE + "README.md"), ("Go", BASE + "go/README.md"),
    ("Python", BASE + "python/README.md"),
    ("JavaScript and TypeScript", BASE + "wasm/js/README.md"),
    ("C", BASE + "docs/c-api.md"), ("R", BASE + "r/README.md"),
    ("Perl", BASE + "docs/perl.md"), ("Java", BASE + "java/README.md"),
    ("Ada", BASE + "docs/ada.md"),
    ("Kotlin", BASE + "kotlin/README.md"),
    ("Fortran", BASE + "fortran/README.md"),
    ("MATLAB and Octave", BASE + "docs/matlab.md"),
    ("C# and .NET", BASE + "csharp/README.md"),
    ("Excel", BASE + "docs/excel.md"),
    ("PHP", BASE + "php/README.md"),
    ("Swift", BASE + "swift/README.md"),
    ("Visual Basic", BASE + "vb/README.md"),
    ("COBOL", BASE + "cobol/README.md"),
    ("Blood", BASE + "blood/README.md"),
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
         "java/README.md", "csharp/README.md", "r/README.md", "fortran/README.md",
         "cobol/README.md", "kotlin/README.md", "php/README.md", "swift/README.md",
         "vb/README.md", "blood/README.md",
         "docs/*.md", "docs/pages/*.md"]
FUNCTIONS = "docs/pages/functions.md"
# Pages that must name every function of functions.md (a section or a 'Not in this language' line).
# The other pages must name the functions that src/lib.rs re-exports.
# Add a page here when it is done.
STRICT = {"csharp/README.md"}
PREP = "<!-- package: in preparation -->"
EXEMPT = {"docs/pages/functions.md", "docs/pages/under-construction.md"}
REGISTRY_ABSENCE = re.compile(
    r"\bnot\s+(?:yet\s+)?(?:on|in)\s+(?:NuGet|Maven\s+Central|npm|CPAN|PyPI|crates\.io)\b"
    r"|\bnot\s+in\s+(?:a|any)\s+(?:package\s+)?registry\b"
    r"|\b(?:package|crate|library|binding|add-in|XLL)\b[^.\n]{0,80}"
    r"\b(?:is|are)\s+not\s+published\b",
    re.IGNORECASE,
)


def norm(name: str) -> str:
    """Return the name without case and without underscores."""
    return name.replace("_", "").lower()


def root_functions(lib_text: str) -> list[str]:
    """Return the function names that src/lib.rs re-exports."""
    names = []
    for block in re.findall(r"^pub use [^;]*;", lib_text, re.MULTILINE):
        for n in re.findall(r"\b([a-z][a-z0-9_]*)\b", block.split("::", 1)[-1]):
            names.extend([n] if n not in ("pub", "use", "crate") else [])
    return sorted(set(names))


def doc_functions(text: str) -> list[str]:
    """Return the function names of the '###' headers of functions.md (plain names only)."""
    return sorted({m.group(1) for m in re.finditer(r"^### ([a-z][a-z0-9_]*)\s*$", text,
                                                  re.MULTILINE)})


def plain_paragraphs(text: str) -> dict[str, str]:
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


def headings(text: str) -> set[str]:
    """Return the normalised names that occur in the headers."""
    found = set()
    for line in text.splitlines():
        if line.startswith("#"):
            for ident in re.findall(r"[A-Za-z_][A-Za-z0-9_]*", line):
                n = norm(ident)
                found.add(n)
                if n.startswith("new"):
                    found.add(n[3:])
    return found


def check_functions(text: str, funcs: list[str]) -> list[str]:
    """Check that each function has a header and a paragraph."""
    paras = plain_paragraphs(text)
    faults = []
    for f in funcs:
        if f not in paras:
            faults.append(f"no '###' header with an 'In plain words' paragraph for {f}")
        elif not paras[f]:
            faults.append(f"empty 'In plain words' paragraph for {f}")
    return faults


def check_page(name: str, text: str, funcs: list[str], paras: dict[str, str]) -> list[str]:
    """Check one user page and return the faults."""
    faults = []
    if any(REGISTRY_ABSENCE.search(line) for line in text.splitlines()
           if not line.lstrip().startswith("|")):
        faults.append(f"{name}: install text states that a package is absent from a registry")
    if LANGUAGES_LINE not in text:
        faults.append("the Languages line is missing or changed")
    if FOOTER not in text:
        faults.append("the footer text is missing or changed")
    if name not in EXEMPT and "## Release notes" not in text:
        faults.append("'## Release notes' is missing")
    head = text.partition("\n## Technical notes")[0]
    faults.extend(f"banned text: {b}" for b in BANNED if b in head)
    if name in EXEMPT or PREP in text.splitlines():
        return faults
    return faults + check_page_functions(head, text, funcs, paras)


def check_page_functions(head: str, text: str, funcs: list[str],
                         paras: dict[str, str]) -> list[str]:
    """Check the function sections of a page."""
    faults = []
    skipped = set()
    for m in re.finditer(r"^Not in this language:(.*)$", text, re.MULTILINE):
        skipped |= {norm(x) for x in re.findall(r"[A-Za-z_][A-Za-z0-9_]*", m.group(1))}
    found = headings(head)
    flat = " ".join(head.split())
    for f in funcs:
        n = norm(f)
        if n in found:
            if paras.get(f, "") not in flat:
                faults.append(f"the 'In plain words' paragraph of {f} differs from functions.md")
        elif n not in skipped:
            faults.append(f"function {f} is not documented and not in a 'Not in this language'"
                          " line")
    return faults


def run(root: Path) -> int:
    """Check all pages under root and return the exit code."""
    os.chdir(root)
    ftext = Path(FUNCTIONS).read_text(encoding="utf-8")
    funcs = root_functions(Path("src/lib.rs").read_text(encoding="utf-8"))
    strict_funcs = sorted(set(funcs) | set(doc_functions(ftext)))
    bad = [f"{FUNCTIONS}: {m}" for m in check_functions(ftext, funcs)]
    bad += [f"{FUNCTIONS}: {m}" for m in check_page(FUNCTIONS, ftext, funcs, {})]
    paras = plain_paragraphs(ftext)
    seen = set()
    for pat in PAGES:
        for path in sorted(str(q) for q in Path().glob(pat)):
            if path in seen or path == FUNCTIONS:
                continue
            seen.add(path)
            text = Path(path).read_text(encoding="utf-8")
            if MARK in text.splitlines():
                bad += [f"{path}: {m}" for m in check_page(path, text,
                                                   strict_funcs if path in STRICT else funcs,
                                                   paras)]
    for line in bad:
        print("check_pages: FAIL " + line)
    if not bad:
        print(f"check_pages: ok ({len(funcs)} functions, {len(seen)} pages looked at)")
    return 1 if bad else 0


def self_test() -> int:
    """Run the built-in cases."""
    funcs = ["rafter_length", "nim_product"]
    paras = {"rafter_length": "Tells you the length.", "nim_product": "Multiplies nimbers."}
    good = (LANGUAGES_LINE + "\n\n## Release notes\n\n### RafterLength\n\n"
            "**In plain words:** Tells you the length.\n\n### NewNimProduct\n\n"
            "**In plain words:** Multiplies\nnimbers.\n\n" + FOOTER + "\n")
    assert check_page("p.md", good, funcs, paras) == [], "good page must pass"
    registry_absence = check_page(
        "vb/README.md", "The package is not on NuGet yet.", funcs, paras)
    assert any("vb/README.md" in fault for fault in registry_absence), (
        "registry absence must fail and name the page")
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
    tech = good + "\n## Technical notes\n\nPLAN.md\n"
    assert "banned text: PLAN.md" not in check_page("p.md", tech, funcs, paras)
    assert check_functions("### a\n\n**In plain words:** x\n", ["a", "b"]) == [
        "no '###' header with an 'In plain words' paragraph for b"]
    lib = "pub use nim::{nim_a, Foo};\npub use x::{MAX_POINTS, y_b};"
    assert root_functions(lib) == ["nim_a", "y_b"]
    assert doc_functions("### a_b\n\n### Thermograph.mast\n### Dyadic::new\n### c1\n") == [
        "a_b", "c1"]
    prep = good.partition("### RafterLength")[0] + PREP + "\n\n" + FOOTER + "\n"
    assert not check_page("p.md", prep, funcs, paras), "in-preparation page must pass"
    assert check_page("p.md", prep.replace(PREP, ""), funcs, paras), "page without line must fail"
    short = good.replace("### NewNimProduct", "### Other")
    assert check_page("p.md", short, [*funcs, "extra_fn"], paras), "undocumented must fail"
    print("check_pages: self-test ok")
    return 0


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        sys.exit(self_test())
    sys.exit(run(Path(__file__).resolve().parent.parent))
