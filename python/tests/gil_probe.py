"""Read the state of the interpreter lock before and after the import of the package.

Run it as a script (python3 gil_probe.py) to print one JSON line. A test calls states() in a fresh
process.
"""

import importlib
import json
import sys


def gil_enabled() -> bool:
    """Return True when the interpreter lock is on (older Python versions always have it)."""
    probe = getattr(sys, "_is_gil_enabled", None)
    return True if probe is None else bool(probe())


def compare(*, before: bool, after: bool, free_threaded: bool) -> list[str]:
    """Return the faults of a pair of lock states for this kind of Python."""
    out = []
    if before != after:
        out.append(f"the import changed the lock: {before} then {after}")
    if free_threaded and (before or after):
        out.append("a free-threaded Python has the lock on")
    return out


def states() -> dict[str, bool]:
    """Read the state, import the package, read the state again."""
    before = gil_enabled()
    importlib.import_module("pyrmathcgt")

    return {"before": before, "after": gil_enabled()}


if __name__ == "__main__":
    print(json.dumps(states()))
