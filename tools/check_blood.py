"""Enforce the native Blood package boundary and fresh test counters (standard library only)."""

import argparse
import re
import shutil
import sys
import tomllib
from pathlib import Path

MATH = [
    "exp",
    "exp2",
    "expm1",
    "ln",
    "log1p",
    "log2",
    "log10",
    "pow",
    "sin",
    "cos",
    "sin_cos",
    "tan",
    "asin",
    "acos",
    "atan",
    "atan2",
    "sinh",
    "cosh",
    "tanh",
    "cbrt",
    "hypot",
    "erf",
    "erfc",
]
TOKEN = re.compile(r'"(?:\\.|[^"\\])*"|[A-Za-z_]\w*|[^\s]')


def uncomment(text: str) -> str:
    """Remove line and nested block comments, preserving strings and token boundaries."""
    out, pos = [], 0
    while pos < len(text):
        if text.startswith("//", pos):
            end = text.find("\n", pos)
            pos = len(text) if end < 0 else end
            out.append(" ")
        elif text.startswith("/*", pos):
            depth = 1
            pos += 2
            while pos < len(text) and depth:
                if text.startswith("/*", pos):
                    depth += 1
                    pos += 2
                elif text.startswith("*/", pos):
                    depth -= 1
                    pos += 2
                else:
                    pos += 1
            if depth:
                msg = "unterminated block comment"
                raise ValueError(msg)
            out.append(" ")
        elif text[pos] == '"':
            match = TOKEN.match(text, pos)
            if match is None:
                msg = "unterminated string"
                raise ValueError(msg)
            out.append(match[0])
            pos = match.end()
        else:
            out.append(text[pos])
            pos += 1
    return "".join(out)


def tokens(text: str) -> list[str]:
    """Tokens of a declaration, allowing optional separators and trailing commas."""
    return [t for t in TOKEN.findall(uncomment(text)) if t != ","]


def source_tests(root: Path) -> int:
    """Check source isolation and count declarations without comments or strings."""
    tree = root / "blood"
    count = 0
    for path in sorted(tree.rglob("*.blood")):
        if ".blood" in path.relative_to(tree).parts:
            continue
        name = path.relative_to(root).as_posix()
        code = uncomment(path.read_text())
        # Interpolation expressions are executable even when surrounded by a string.
        expressions = re.findall(r"\$\{([^}]*)\}", code)
        code = re.sub(r'"(?:\\.|[^"\\])*"', '""', code)
        code += "\n" + uncomment("\n".join(expressions))
        if re.search(r"\b(extern|ffi)\b", code):
            msg = f"{name}: foreign linkage is forbidden"
            raise ValueError(msg)
        if path.is_relative_to(tree / "cgt"):
            if re.search(r"\b(" + "|".join(MATH) + r")\s*\(", code):
                msg = f"{name}: prohibited standard math call"
                raise ValueError(msg)
            if not path.name.endswith("_tests.blood") and re.search(r"\bstd\s*\.\s*sys\s*\.", code):
                msg = f"{name}: non-test std.sys access"
                raise ValueError(msg)
        count += len(re.findall(r'^\s*test\s+""', code, re.MULTILINE))
    return count


