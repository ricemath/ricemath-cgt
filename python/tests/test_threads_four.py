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
    code = (
        "import sys\n"
        "check = getattr(sys, '_is_gil_enabled', None)\n"
        "before = check() if check else None\n"
        "import pyrmathcgt\n"
        "assert before is not False or not check(), 'the import turned the lock on'\n"
    )
    result = subprocess.run([sys.executable, "-c", code], capture_output=True, text=True, check=False)
    assert result.returncode == 0, result.stderr
