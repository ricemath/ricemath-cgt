"""Replay native fixture rows through the Python package with exact ABI slot bits."""

import os
import re
import struct
from dataclasses import dataclass, replace
from pathlib import Path

import pytest
import ricemath_cgt as cgt
from test_part2 import test_error_detail as check_error_detail

# Function, raw integer argument positions (None means every position), output layout.
# All remaining arguments travel as numeric f64 slots in the native replay stream.
TABLE = {
    "blue_red_string_value": (cgt.blue_red_string_value, (), "dyadic"),
    "green_tree_value": (cgt.green_tree_value, (), "integer"),
    "green_graph_value": (cgt.green_graph_value, (), "integer"),
    "nim_product": (cgt.nim_product, None, "integer"),
    "nim_square": (cgt.nim_square, None, "integer"),
    "nim_power": (cgt.nim_power, None, "integer"),
    "nim_inverse": (cgt.nim_inverse, None, "integer"),
    "nim_sqrt": (cgt.nim_sqrt, None, "integer"),
    "nim_trace": (cgt.nim_trace, None, "integer"),
    "nim_order": (cgt.nim_order, None, "integer"),
    "nim_discrete_log": (cgt.nim_discrete_log, None, "integer"),
    "nim_is_primitive": (cgt.nim_is_primitive, None, "number"),
    "nim_product_128": (cgt.nim_product_128, None, "wide"),
    "nim_square_128": (cgt.nim_square_128, None, "wide"),
    "nim_power_128": (cgt.nim_power_128, None, "wide"),
    "nim_inverse_128": (cgt.nim_inverse_128, None, "wide"),
    "nim_winning_move": (cgt.nim_winning_move, None, "move"),
    "misere_nim_is_p_position": (cgt.misere_nim_is_p_position, None, "number"),
    "moore_nim_is_p_position": (cgt.moore_nim_is_p_position, "tail", "number"),
    "staircase_nim_winning_move": (cgt.staircase_nim_winning_move, None, "move"),
    "lasker_nim_grundy": (cgt.lasker_nim_grundy, None, "integer"),
    "lasker_nim_is_p_position": (cgt.lasker_nim_is_p_position, None, "number"),
    "octal_grundy": (cgt.octal_grundy, (), "buffer"),
    "octal_period": (cgt.octal_period, (), "period_buffer"),
    "hex_grundy": (cgt.hex_grundy, (), "buffer"),
    "subtraction_grundy": (cgt.subtraction_grundy, (), "buffer"),
    "subtraction_period": (cgt.subtraction_period, (), "period"),
    "birthday": (cgt.birthday, (0,), "integer"),
    "simplest_between": (cgt.simplest_between, (1, 4), "dyadic"),
    "sign_expansion": (cgt.sign_expansion, (0,), "signs"),
    "from_sign_expansion": (cgt.from_sign_expansion, (), "dyadic"),
    "canonical_options": (cgt.canonical_options, (0,), "options"),
    "thermograph_of_number": (cgt.thermograph_of_number, (0,), "graph"),
    "wythoff_pair": (cgt.wythoff_pair, None, "pair"),
    "is_wythoff_p_position": (cgt.is_wythoff_p_position, None, "number"),
    "wythoff_winning_move": (cgt.wythoff_winning_move, None, "optional_pair"),
}
# General game thermographs await the public constructor described in PLAN.md.
UNBOUND = {"thermograph": 30}
MASK = (1 << 64) - 1


@dataclass(frozen=True)
class Row:
    """One native call, retaining integer slots without floating-point conversion."""

    number: int
    name: str
    case: str
    args: tuple[int, ...]
    result: tuple[int, ...]
    status: int
    field: str


def decode_line(line: str) -> Row:
    """Decode the eight fields of an R line for replay and subsequent thread tests."""
    kind, number, name, case, args, result, status, field = line.split("\t")
    assert kind == "R", line
    assert re.fullmatch(r"0|[1-9][0-9]*", number), number
    decoded = []
    for text in (args, result):
        assert re.fullmatch(r"-|[0-9a-f]{16}(?:,[0-9a-f]{16})*", text), text
        decoded.append(() if text == "-" else tuple(int(slot, 16) for slot in text.split(",")))
    decoded_args, decoded_result = decoded
    return Row(int(number), name, case, decoded_args, decoded_result, int(status), field)


def read_rows() -> tuple[list[Row], int]:
    """Read the configured native stream; missing configuration is a failure."""
    filename = os.environ.get("RICEMATH_CGT_RESULTS")
    assert filename, "RICEMATH_CGT_RESULTS must name the native fixture_results.tsv"
    *lines, end = Path(filename).read_text(encoding="utf-8").splitlines()
    assert re.fullmatch(r"END [0-9]+", end), end
    return [decode_line(line) for line in lines], int(end[4:])