def native(root: Path) -> int:
    """Check every source and manifest; return the positive number of declared tests."""
    tree = root / "blood"
    version = tomllib.loads((root / "Cargo.toml").read_text())["package"]["version"]
    declarations = {
        "blood/workspace.blood": (
            'Workspace { members: ["cgt", "check", "example", "bench"], toolchain: "0.0.25" }'
        ),
        "blood/cgt/package.blood": (
            f'Package {{ name: "ricemath_cgt", version: "{version}", caps: [] }}'
        ),
        "blood/check/package.blood": 'Package { name: "check" entry: "check.main" '
        'deps: [Dep { name: "ricemath_cgt" }] caps: [.Env, .Fs, .Stdio] }',
        "blood/bench/package.blood": (
            'Package { name: "bench" deps: [Dep { name: "ricemath_cgt" }] caps: [] }'
        ),
        "blood/example/package.blood": 'Package { name: "example" entry: "example.main" '
        'deps: [Dep { name: "ricemath_cgt" }] caps: [.Stdio] }',
    }
    for name, expected in declarations.items():
        path = root / name
        if not path.is_file() or tokens(path.read_text()) != tokens(expected):
            msg = f"{name}: expected {expected}"
            raise ValueError(msg)
    count = source_tests(root)
    if count == 0:
        msg = "blood/: no declared tests"
        raise ValueError(msg)
    ignored = (root / ".gitignore").read_text().splitlines()
    if not {"blood/.blood/", "blood/*/.blood/"}.issubset(ignored):
        msg = ".gitignore: Blood stores must be ignored"
        raise ValueError(msg)
    bugs = tree / "COMPILER-BUGS.md"
    text = bugs.read_text()
    outline = (
        "Reproducer",
        "Commands",
        "Versions",
        "Expected output",
        "Actual output",
        "Workaround",
        "Notes",
    )
    if (
        not text.startswith("# Blood compiler faults")
        or "<!-- user-page -->" in text
        or len(text.partition("\n\n")[2].split("\n\n", 1)[0].splitlines()) < 2
        or any(part not in text for part in outline)
    ):
        msg = "blood/COMPILER-BUGS.md: missing purpose or fault outline"
        raise ValueError(msg)
    return count


def counters(text: str, count: int) -> None:
    """Require one complete summary of this execution, with no cached replacement."""
    if count <= 0:
        msg = "blood test: declared test count must be positive"
        raise ValueError(msg)
    for key in ("picked", "executed", "passed", "failed", "skipped", "refused", "cached"):
        found = re.findall(rf"\b{key}=([^\s,]+)", text)
        if key == "cached" and not found:
            continue
        want = count if key in {"picked", "executed", "passed"} else 0
        if len(found) != 1 or not found[0].isdigit() or int(found[0]) != want:
            msg = f"blood test: {key} must be {want}, got {found}"
            raise ValueError(msg)


def prepare(root: Path) -> None:
    """Recreate the transient work area without a compiler store."""
    target = root / "target/blood"
    if target.exists():
        shutil.rmtree(target)
    target.mkdir(parents=True)
    shutil.copytree(root / "blood", target / "work", ignore=shutil.ignore_patterns(".blood"))


def mutate(table: Path) -> None:
    """Make three independent single-line faults from the fresh comparison table."""
    lines = table.read_text().splitlines(keepends=True)
    index = next((i for i, line in enumerate(lines) if line.split("\t", 1)[0] != "error"), None)
    if index is None:
        msg = f"{table}: no comparison row"
        raise ValueError(msg)
    fields = lines[index].rstrip("\n").split("\t")
    if len(fields) != 3 or not fields[2].isdigit():
        msg = f"{table}: first comparison must have an integer result"
        raise ValueError(msg)
    (table.parent / "removed.tsv").write_text("".join(lines[:index] + lines[index + 1 :]))
    (table.parent / "duplicate.tsv").write_text(
        "".join([*lines[:index], lines[index], *lines[index:]])
    )
    fields[2] = str(int(fields[2]) ^ 1)
    lines[index] = "\t".join(fields) + "\n"
    (table.parent / "bit.tsv").write_text("".join(lines))


def words(text: str) -> set[str]:
    """Return the identifiers of a text."""
    return set(re.findall(r"[A-Za-z_][A-Za-z0-9_]*", text))


