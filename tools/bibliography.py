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
    text = re.sub(r"[^a-z0-9 _-]", "", heading.strip().lower())
    return text.replace(" ", "-")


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
            if line.startswith("impl") or line.startswith("}"):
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


def complete(root: pathlib.Path, funcs: dict, name: str, seen=()) -> bool:
    """A function is complete when its kind and its refs or section say so (the code decides)."""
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
    return any(r.get("read") in ("direct", "via") and r.get("locator", "missing") not in ("", "missing")
               for r in e.get("refs", []))


def check(root: pathlib.Path) -> list[str]:
    """Return every fault of the register; an empty list means the register is true."""
    d = load(root)
    works, funcs, gaps = d["works"], d["funcs"], d["gaps"]
    errs = []
    pub = public_functions(root, d["modules"])
    for name, (mod, _) in sorted(pub.items()):
        if lookup(funcs, name) is None and name not in gaps:
            errs.append(f"{name} ({mod}): no entry in functions.toml and not in missing-citations.txt;"
                        f" add an entry with a method section, or a gap line with its reason")
    for name, e in sorted(funcs.items()):
        if name not in pub and not name.endswith("::*"):
            errs.append(f"{name}: not a public function of src/ (remove the entry or fix the name)")
        if e.get("kind") not in KINDS:
            errs.append(f"{name}: kind must be one of {sorted(KINDS)}")
        if e.get("kind") == "same-as" and (e.get("of") not in funcs or e.get("refs")):
            errs.append(f"{name}: same-as needs `of` = a function with an entry, and no refs")
        if e.get("kind") != "same-as" and e.get("method") and section(root, e["method"]) is None:
            errs.append(f"{name}: the heading of method {e['method']} is missing; write the section")
        if e.get("kind") != "same-as" and not e.get("method"):
            errs.append(f'{name}: needs method = "docs/methods/<module>.md#<heading>"')
        for r in e.get("refs", []):
            if r.get("work") not in works:
                errs.append(f"{name}: ref names work {r.get('work')!r} that works.toml lacks")
            if r.get("read") not in READS:
                errs.append(f"{name}: read must be direct, via or none")
            if r.get("read") == "via" and r.get("via") not in works:
                errs.append(f"{name}: a via ref needs `via` = the key of the work that was read")
            if r.get("read") in ("direct", "via") and r.get("locator", "missing") in ("", "missing"):
                errs.append(f"{name}: a {r.get('read')} ref needs a locator (page, section or equation)")
    for name in sorted(gaps):
        if name not in pub:
            errs.append(f"{name}: in missing-citations.txt but not a public function of src/")
        elif complete(root, funcs, name):
            errs.append(f"{name}: is complete; remove it from missing-citations.txt")
        if name not in d["first"]:
            errs.append(f"{name}: a gap name that first-gaps.txt lacks (the gap list may only shrink)")
    for name in sorted(pub):
        if name not in gaps and lookup(funcs, name) is not None and not complete(root, funcs, name):
            errs.append(f"{name}: not complete (no direct or via ref with a locator, no definition);"
                        f" add `{name}<TAB>reason` to docs/missing-citations.txt")
    errs.extend(check_specs(root, works, funcs))
    errs.extend(f"{path}: differs from `--write`; run python3 -I tools/bibliography.py --write"
                for path, text in outputs(root).items()
                if ((root / path).is_file() and (root / path).read_text(encoding="utf-8") != text)
                or not (root / path).is_file())
    return errs


def best_read(funcs: dict, key: str) -> int:
    """The strongest read state that the register gives to a work."""
    return max([READS.get(r.get("read"), 0) for e in funcs.values() for r in e.get("refs", [])
                if r.get("work") == key], default=0)


