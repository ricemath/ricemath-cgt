# Exact numbers use integer fractions, not rounded decimals. cited/cited-begin
# name sources (cited-end closes a block); exact-ok names limits; exact-ok-begin
# names constant-table formulas or generators (exact-ok-end closes the block).
"""Check Rust decimal literals without rounding their decimal values."""

from __future__ import annotations

import re
import sys
from pathlib import Path

_IGNORED = re.compile(
    r'//[^\n]*|/\*|(?:br|cr|r)(?P<hashes>\#*)"[\s\S]*?"(?P=hashes)'
    r'|(?:b|c)?"(?:\\[\s\S]|[^"\\])*"'
    r"|b?'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|[^\n])|[^'\\\n])'"
)
_BLOCK = re.compile(r"/\*|\*/")
_TEST = re.compile(r"(?m)^[ \t]*#\[cfg\(test\)\][ \t]*\r?$")
_NUMBER = re.compile(
    r"0[xob][0-9a-fA-F_]+(?:[iu](?:8|16|32|64|128|size))?"
    r"|[0-9][0-9_]*(?:\.[0-9][0-9_]*|\.(?![.\w]))?"
    r"(?:[eE][+-]?[0-9][0-9_]*)?(?:f32|f64|[iu](?:8|16|32|64|128|size))?"
)
_IDENTIFIER = re.compile(r"[A-Za-z_]\w*")
_TUPLE = re.compile(r"[0-9][0-9_]*")
_RANGE = re.compile(r"\.\.=?")
_MARK = re.compile(r"^(cited|exact-ok)(-begin)?:\s*(.*)$")


def block_end(text: str, start: int) -> int:
    """Find the end of a nested Rust block comment."""
    depth = 1
    for match in _BLOCK.finditer(text, start + 2):
        depth += 1 if match.group() == "/*" else -1
        if depth == 0:
            return match.end()
    return len(text)


def mask_noncode(text: str) -> tuple[str, dict[int, str]]:
    """Blank comments and quoted literals while preserving lines and offsets."""
    pieces: list[str] = []
    comments: dict[int, str] = {}
    position = 0
    while match := _IGNORED.search(text, position):
        pieces.append(text[position : match.start()])
        end = block_end(text, match.start()) if match.group() == "/*" else match.end()
        if match.group().startswith("//"):
            line = text.count("\n", 0, match.start()) + 1
            comments[line] = match.group()[2:].strip()
        pieces.append(re.sub(r"[^\n]", " ", text[match.start() : end]))
        position = end
    pieces.append(text[position:])
    code = "".join(pieces)
    cutoff = _TEST.search(code)
    if cutoff:
        code = code[: cutoff.start()]
    return code, comments


def marked_lines(
    comments: dict[int, str], line_count: int, path: str
) -> tuple[set[int], list[str]]:
    """Validate mark reasons and collect permitted lines before the test section."""
    permitted: set[int] = set()
    errors: list[str] = []
    active: set[str] = set()
    for line in range(1, line_count + 1):
        comment = comments.get(line, "")
        mark = _MARK.fullmatch(comment)
        if comment in {"cited-end", "exact-ok-end"}:
            active.discard(comment.removesuffix("-end"))
        if mark and not mark.group(3).strip():
            errors.append(f"{path}:{line}: mark {mark.group(1)} needs text after the colon")
        elif mark:
            permitted.add(line)
            if mark.group(2):
                active.add(mark.group(1))
        if active:
            permitted.add(line)
    return permitted, errors


def decimal_literals(code: str) -> list[tuple[int, str]]:
    """Tokenize numeric literals, distinguishing tuple indices and integer syntax."""
    literals: list[tuple[int, str]] = []
    position = 0
    previous = ""
    line = 1
    while position < len(code):
        character = code[position]
        if character.isspace():
            line += character == "\n"
            position += 1
            continue
        pattern = _TUPLE if previous == "." and character.isdigit() else _NUMBER
        match = (
            _IDENTIFIER.match(code, position)
            or pattern.match(code, position)
            or _RANGE.match(code, position)
        )
        token = match.group() if match else character
        if character.isdigit() and previous != "." and is_decimal(token):
            literals.append((line, token))
        previous = token
        position += len(token)
    return literals


