"""Bibliography register: check it and write the files made from it (standard library only).

Run `python3 -I tools/bibliography.py --check` (gate) or `--write` (rewrites works.bib,
docs/pages/bibliography.md, the `# References` rustdoc part of each function, the Sources lines
of docs/pages/functions.md and the README line). The form is in docs/bibliography/README.md.
"""

import argparse
import pathlib
import re
import sys
import tomllib

ROOT = pathlib.Path(__file__).resolve().parent.parent
DEFINED = {"definition", "derived"}
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
READS = {"direct": 2, "via": 1, "none": 0}
READ_WORDS = {"direct": "read directly by an author of this library",
              "via": "taken from another source that was read",
              "none": "not read: no source text was read for it"}
FN = re.compile(r"^(\s*)pub\s+(?:const\s+)?fn\s+(\w+)")
IMPL = re.compile(r"^impl(?:<[^>]*>)?\s+(\w+)\s*\{")
MARK = ("<!-- bibliography:start -->", "<!-- bibliography:end -->")


def slug(heading: str) -> str:
    """Return the anchor of a heading (lowercase, no punctuation, spaces to hyphens)."""
    return re.sub(r"[^a-z0-9 _-]", "", heading.strip().lower()).replace(" ", "-")


def load(root: pathlib.Path) -> dict:
    """Read the register files of a tree; a missing file is empty."""
    def toml(name: str) -> dict:
        path = root / "docs/bibliography" / name
        return tomllib.loads(path.read_text(encoding="utf-8")) if path.is_file() else {}

    def lines(path: pathlib.Path) -> list[str]:
        return [x for x in path.read_text(encoding="utf-8").splitlines() if x.strip()] \
            if path.is_file() else []

    gaps = {}
    for line in lines(root / "docs/missing-citations.txt"):
        name, _, reason = line.partition("\t")
        gaps[name] = reason
    return {"works": toml("works.toml"), "funcs": toml("functions.toml"), "gaps": gaps,
            "first": {x.split("\t")[0] for x in lines(root / "docs/bibliography/first-gaps.txt")},
            "modules": lines(root / "docs/bibliography/modules.txt")}


def public_functions(root: pathlib.Path, modules: list[str]) -> dict[str, tuple[str, int]]:
    """Map each public function name (`name` or `Type::name`) to (module file, line index)."""
    found = {}
    for mod in modules:
        path = root / "src" / f"{mod}.rs"
        if not path.is_file():
            continue
        owner = None
        for i, line in enumerate(path.read_text(encoding="utf-8").splitlines()):
            if line.startswith("#[cfg(test)]"):
                break
            if line.startswith(("impl", "}")):
                m = IMPL.match(line)
                owner = m.group(1) if m else None
            m = FN.match(line)
            if m:
                name = f"{owner}::{m.group(2)}" if m.group(1) and owner else m.group(2)
                found[name] = (mod, i)
    return found


def section(root: pathlib.Path, method: str) -> str | None:
    """Return the text of the method section named by `docs/methods/<m>.md#<heading>`."""
    file, _, anchor = method.partition("#")
    path = root / file
    if not path.is_file():
        return None
    body, active = [], False
    for line in path.read_text(encoding="utf-8").splitlines():
        m = re.match(r"^(#{1,6})\s+(.*)$", line)
        if m:
            if active:
                break
            active = slug(m.group(2)) == anchor
            continue
        if active:
            body.append(line)
    return "\n".join(body) if active else None


def lookup(funcs: dict, name: str) -> dict | None:
    """Find the entry of a function; `Type::*` covers a type's plain accessors."""
    if name in funcs:
        return funcs[name]
    return funcs.get(name.split("::", maxsplit=1)[0] + "::*") if "::" in name else None


def complete(root: pathlib.Path, funcs: dict, name: str, seen: tuple = ()) -> bool:
    """Tell whether a function is complete (the kind and the refs or section decide)."""
    e = lookup(funcs, name)
    if e is None or name in seen:
        return False
    kind = e.get("kind")
    if kind == "same-as":
        return complete(root, funcs, e.get("of", ""), (*seen, name))
    text = section(root, e.get("method", ""))
    if kind in DEFINED:
        if text is None:
            return False
        return kind == "definition" or "derivation" in text.lower()
    return any(
        r.get("read") in ("direct", "via") and r.get("locator", "missing") not in ("", "missing")
        for r in e.get("refs", [])
    )


