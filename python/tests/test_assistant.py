"""Assistant descriptions cover the API, examples, searches and installed package data."""

import copy
import importlib.resources
import inspect
import json
import runpy
from operator import itemgetter
from pathlib import Path
from types import ModuleType

import pyrmathcgt
import pytest

ROOT = Path(__file__).resolve().parents[2]


def test_assistant_resource_matches_documentation() -> None:
    """Given an installed package, its assistant resource equals the documented catalogue."""
    resource = importlib.resources.files("pyrmathcgt").joinpath("assistant.json")
    assert resource.read_bytes() == (ROOT / "docs/assistant/functions.json").read_bytes()


CHECKER = runpy.run_path(str(ROOT / "tools/check_assistant.py"))
DATA = json.loads((ROOT / "docs/assistant/functions.json").read_text(encoding="utf-8"))
QUESTIONS = [
    line.split("\t")
    for line in (ROOT / "docs/assistant/questions.tsv").read_text(encoding="utf-8").splitlines()
]
FUNCTIONS = CHECKER["public"](pyrmathcgt)


def test_missing_public_function_is_named() -> None:
    """Given a missing public entry, checking fails and names the missing function."""
    lost = copy.deepcopy(DATA)
    first = lost["functions"].pop(0)["function"]
    assert f"{first}: no entry" in CHECKER["check"](lost, QUESTIONS, FUNCTIONS)


@pytest.mark.parametrize(("question", "function"), QUESTIONS)
def test_question_finds_function_in_first_three(question: str, function: str) -> None:
    """Given each plain question, searching finds its function in the first three results."""
    assert function in CHECKER["search"](DATA["functions"], question)[:3]


@pytest.mark.parametrize("entry", DATA["functions"], ids=itemgetter("function"))
def test_example_matches_stored_result(entry: dict) -> None:
    """Given each example, running it returns all stored fields and preserves input data."""
    before = copy.deepcopy(entry)
    result = CHECKER["run"](FUNCTIONS[entry["function"]], entry)
    assert CHECKER["same"](result, entry["example"]["result"])
    assert entry == before


def test_wrong_example_and_empty_search_fail() -> None:
    """Given a false result or an unanswerable question, the checker reports each fault."""
    wrong = copy.deepcopy(DATA)
    first = wrong["functions"][0]["function"]
    wrong["functions"][0]["example"]["result"] = "wrong"
    faults = "\n".join(CHECKER["check"](wrong, [["zzz", first]], FUNCTIONS))
    assert f"{first}: the example" in faults
    assert "question 'zzz'" in faults
    assert "questions, not 20 to 50" in faults


def test_public_discovery_includes_builtins_and_excludes_forms() -> None:
    """Given builtin exports, discovery includes their base and excludes typed forms and classes."""
    package = ModuleType("sample")
    vars(package).update({"value": len, "value_exact": len, "_private": len, "Record": dict})
    assert CHECKER["public"](package) == {"value": len}
    assert set(FUNCTIONS) == {
        name
        for name in pyrmathcgt.__all__
        if inspect.isfunction(getattr(pyrmathcgt, name))
        or inspect.isbuiltin(getattr(pyrmathcgt, name))
    }


def test_buffer_result_is_checked() -> None:
    """Given a corrupt stored buffer with the right return value, the checker rejects it."""
    wrong = copy.deepcopy(DATA)
    entry = next(e for e in wrong["functions"] if e["function"] == "subtraction_grundy")
    entry["example"]["result"]["out"][0] = -1
    assert any(
        fault.startswith("subtraction_grundy: the example")
        for fault in CHECKER["check"](wrong, QUESTIONS, FUNCTIONS)
    )
