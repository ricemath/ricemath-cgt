"""Keep the Python number types aligned with the exact-only form inventory."""

import csv
from pathlib import Path

import pyrmathcgt as cgt

ROOT = Path(__file__).resolve().parents[2]
FORMS = ("f64", "f32", "uncertain", "ratio", "integer")


def test_number_forms_inventory_keeps_exact_only_api() -> None:
    """Every listed form is unavailable and the page explains the exact-only API."""
    with (ROOT / "docs/number-forms.tsv").open(encoding="utf-8", newline="") as source:
        rows = list(csv.DictReader(source, delimiter="\t"))
    assert rows, "the number-form inventory must not be empty"
    names = [row["function"] for row in rows]
    assert len(names) == len(set(names)), "duplicate functions in the number-form inventory"
    for row in rows:
        for form in FORMS:
            assert row[form] == "-", (
                f"{row['function']}: {form} now needs Python coverage and documentation"
            )
        assert row["reason"].strip(), row["function"]
        if row["function"] != "thermograph":
            assert callable(getattr(cgt, row["function"])), row["function"]
    page = (ROOT / "python/README.md").read_text(encoding="utf-8")
    section = page.split("## Number types\n", 1)[1].split("\n## ", 1)[0]
    assert "All functions in the number-form list" in section
    for form in ("`float`", "`numpy.float32`", "`fractions.Fraction`", "`_ratio`", "`_i64`"):
        assert form in section, form
    assert "Not in this language: thermograph." in page
    assert not any(name.endswith(("_f32", "_ratio", "_i64")) for name in cgt.__all__)


def test_integer_above_float_precision_stays_exact() -> None:
    """An integer above binary64 precision passes through the integer API unchanged."""
    value = 2**53 + 1
    result = cgt.nim_product(value, 1)
    assert type(result) is int
    assert result == value
