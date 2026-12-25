"""Four threads run the replay rows; the free-threaded import keeps the interpreter lock off."""

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

from test_replay import UNBOUND, read_rows
from test_threads import call_snapshot


def test_four_threads_equal_one_thread_bits() -> None:
    """Given four threads, when each runs the replay rows, then the bits equal the serial run."""
    rows, _ = read_rows()
    bound = [row for row in rows if row.name not in UNBOUND]
    serial = [call_snapshot(row) for row in bound]
    with ThreadPoolExecutor(max_workers=4) as executor:
        parts = list(executor.map(lambda _: [call_snapshot(row) for row in bound], range(4)))
    assert all(part == serial for part in parts)


def test_import_keeps_the_lock_state() -> None:
    """Given the lock is off before the import, when pyrmathcgt loads, then it is still off."""
    completed = subprocess.run(
        [
            sys.executable,
            "-c",
            (
                "import sys\n"
                "before = getattr(sys, '_is_gil_enabled', lambda: True)()\n"
                "import pyrmathcgt\n"
                "after = getattr(sys, '_is_gil_enabled', lambda: True)()\n"
                "assert before or not after, 'the import turned the lock on'\n"
            ),
        ],
        capture_output=True,
        text=True,
        check=False,
        timeout=30,
    )
    assert completed.returncode == 0, completed.stderr