def number(bits: int) -> int:
    """Read a small numeric f64 slot, checking that it is an integer."""
    value = struct.unpack("<d", struct.pack("<Q", bits))[0]
    assert value.is_integer(), value
    return int(value)


def numeric_bits(value: int) -> int:
    """Encode a small integer as the exact bits of a numeric f64 slot."""
    return struct.unpack("<Q", struct.pack("<d", value))[0]


def dyadic(values: list[int]) -> cgt.Dyadic:
    """Decode a signed numerator and numeric exponent."""
    numerator, exponent = values
    return cgt.Dyadic(numerator - (1 << 64) if numerator >> 63 else numerator, exponent)


def arguments(row: Row) -> tuple:
    """Adapt stream slots to the package's scalar, list and output-buffer arguments."""
    _, positions, _ = TABLE[row.name]
    values = (
        [
            bits if positions is None or i in positions else number(bits)
            for i, bits in enumerate(row.args)
        ]
        if positions != "tail"
        else [number(row.args[0]), *row.args[1:]]
    )
    name = row.name
    if name.endswith("_128"):
        return tuple(lo | hi << 64 for lo, hi in zip(values[::2], values[1::2], strict=True))
    return adapted_arguments(name, values)


def adapted_arguments(name: str, values: list[int]) -> tuple:
    """Group decoded scalar values into the package parameter layout."""
    if name in {"birthday", "canonical_options", "thermograph_of_number"}:
        return (dyadic(values),)
    if name == "simplest_between":
        return tuple(dyadic(values[i + 1 : i + 3]) if values[i] else None for i in (0, 3))
    if name == "sign_expansion":
        return dyadic(values[:2]), [0] * values[2]
    if name in {"octal_grundy", "octal_period", "hex_grundy", "subtraction_grundy"}:
        source = values[1:] if name == "subtraction_grundy" else "".join(map(chr, values[1:]))
        return source, [0] * values[0]
    if name in {
        "blue_red_string_value",
        "green_tree_value",
        "green_graph_value",
        "nim_winning_move",
        "misere_nim_is_p_position",
        "staircase_nim_winning_move",
        "lasker_nim_is_p_position",
        "subtraction_period",
        "from_sign_expansion",
    }:
        return (values,)
    return (values[1:], values[0]) if name == "moore_nim_is_p_position" else tuple(values)


def result_slots(layout: str, result: object, args: tuple) -> tuple[int, ...]:
    """Serialize all successful output fields using the native ABI layout."""
    if layout == "integer":
        assert isinstance(result, int)
        return (result & MASK,)
    if layout == "number":
        assert isinstance(result, int)
        return (numeric_bits(int(result)),)
    if layout == "wide":
        assert isinstance(result, int)
        return result & MASK, result >> 64
    if layout == "dyadic":
        assert isinstance(result, cgt.Dyadic)
        return result.num & MASK, numeric_bits(result.exp)
    if layout in {"move", "optional_pair"}:
        assert result is None or isinstance(result, tuple)
        a, b = result or (0, 0)
        return numeric_bits(int(result is not None)), numeric_bits(a) if layout == "move" else a, b
    return structured_slots(layout, result, args)


def structured_slots(layout: str, result: object, args: tuple) -> tuple[int, ...]:
    """Encode optional outputs, buffers, and thermograph walls."""
    if layout == "pair":
        assert isinstance(result, tuple)
        return tuple(result)
    if layout in {"period", "period_buffer"}:
        assert result is None or isinstance(result, tuple)
        start, period = result or (0, 0)
        prefix = (numeric_bits(start), numeric_bits(period))
        if layout == "period":
            return prefix
        return (numeric_bits(int(result is not None)), *prefix, *map(numeric_bits, args[-1]))
    if layout in {"buffer", "signs"}:
        assert isinstance(result, int) or result is None
        values = args[-1][:result] if layout == "signs" else args[-1]
        return tuple(map(numeric_bits, values))
    if layout == "options":
        assert isinstance(result, tuple)
        left, right = result
        return (
            numeric_bits(int(left is not None)),
            numeric_bits(int(right is not None)),
            *result_slots("dyadic", left or cgt.Dyadic(0, 0), ()),
            *result_slots("dyadic", right or cgt.Dyadic(0, 0), ()),
        )
    assert layout == "graph", layout
    assert isinstance(result, tuple)
    mast, temperature, left, right = result
    return (
        *result_slots("dyadic", mast, ()),
        *result_slots("dyadic", temperature, ()),
        numeric_bits(len(left)),
        numeric_bits(len(right)),
        *(
            slot
            for wall in (left, right)
            for point in wall
            for d in point
            for slot in result_slots("dyadic", d, ())
        ),
    )