def is_decimal(token: str) -> bool:
    """Recognize decimal float syntax rather than integers or nondecimal bases."""
    if token.startswith(("0x", "0o", "0b")) or re.search(r"[iu](?:8|16|32|64|128|size)$", token):
        return False
    return "." in token or "e" in token.lower() or token.endswith(("f32", "f64"))


def is_exact(literal: str) -> bool:
    """Test a decimal rational for a power-of-two denominator using integer arithmetic."""
    value = re.sub(r"f(?:32|64)$", "", literal).replace("_", "").lower()
    mantissa, separator, exponent = value.partition("e")
    whole, point, fraction = mantissa.partition(".")
    numerator = int(whole + fraction)
    decimal_places = len(fraction) if point else 0
    power = decimal_places - (int(exponent) if separator else 0)
    # Only factors of five in a decimal denominator can prevent a dyadic value.
    while power > 0 and numerator and numerator % 5 == 0:
        numerator //= 5
        power -= 1
    return numerator == 0 or power <= 0


def check_text(text: str, path: str) -> list[str]:
    """Return diagnostics for unmarked inexact decimal literals in Rust text."""
    code, comments = mask_noncode(text)
    permitted, errors = marked_lines(comments, len(code.splitlines()), path)
    for line, literal in decimal_literals(code):
        if line not in permitted and not is_exact(literal):
            errors.append(f"{path}:{line}: literal {literal} is not exact; use a fraction or mark")
    return errors


def self_test() -> None:
    """Check every required passing and failing form with in-memory Rust snippets."""
    passing = (
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7; 0xFF; 0b1; 0o7; 1_000;",
        "0usize; 0_isize; 7u128; 4i64; 0xFF_u8; 0b1usize; 0o7isize;",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8;",
        '"0.1"; // 0.1\n/* 0.1 /* 0.1 */ 0.1 */ r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "#[cfg(test)]\n0.3",
        "fn f<'a>(x: &'a f64) {}",
        "'x'; '\\''; '\\u{31}'; b'1'; 0.5",
        'br##"0.1 " 0.3"##; b"0.1"; c"0.1";',
        "1..=2; 1.; 1.evil(); 0.000; 125e-3; 1.0_f64; 0.5f32",
        '/* #[cfg(test)] */\n"#[cfg(test)]"; 0.5',
    )
    failing = (
        "0.3333333333333333",
        "0.1_f64",
        "0.1f32",
        "1e-7",
        "2.5e-3",
        "3.1_41",
        "1_000.1",
        "1.1e0",
        "0.1; // cited:",
        "0.1; // exact-ok:",
        "// cited-begin:",
        "// cited-begin: source\n0.1\n// cited-end\n0.1",
        "0.1; // note: cited: x",
        "// exact-ok-begin:",
        "// exact-ok-begin: formula\n0.1\n// exact-ok-end\n0.1",
        "fn f<'a>(x: &'a f64) { let y = 0.1; }",
        'r##"ignored 0.3"##; 0.1',
        '"ignored 0.3"; 0.1',
        "/* outer /* nested */ end */ 0.1",
        "// #[cfg(test)]\n0.1",
        "1..0.1",
        "1..=0.1",
        "1.0..0.1",
    )
    for snippet in passing:
        assert not check_text(snippet, "case.rs"), snippet
    for snippet in failing:
        assert check_text(snippet, "case.rs"), snippet
    expected = "case.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    assert check_text("\n0.3333333333333333", "case.rs") == [expected]
    print("check_exact_numbers self-test: ok")


def check_scope(scope: Path) -> list[str]:
    """Check every file named by the scope, reporting missing paths as errors."""
    errors: list[str] = []
    for name in scope.read_text(encoding="utf-8").splitlines():
        if not name.strip():
            continue
        path = Path(name)
        if not path.is_file():
            errors.append(f"{name}: scope path is not a file")
        else:
            errors.extend(check_text(path.read_text(encoding="utf-8"), name))
    return errors


def main() -> int:
    """Run the in-memory tests or check the repository-relative scope."""
    if sys.argv[1:] == ["--self-test"]:
        self_test()
        return 0
    if sys.argv[1:]:
        print("usage: check_exact_numbers.py [--self-test]", file=sys.stderr)
        return 1
    try:
        errors = check_scope(Path("tools/exact_scope.txt"))
    except (OSError, UnicodeError) as error:
        print(f"check_exact_numbers: {error}", file=sys.stderr)
        return 1
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
