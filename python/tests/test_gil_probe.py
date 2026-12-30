"""The compiled module says gil_used = false: the import must not turn the lock on."""

import json
import subprocess
import sys
import sysconfig
from pathlib import Path

from gil_probe import compare

PROBE = Path(__file__).resolve().parent / "gil_probe.py"
FREE_THREADED = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))


def test_import_keeps_the_lock_state() -> None:
    """Given a fresh process, when the package is imported, then the lock state is the same."""
    done = subprocess.run(
        [sys.executable, "-I", str(PROBE)], capture_output=True, text=True, check=True
    )
    state = json.loads(done.stdout.strip().splitlines()[-1])
    assert compare(state["before"], state["after"], FREE_THREADED) == []
    if FREE_THREADED:
        assert state == {"before": False, "after": False}


def test_compare_finds_a_wrong_pair() -> None:
    """Given a wrong pair, when it is compared, then each fault is named."""
    assert compare(False, True, False)
    assert compare(True, True, True)
    assert compare(False, False, True) == []
    assert compare(True, True, False) == []