def compare_call(row: Row) -> str | None:
    """Compare one call; return a diagnostic suitable for replay or thread tests."""
    function, _, layout = TABLE[row.name]
    if not callable(function):
        return f"{row.name} {row.case}: package function is missing"
    actual, status, field = (), 0, "-"
    try:
        args = arguments(row)
        result = function(*args)
        actual = result_slots(layout, result, args)
    except cgt.CgtError as error:
        status, field = error.status, error.name or "-"
    if (status, field, actual) == (row.status, row.field, row.result):
        return None
    return (
        f"{row.name} {row.case}: status {status}/{row.status}, field {field}/{row.field}, "
        f"bits {actual}/{row.result}"
    )


def test_fixture_rows_replay() -> None:
    """Given the native stream, when replayed, then all statuses, fields and bits agree."""
    rows, _ = read_rows()
    differences = [
        difference for row in rows if row.name not in UNBOUND and (difference := compare_call(row))
    ]
    assert not differences, f"{len(differences)} differences:\n" + "\n".join(differences[:10])

    success = next(
        row for row in rows if row.status == 0 and row.result and callable(TABLE[row.name][0])
    )
    failure = next(row for row in rows if row.status != 0 and callable(TABLE[row.name][0]))
    changed = (success.result[0] ^ 1, *success.result[1:])
    assert compare_call(success) is None
    assert compare_call(failure) is None
    assert compare_call(replace(success, result=changed)) is not None
    assert compare_call(replace(failure, status=0)) is not None
    assert compare_call(replace(failure, field=failure.field + "_changed")) is not None

    # The split C arguments must retain the core field and its first argument position.
    check_error_detail(("nim_inverse_128", (0,), 257, "a", "the nimber 0 has no inverse", 0))


def test_every_function_covered(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given the stream, when decoded, then every function is mapped and END counts R rows."""
    rows, count = read_rows()
    assert len(rows) == count
    names = {row.name for row in rows}
    assert names == TABLE.keys() | UNBOUND.keys()
    assert {name: sum(row.name == name for row in rows) for name in UNBOUND} == UNBOUND
    assert all(callable(entry[0]) for entry in TABLE.values()), "missing Python package function"
    numbers = {row.number: row.name for row in rows}
    assert len(numbers) == len(names)
    assert set(numbers) == set(range(len(names)))
    assert all(numbers[row.number] == row.name for row in rows)

    monkeypatch.delenv("RICEMATH_CGT_RESULTS", raising=False)
    with pytest.raises(AssertionError, match="RICEMATH_CGT_RESULTS"):
        read_rows()


FRESH = Path(__file__).resolve().parents[2] / "tests/sverif/generated/fresh_points.tsv"
# Fresh rows whose arguments and outputs are plain integers; other rows (dyadic text,
# strings, edge lists) have a separate text form and are replayed by the Rust/Go tests.
FRESH_INTEGER_FUNCTIONS = frozenset(
    {
        "nim_product",
        "nim_square",
        "nim_power",
        "nim_inverse",
        "nim_sqrt",
        "nim_trace",
        "nim_order",
        "wythoff_pair",
        "is_wythoff_p_position",
        "wythoff_winning_move",
        "nim_winning_move",
    }
)


def fresh_rows() -> list[tuple[str, tuple, str]]:
    """Parse the generated fresh oracle rows (none is in exact.tsv)."""
    rows = []
    for line in FRESH.read_text().splitlines():
        if line.startswith("#"):
            continue
        fn, args, oracle, _ = line.split("\t")
        if fn not in FRESH_INTEGER_FUNCTIONS:
            continue
        if fn == "nim_winning_move":
            parsed: tuple = ([int(x) for x in args.split(",")],)
        else:
            parsed = tuple(int(x) for x in args.split(";"))
        rows.append((fn, parsed, oracle))
    return rows


def fresh_text(fn: str, args: tuple) -> str:
    """Run one binding function and print the result in the oracle text format."""
    try:
        value = getattr(cgt, fn)(*args)
    except cgt.NoValueError:
        return "error:NoValue"
    if isinstance(value, bool):
        return str(value).lower()
    if value is None:
        return "none"
    if isinstance(value, tuple):
        return ";".join(str(x) for x in value)
    return str(value)


def test_fresh_oracle_points_agree_exactly() -> None:
    """Given fresh oracle rows absent from exact.tsv, when replayed, then every output is equal."""
    rows = fresh_rows()
    assert len(rows) >= 60
    assert {r[0] for r in rows} >= {"nim_product", "wythoff_pair", "nim_winning_move"}
    bad = [(fn, a, o, fresh_text(fn, a)) for fn, a, o in rows if fresh_text(fn, a) != o]
    assert not bad


def test_corrupted_fresh_expectation_is_rejected() -> None:
    """Given a temporary corrupted expectation, when compared, then the replay rejects it."""
    fn, args, oracle = next(r for r in fresh_rows() if r[0] == "nim_product")
    assert fresh_text(fn, args) == oracle
    assert fresh_text(fn, args) != str(int(oracle) ^ 1)
