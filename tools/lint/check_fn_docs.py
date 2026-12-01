"""Require public function rustdoc sections using only the Python standard library.

Run with python3 -I tools/lint/check_fn_docs.py. Scan src/**/*.rs, including public
methods and const functions. Restricted visibility is crate-internal and is skipped.
Read attached /// comments across attributes; headings inside code fences do not count.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
TOKENS = re.compile(
    r'//[^\n]*|/\*|\*/|(?:br|r)(?P<hashes>\#*)".*?"(?P=hashes)'
    r'|(?:b)?"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])\'',
    re.DOTALL,
)
FUNCTION = re.compile(
    r"\bpub\s+(?:(?:const|async|unsafe|extern)\s+)*fn\s+(\w+)",
)
REQUIRED = ("Usage", "Examples", "See also")


def code_only(source: str) -> str:
    """Mask comments and literals while preserving offsets and line numbers."""
    output = list(source)
    offset = 0
    while token := TOKENS.search(source, offset):
        end = token.end()
        if token.group() == "/*":
            depth = 1
            end = len(source)
            for marker in re.finditer(r"/\*|\*/", source[token.end():]):
                depth += 1 if marker.group() == "/*" else -1
                if depth == 0:
                    end = token.end() + marker.end()
                    break
        output[token.start():end] = re.sub(r"[^\n]", " ", source[token.start():end])
        offset = end
    return "".join(output)


def headings(source: str, code: str, start: int) -> set[str]:
    """Read attached rustdoc headings, skipping attributes and fenced examples."""
    lines = source[:start].splitlines()
    masked = code[:start].splitlines()
    docs = []
    brackets = 0
    for line, clean in zip(reversed(lines), reversed(masked), strict=True):
        text = line.strip()
        if brackets or clean.rstrip().endswith("]"):
            brackets += clean.count("]") - clean.count("[")
        elif text.startswith("///") and not text.startswith("////"):
            docs.append(text[3:].strip())
        elif text:
            break
    found = set()
    fence = ""
    for line in reversed(docs):
        marker = re.match(r"(`{3,}|~{3,})", line)
        if marker:
            run = marker.group()
            if not fence:
                fence = run
            elif run[0] == fence[0] and len(run) >= len(fence):
                fence = ""
        elif not fence:
            heading = re.fullmatch(r"#\s+(.+?)(?:\s+#+)?\s*", line)
            if heading:
                found.add(heading[1])
    return found


def returns_result(signature: str) -> bool:
    """Test the outer return type, excluding parameter and where-clause types."""
    angles = 0
    opening = -1
    for offset, char in enumerate(signature):
        if char == "<":
            angles += 1
        elif char == ">" and signature[offset - 1:offset] != "-":
            angles -= 1
        elif char == "(" and angles == 0:
            opening = offset
            break
    if opening < 0:
        return False
    depth = 0
    for offset, char in enumerate(signature[opening:], start=opening):
        if char == "(":
            depth += 1
        elif char == ")":
            depth -= 1
            if depth == 0:
                return bool(re.match(
                    r"\s*->\s*(?:(?:\w+)?::)*Result\b",
                    signature[offset + 1:],
                ))
    return False


def check_source(path: pathlib.Path, source: str) -> list[str]:
    """Report missing sections with file, declaration line and function name."""
    code = code_only(source)
    errors = []
    for function in FUNCTION.finditer(code):
        signature = code[function.end():]
        required = (*REQUIRED, "Errors") if returns_result(signature) else REQUIRED
        found = headings(source, code, function.start())
        missing = [f"# {section}" for section in required if section not in found]
        if missing:
            line = source.count("\n", 0, function.start()) + 1
            errors.append(f"{path}:{line}: {function[1]}: missing {', '.join(missing)}")
    return errors


if __name__ == "__main__":
    errors = []
    for path in sorted((ROOT / "src").rglob("*.rs")):
        errors.extend(check_source(path.relative_to(ROOT), path.read_text(encoding="utf-8")))
    for error in errors:
        print(error, file=sys.stderr)
    if errors:
        sys.exit(1)
    print("check_fn_docs: all public functions have the required rustdoc sections")
