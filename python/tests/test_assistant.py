"""Assistant descriptions cover the API, examples, searches and installed package data."""

import importlib.resources
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def test_assistant_resource_matches_documentation() -> None:
    """Given an installed package, its assistant resource equals the documented catalogue."""
    resource = importlib.resources.files("pyrmathcgt").joinpath("assistant.json")
    assert resource.read_bytes() == (ROOT / "docs/assistant/functions.json").read_bytes()