def check_coverage(root: pathlib.Path, d: dict, pub: dict) -> list[str]:
    """Check that each public function has an entry or a gap line, and that gaps are true."""
    funcs, gaps, errs = d["funcs"], d["gaps"], []
    for name, (mod, _) in sorted(pub.items()):
        if lookup(funcs, name) is None and name not in gaps:
            errs.append(
                f"{name} ({mod}): no entry in functions.toml and not in missing-citations.txt;"
                " add an entry with a method section, or a gap line with its reason",
            )
    for name in sorted(gaps):
        if name not in pub:
            errs.append(f"{name}: in missing-citations.txt but not a public function of src/")
        elif complete(root, funcs, name):
            errs.append(f"{name}: is complete; remove it from missing-citations.txt")
        if name not in d["first"]:
            errs.append(f"{name}: a gap name that first-gaps.txt lacks (the gap list only shrinks)")
    errs.extend(
        f"{name}: not complete (no direct or via ref with a locator, no definition);"
        f" add `{name}<TAB>reason` to docs/missing-citations.txt"
        for name in sorted(pub)
        if name not in gaps
        and lookup(funcs, name) is not None
        and not complete(root, funcs, name)
    )
    return errs


def check_refs(name: str, e: dict, works: dict) -> list[str]:
    """Check the refs of one entry."""
    errs = []
    for r in e.get("refs", []):
        if r.get("work") not in works:
            errs.append(f"{name}: ref names work {r.get('work')!r} that works.toml lacks")
        if r.get("read") not in READS:
            errs.append(f"{name}: read must be direct, via or none")
        if r.get("read") == "via" and r.get("via") not in works:
            errs.append(f"{name}: a via ref needs `via` = the key of the work that was read")
        if r.get("read") in ("direct", "via") and r.get("locator", "missing") in ("", "missing"):
            errs.append(f"{name}: a {r.get('read')} ref needs a locator (page, section, equation)")
    return errs


def check_entry(root: pathlib.Path, name: str, e: dict, d: dict, pub: dict) -> list[str]:
    """Check one entry of functions.toml."""
    errs = []
    kind = e.get("kind")
    if name not in pub and not name.endswith("::*"):
        errs.append(f"{name}: not a public function of src/ (remove the entry or fix the name)")
    if kind not in KINDS:
        errs.append(f"{name}: kind must be one of {sorted(KINDS)}")
    if kind == "same-as":
        if e.get("of") not in d["funcs"] or e.get("refs"):
            errs.append(f"{name}: same-as needs `of` = a function with an entry, and no refs")
    elif not e.get("method"):
        errs.append(f'{name}: needs method = "docs/methods/<module>.md#<heading>"')
    elif section(root, e["method"]) is None:
        errs.append(f"{name}: the heading of method {e['method']} is missing; write the section")
    return [*errs, *check_refs(name, e, d["works"])]


def check(root: pathlib.Path) -> list[str]:
    """Return every fault of the register; an empty list means the register is true."""
    d = load(root)
    pub = public_functions(root, d["modules"])
    errs = check_coverage(root, d, pub)
    for name, e in sorted(d["funcs"].items()):
        errs.extend(check_entry(root, name, e, d, pub))
    errs.extend(check_specs(root, d["works"], d["funcs"]))
    for path, text in outputs(root).items():
        target = root / path
        if not target.is_file() or target.read_text(encoding="utf-8") != text:
            errs.append(f"{path}: differs from `--write`; run tools/bibliography.py --write")
    return errs


def best_read(funcs: dict, key: str) -> int:
    """Return the strongest read state that the register gives to a work."""
    return max(
        (READS.get(r.get("read"), 0)
         for e in funcs.values() for r in e.get("refs", []) if r.get("work") == key),
        default=0,
    )


def check_specs(root: pathlib.Path, works: dict, funcs: dict) -> list[str]:
    """Check that a spec citation with `work:` says no more than the register."""
    errs = []
    specs = sorted((root / "spec").glob("*.yaml")) if (root / "spec").is_dir() else []
    for path in specs:
        text = path.read_text(encoding="utf-8")
        for block in re.split(r"(?m)^\s+- source:", text)[1:]:
            work = re.search(r"^\s+work:\s*(\S+)", block, re.MULTILINE)
            read = re.search(r"^\s+read:\s*(\S+)", block, re.MULTILINE)
            if work and work.group(1) not in works:
                errs.append(f"{path.name}: citation names work {work.group(1)!r}"
                            " that works.toml lacks")
            elif work and read and READS.get(read.group(1), 0) > best_read(funcs, work.group(1)):
                errs.append(f"{path.name}: read {read.group(1)} for {work.group(1)}"
                            " is more than the register says")
    return errs


