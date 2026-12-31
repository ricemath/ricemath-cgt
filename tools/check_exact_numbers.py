# Exact numbers use integer fractions, not rounded decimals; cited marks sources,
# exact-ok marks limits, and exact-ok-begin marks constant tables with formulas.
"""Check Rust decimal literals without rounding their decimal values."""

from __future__ import annotations

import sys


def check_text(text: str, path: str) -> list[str]:
    """Return diagnostics for unmarked inexact decimal literals in Rust text."""
    return []


def self_test() -> None:
    """Exercise the required failing form before implementing the checker."""
    expected = "case.rs:1: literal 0.3333333333333333 is not exact; use a fraction or mark"
    if check_text("0.3333333333333333", "case.rs") != [expected]:
        message = "the rounded decimal must fail with its location and literal"
        raise AssertionError(message)
    print("check_exact_numbers self-test: ok")


if __name__ == "__main__":
    self_test()
