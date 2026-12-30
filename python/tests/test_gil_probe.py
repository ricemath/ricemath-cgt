"""The compiled module says gil_used = false: the import must not turn the lock on."""

import multiprocessing
import sysconfig
from concurrent.futures import ProcessPoolExecutor

from gil_probe import compare, states

FREE_THREADED = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))


def test_import_keeps_the_lock_state() -> None:
    """Given a fresh process, when the package is imported, then the lock state is the same."""
    context = multiprocessing.get_context("spawn")
    with ProcessPoolExecutor(max_workers=1, mp_context=context) as pool:
        state = pool.submit(states).result()
    assert compare(**state, free_threaded=FREE_THREADED) == []
    if FREE_THREADED:
        assert state == {"before": False, "after": False}


def test_compare_finds_a_wrong_pair() -> None:
    """Given a wrong pair, when it is compared, then each fault is named."""
    assert compare(before=False, after=True, free_threaded=False)
    assert compare(before=True, after=True, free_threaded=True)
    assert compare(before=False, after=False, free_threaded=True) == []
    assert compare(before=True, after=True, free_threaded=False) == []