def short(works: dict, key: str) -> str:
    """Return `Surname (year), title` of a work."""
    w = works.get(key, {})
    first = (w.get("authors") or ["?"])[0].split(",")[0]
    more = " and others" if len(w.get("authors", [])) > 1 else ""
    return f"{first}{more} ({w.get('year', '?')}), {w.get('title', key)}"


def reference_lines(d: dict, name: str) -> list[str]:
    """Return the `# References` rustdoc lines of a function."""
    e = lookup(d["funcs"], name)
    if e is None:
        return []
    out = ["# References", ""]
    if e.get("kind") == "same-as":
        out.append(f"- Same method as [`crate::{e['of']}`]; see its references.")
    else:
        out.append(f"- Method: `{e['method']}`.")
    out.extend(
        f"- {short(d['works'], r['work'])}; role {r.get('role', '?')};"
        f" locator {r.get('locator', 'missing')}; {READ_WORDS[r['read']]}."
        for r in e.get("refs", [])
    )
    if not e.get("refs") and e.get("kind") in DEFINED:
        out.append("- No outside source: the method section gives the definition or derivation.")
    if name in d["gaps"]:
        out.append(f"- Gap: {d['gaps'][name]}.")
    return out


def bib_text(works: dict) -> str:
    """Return the BibTeX text of the works."""
    kinds = {"book": "book", "paper": "article", "report": "techreport"}
    names = {"container": "journal", "issue": "number"}
    entries = []
    for key, w in works.items():
        fields = [f"  author = {{{' and '.join(w['authors'])}}}", f"  title = {{{w['title']}}}",
                  f"  year = {{{w['year']}}}"]
        fields.extend(
            f"  {names.get(k, k)} = {{{w[k]}}}"
            for k in ("container", "volume", "issue", "pages", "publisher", "edition", "doi", "url")
            if k in w
        )
        entries.append(f"@{kinds.get(w['kind'], 'misc')}{{{key},\n" + ",\n".join(fields) + "\n}\n")
    return "\n".join(entries)


def page_text(d: dict, done: int, total: int) -> str:
    """Return the text of docs/pages/bibliography.md."""
    works, funcs, gaps = d["works"], d["funcs"], d["gaps"]
    page = ["# Bibliography", "",
            "Generated by `tools/bibliography.py --write` from `docs/bibliography/`. Do not edit.",
            "",
            (f"{done} of {total} public functions of the listed modules have a complete source "
             "or method. A function that is not complete stays on the list until it is."), ""]
    for key, w in sorted(works.items()):
        who = f"{', '.join(w['authors'])}. *{w['title']}*. {w['year']}."
        page += [f"## {key}", "",
                 f"{who} Kind: {w['kind']}. Data checked: {w.get('checked', 'no')}.", ""]
        users = [(n, r) for n, e in sorted(funcs.items())
                 for r in e.get("refs", []) if r["work"] == key]
        if not users:
            page += ["No function names this work.", ""]
        page.extend(
            f"- `{n}` ({r.get('role', '?')}): {READ_WORDS[r['read']]}; locator "
            f"{r.get('locator', 'missing')}."
            for n, r in users
        )
        page.append("")
    page += ["## Functions that are not complete", ""]
    page += [f"- `{n}`: {gaps[n]}" for n in sorted(gaps)] or ["None."]
    return "\n".join(page) + "\n"


def doc_block(lines: list[str], idx: int) -> tuple[int, int]:
    """Return the start and end line of the doc comment above the function at `idx`."""
    j = idx - 1
    while j >= 0 and lines[j].lstrip().startswith("#["):
        j -= 1
    end = j + 1
    start = end
    while start > 0 and lines[start - 1].lstrip().startswith("///"):
        start -= 1
    return start, end


def rewrite_rustdoc(lines: list[str], idx: int, ref: list[str]) -> None:
    """Replace the `# References` part of the doc comment of the function at `idx`."""
    start, end = doc_block(lines, idx)
    ind = lines[idx][: len(lines[idx]) - len(lines[idx].lstrip())]
    for k in range(start, end):
        if lines[k].strip() == "/// # References":
            cut = k - 1 if k > start and lines[k - 1].strip() == "///" else k
            del lines[cut:end]
            end = cut
            break
    lines[end:end] = [f"{ind}///", *[f"{ind}/// {x}".rstrip() for x in ref]]