def missing_names(root: Path) -> list[str]:
    """Return the public names of src/ that are in neither blood/cgt/ nor the page line."""
    rust = set()
    for path in sorted((root / "src").glob("*.rs")):
        found = re.findall(
            r"^\s*pub (?:const )?fn ([a-z][a-z0-9_]*)", path.read_text(), re.MULTILINE
        )
        rust |= set(found)
    blood, ported = set(), []
    for path in sorted((root / "blood/cgt").glob("*.blood")):
        text = path.read_text()
        ported += re.findall(r"^// Not ported: ([A-Za-z_][A-Za-z0-9_.]*)", text, re.MULTILINE)
        if not path.name.endswith("_tests.blood"):
            blood |= set(
                re.findall(
                    r"^pub fn (?:[A-Za-z_]\w*\.)?([a-z][a-z0-9_]*)\(", uncomment(text), re.MULTILINE
                )
            )
    page = (root / "blood/README.md").read_text()
    line = set()
    for found in re.findall(r"^Not in this language:(.*)$", page, re.MULTILINE):
        line |= words(found)
    lost = sorted(rust - blood - line)
    lost += sorted(
        f"{name} (Not ported, but not on the page line)"
        for name in ported
        if name.split(".")[-1] not in line
    )
    return lost


def script_faults(path: Path) -> list[str]:
    """Return the linkage words that a gate step must not hold."""
    text = path.read_text()
    bad = (
        r"\b(?:gcc|clang|cc|ld|ar)\b|(?<![-\w])-l\w|LIBRARY_PATH|libricemath|capi"
        r"|\.a\b|\.so\b"
    )
    return sorted(
        {
            m.group(0)
            for line in text.splitlines()
            if not line.lstrip().startswith("#")
            for m in re.finditer(bad, line)
        }
    )


def require_names(root: Path) -> None:
    """Fail and name each public name of src/ that is in neither place."""
    lost = missing_names(root)
    if lost:
        msg = "public names of src/ in neither blood/cgt/ nor the line 'Not in this language:': "
        raise ValueError(msg + ", ".join(lost))


def require_unlinked(path: Path) -> None:
    """Fail when a gate step holds a linker word."""
    bad = script_faults(path)
    if bad:
        msg = f"{path}: the Blood step links a library: {', '.join(bad)}"
        raise ValueError(msg)


def block_after(text: str, marker: str) -> str:
    """Return the first fenced block after a marker line."""
    match = re.search(re.escape(marker) + r"\n```[a-z]*\n(.*?)\n```", text, re.DOTALL)
    if match is None:
        msg = f"blood/README.md: no block after {marker}"
        raise ValueError(msg)
    return match[1]


def example(root: Path, actual: Path) -> None:
    """Require that the page shows the example code and its output."""
    page = (root / "blood/README.md").read_text()
    code = (root / "blood/example/example.blood").read_text().rstrip("\n")
    if block_after(page, "<!-- code of blood/example/example.blood -->") != code:
        msg = "blood/README.md: the code of the example differs from blood/example/example.blood"
        raise ValueError(msg)
    shown = block_after(page, "<!-- expected output of blood/example/example.blood -->")
    if shown.strip() != actual.read_text().strip() or not shown.strip():
        msg = "blood/README.md: the output of the example differs from the page"
        raise ValueError(msg)


def main() -> None:
    """Run the requested gate check without reading any stored execution output."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=Path.cwd())
    action = parser.add_mutually_exclusive_group()
    action.add_argument("--test-count", type=int)
    action.add_argument("--prepare", action="store_true")
    action.add_argument("--mutate", type=Path)
    action.add_argument("--names", action="store_true")
    action.add_argument("--example", type=Path)
    action.add_argument("--script", type=Path)
    args = parser.parse_args()
    try:
        if args.test_count is not None:
            counters(sys.stdin.read(), args.test_count)
        elif args.prepare:
            prepare(args.root)
        elif args.names:
            require_names(args.root)
        elif args.example:
            example(args.root, args.example)
        elif args.script:
            require_unlinked(args.script)
        elif args.mutate:
            mutate(args.mutate)
        else:
            print(native(args.root))
    except (ValueError, OSError) as error:
        sys.exit(f"Blood: ERROR: {error}")


if __name__ == "__main__":
    main()
