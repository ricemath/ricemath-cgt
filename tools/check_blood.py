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
        "blood/workspace.blood": 'Workspace { members: ["cgt", "check"], toolchain: "0.0.25" }',
        "blood/cgt/package.blood": (
            f'Package {{ name: "ricemath_cgt", version: "{version}", caps: [] }}'
        ),
        "blood/check/package.blood": 'Package { name: "check" entry: "check.main" '
        'deps: [Dep { name: "ricemath_cgt" }] caps: [.Env, .Fs, .Stdio] }',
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


def main() -> None:
    """Run the requested gate check without reading any stored execution output."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=Path.cwd())
    action = parser.add_mutually_exclusive_group()
    action.add_argument("--test-count", type=int)
    action.add_argument("--prepare", action="store_true")
    action.add_argument("--mutate", type=Path)
    args = parser.parse_args()
    try:
        if args.test_count is not None:
            counters(sys.stdin.read(), args.test_count)
        elif args.prepare:
            prepare(args.root)
        elif args.mutate:
            mutate(args.mutate)
        else:
            print(native(args.root))
    except (ValueError, OSError) as error:
        sys.exit(f"Blood: ERROR: {error}")


if __name__ == "__main__":
    main()