def rustdoc_files(root: pathlib.Path, d: dict, pub: dict) -> dict[str, str]:
    """Return the Rust files with the `# References` parts written."""
    by_file: dict[str, list] = {}
    for name, (mod, idx) in pub.items():
        by_file.setdefault(mod, []).append((idx, name))
    out = {}
    for mod, items in by_file.items():
        rel = f"src/{mod}.rs"
        lines = (root / rel).read_text(encoding="utf-8").split("\n")
        for idx, name in sorted(items, reverse=True):
            ref = reference_lines(d, name)
            if ref:
                rewrite_rustdoc(lines, idx, ref)
        out[rel] = "\n".join(lines)
    return out


def outputs(root: pathlib.Path) -> dict[str, str]:
    """Return every generated file as {path: text}."""
    d = load(root)
    pub = public_functions(root, d["modules"])
    done = sum(1 for n in pub if complete(root, d["funcs"], n))
    out = {
        "docs/bibliography/works.bib": bib_text(d["works"]),
        "docs/pages/bibliography.md": page_text(d, done, len(pub)),
    }
    out.update(rustdoc_files(root, d, pub))
    out.update(functions_page(root, d, pub))
    out.update(readme_file(root, done, len(pub)))
    return out


def functions_page(root: pathlib.Path, d: dict, pub: dict) -> dict[str, str]:
    """Return docs/pages/functions.md with a Sources line at the end of each function section."""
    path = root / "docs/pages/functions.md"
    if not path.is_file():
        return {}
    res: list[str] = []
    cur = None
    for line in (*path.read_text(encoding="utf-8").split("\n"), "## end"):
        m = re.match(r"^(#{2,3}) (\S+)\s*$", line)
        if m or line.startswith("## "):
            while res and not res[-1].strip():
                res.pop()
            if cur:
                res.append(f"**Sources:** {sources_text(d, cur)}")
            res.append("")
            cur = m.group(2) if m and m.group(1) == "###" and m.group(2) in pub else None
        if not line.startswith("**Sources:**"):
            res.append(line)
    return {"docs/pages/functions.md": "\n".join(res[:-1])}


def readme_file(root: pathlib.Path, done: int, total: int) -> dict[str, str]:
    """Return README.md with the one line of true counts between the marks."""
    readme = root / "README.md"
    if not readme.is_file():
        return {}
    text = readme.read_text(encoding="utf-8")
    line = (f"{MARK[0]}\nSources: {done} of {total} public functions of the checked modules "
            "name a complete source or method; the others are listed with a reason. "
            f"See the [bibliography](docs/pages/bibliography.md).\n{MARK[1]}")
    if MARK[0] in text:
        pattern = re.escape(MARK[0]) + ".*?" + re.escape(MARK[1])
        text = re.sub(pattern, lambda _: line, text, flags=re.DOTALL)
    else:
        anchor = "\n## Release notes"
        if anchor in text:
            text = text.replace(anchor, "\n" + line + "\n" + anchor, 1)
        else:
            text = text.rstrip("\n") + "\n\n" + line + "\n"
    return {"README.md": text}


def sources_text(d: dict, name: str) -> str:
    """Return the Sources line of the user page for one function."""
    e = lookup(d["funcs"], name) or {}
    parts = [f"{short(d['works'], r['work'])} ({READ_WORDS[r['read']]})" for r in e.get("refs", [])]
    if e.get("kind") == "same-as":
        parts.append(f"method of `{e['of']}`")
    state = "complete" if name not in d["gaps"] else "not complete: " + d["gaps"][name]
    lead = "; ".join(parts) + ". " if parts else ""
    return f"{lead}Status: {state}."


def main() -> int:
    """Run --check or --write."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--root", default=str(ROOT))
    a = ap.parse_args()
    if not (a.check or a.write):
        ap.error("give --check or --write")
    root = pathlib.Path(a.root)
    if a.write:
        for rel, text in outputs(root).items():
            (root / rel).parent.mkdir(parents=True, exist_ok=True)
            (root / rel).write_text(text, encoding="utf-8")
    errs = check(root)
    for e in errs:
        print(f"bibliography: {e}", file=sys.stderr)
    if errs:
        return 1
    print("bibliography: the register is true and the written files match")
    return 0


if __name__ == "__main__":
    sys.exit(main())