def check_specs(root: pathlib.Path, works: dict, funcs: dict) -> list[str]:
    """A spec citation with `work:` may not say more than the register says."""
    errs = []
    for path in sorted((root / "spec").glob("*.yaml")) if (root / "spec").is_dir() else []:
        text = path.read_text(encoding="utf-8")
        for block in re.split(r"(?m)^\s+- source:", text)[1:]:
            work = re.search(r"^\s+work:\s*(\S+)", block, re.MULTILINE)
            read = re.search(r"^\s+read:\s*(\S+)", block, re.MULTILINE)
            if work and work.group(1) not in works:
                errs.append(f"{path.name}: citation names work {work.group(1)!r} that works.toml lacks")
            elif work and read and READS.get(read.group(1), 0) > best_read(funcs, work.group(1)):
                errs.append(f"{path.name}: read {read.group(1)} for {work.group(1)} is more than the register says")
    return errs


def short(works: dict, key: str) -> str:
    """Return `Surname (year), title` of a work."""
    w = works.get(key, {})
    first = (w.get("authors") or ["?"])[0].split(",")[0]
    more = " and others" if len(w.get("authors", [])) > 1 else ""
    return f"{first}{more} ({w.get('year', '?')}), {w.get('title', key)}"


def status_text(root, funcs, gaps, name) -> str:
    """One plain sentence about the state of a function."""
    if name in gaps:
        return f"incomplete: {gaps[name]}"
    return "complete"


def reference_lines(root, d, name) -> list[str]:
    """The `# References` rustdoc lines of a function."""
    e = lookup(d["funcs"], name)
    if e is None:
        return []
    out = ["# References", ""]
    if e.get("kind") == "same-as":
        out.append(f"- Same method as [`{e['of']}`]; see its references.")
    else:
        out.append(f"- Method: `{e['method']}`.")
    for r in e.get("refs", []):
        loc = r.get("locator", "missing")
        out.append(f"- {short(d['works'], r['work'])}; role {r.get('role', '?')}; locator {loc}; "
                   f"{READ_WORDS[r['read']]}.")
    if not e.get("refs") and e.get("kind") in DEFINED:
        out.append("- No outside source: the method section gives the definition or derivation.")
    if name in d["gaps"]:
        out.append(f"- Gap: {d['gaps'][name]}.")
    return out


def outputs(root: pathlib.Path) -> dict[str, str]:
    """Return every generated file as {path: text}."""
    d = load(root)
    works, funcs, gaps = d["works"], d["funcs"], d["gaps"]
    pub = public_functions(root, d["modules"])
    out = {}
    bib = []
    for key, w in works.items():
        kind = {"book": "book", "paper": "article", "report": "techreport"}.get(w["kind"], "misc")
        fields = [f"  author = {{{' and '.join(w['authors'])}}}", f"  title = {{{w['title']}}}",
                  f"  year = {{{w['year']}}}"]
        for k in ("container", "volume", "issue", "pages", "publisher", "edition", "doi", "url"):
            if k in w:
                fields.append(f"  {'journal' if k == 'container' else 'number' if k == 'issue' else k}"
                              f" = {{{w[k]}}}")
        bib.append(f"@{kind}{{{key},\n" + ",\n".join(fields) + "\n}\n")
    out["docs/bibliography/works.bib"] = "\n".join(bib)
    total = len(pub)
    done = sum(1 for n in pub if complete(root, funcs, n))
    page = ["# Bibliography", "",
            "Generated by `tools/bibliography.py --write` from `docs/bibliography/`. Do not edit.", "",
            f"{done} of {total} public functions of the listed modules have a complete source or "
            "method. A function that is not complete stays on the list until it is.", ""]
    for key, w in sorted(works.items()):
        page += [f"## {key}", "", f"{', '.join(w['authors'])}. *{w['title']}*. {w['year']}. "
                 f"Kind: {w['kind']}. Data checked: {w.get('checked', 'no')}.", ""]
        users = [(n, r) for n, e in sorted(funcs.items()) for r in e.get("refs", []) if r["work"] == key]
        if not users:
            page += ["No function names this work.", ""]
        for n, r in users:
            page.append(f"- `{n}` ({r.get('role', '?')}): {READ_WORDS[r['read']]}; locator "
                        f"{r.get('locator', 'missing')}.")
        page.append("")
    page += ["## Functions that are not complete", ""]
    page += [f"- `{n}`: {gaps[n]}" for n in sorted(gaps)] or ["None."]
    out["docs/pages/bibliography.md"] = "\n".join(page) + "\n"
    # rustdoc
    by_file: dict[str, list] = {}
    for name, (mod, idx) in pub.items():
        by_file.setdefault(mod, []).append((idx, name))
    for mod, items in by_file.items():
        rel = f"src/{mod}.rs"
        lines = (root / rel).read_text(encoding="utf-8").split("\n")
        for idx, name in sorted(items, reverse=True):
            ref = reference_lines(root, d, name)
            if not ref:
                continue
            j = idx - 1
            while j >= 0 and lines[j].lstrip().startswith("#["):
                j -= 1
            end = j + 1
            start = end
            while start > 0 and lines[start - 1].lstrip().startswith("///"):
                start -= 1
            ind = re.match(r"\s*", lines[idx]).group()
            for k in range(start, end):
                if lines[k].strip() == "/// # References":
                    cut = k - 1 if k > start and lines[k - 1].strip() == "///" else k
                    del lines[cut:end]
                    end = cut
                    break
            lines[end:end] = [f"{ind}///", *[f"{ind}/// {x}".rstrip() for x in ref]]
        out[rel] = "\n".join(lines)
    out.update(page_files(root, d, pub, done, total))
    return out


