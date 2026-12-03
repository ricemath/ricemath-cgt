"""Compare concurrent calls with serial results using exact native output slots."""

from concurrent.futures import ThreadPoolExecutor
from time import monotonic

import ricemath_cgt as cgt
from test_replay import TABLE, UNBOUND, Row, arguments, read_rows, result_slots


def call_snapshot(row: Row) -> tuple:
    """Capture every output bit or the error class, status and core field name."""
    function, _, layout = TABLE[row.name]
    args = arguments(row)
    try:
        result = function(*args)
    except cgt.CgtError as error:
        return type(error), error.status, error.name
    return result_slots(layout, result, args)


def test_threads_equal_serial_bits() -> None:
    """Given eight threads, when every call runs four times, then serial bits agree."""
    started = monotonic()
    rows, _ = read_rows()
    bound = [row for row in rows if row.name not in UNBOUND]
    assert {row.name for row in bound} == TABLE.keys()
    serial = [call_snapshot(row) for row in bound]
    # The C library has no state; each call makes its own detail struct.
    # ctypes releases the interpreter lock during CDLL calls.
    with ThreadPoolExecutor(max_workers=8) as executor:
        concurrent = list(executor.map(call_snapshot, bound * 4))
    assert concurrent == serial * 4
    assert monotonic() - started < 20