def page_files(root, d, pub, done, total) -> dict[str, str]:
    """The Sources lines of functions.md and the README line."""
    out = {}
    path = root / "docs/pages/functions.md"
    if path.is_file():
        lines, res, i = path.read_text(encoding="utf-8").split("\n"), [], 0
        cur = None
        for line in lines:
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
        if cur:
            while res and not res[-1].strip():
                res.pop()
            res += [f"**Sources:** {sources_text(d, cur)}", ""]
        out["docs/pages/functions.md"] = "\n".join(res)
    readme = root / "README.md"
    if readme.is_file():
        text = readme.read_text(encoding="utf-8")
        line = (f"{MARK[0]}\nSources: {done} of {total} public functions of the checked modules "
                f"name a complete source or method; the others are listed with a reason. "
                f"See the [bibliography](docs/pages/bibliography.md).\n{MARK[1]}")
        if MARK[0] in text:
            text = re.sub(re.escape(MARK[0]) + ".*?" + re.escape(MARK[1]), lambda _: line, text,
                          flags=re.DOTALL)
        else:
            text = text.rstrip("\n") + "\n\n" + line + "\n"
        out["README.md"] = text
    return out


def sources_text(d, name) -> str:
    """The Sources line of the user page."""
    e = lookup(d["funcs"], name)
    parts = [short(d["works"], r["work"]) + f" ({READ_WORDS[r['read']]})" for r in (e or {}).get("refs", [])]
    state = "complete" if name not in d["gaps"] else "not complete: " + d["gaps"][name]
    return "; ".join(parts + ([f"method of `{e['of']}`"] if e and e.get("kind") == "same-as" else [])) \
        + (". " if parts or (e and e.get("kind") == "same-as") else "") + f"Status: {state}."


def main() -> int:
    """Run --check or --write."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--root", default=str(ROOT))
    a = ap.parse_args()
    root = pathlib.Path(a.root)
    if a.write:
        for rel, text in outputs(root).items():
            (root / rel).parent.mkdir(parents=True, exist_ok=True)
            (root / rel).write_text(text, encoding="utf-8")
    errs = check(root) if a.check or a.write else []
    for e in errs:
        print(f"bibliography: {e}", file=sys.stderr)
    if not (a.check or a.write):
        ap.error("give --check or --write")
    if errs:
        return 1
    print("bibliography: the register is true and the written files match")
    return 0


if __name__ == "__main__":
    sys.exit(main())
