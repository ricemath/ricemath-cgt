"""Given valid inputs, bindings return core results; invalid inputs retain C details."""

import pytest
import ricemath_cgt as cgt


D = cgt.Dyadic
# Expected hex integers come from one direct run of the Rust core functions.
# There are no float outputs here; f32 outputs would use struct.pack("<f", v).
VALUES = [
    ("nim_winning_move", ([1, 2, 4],), (0x2, 0x3)),
    ("misere_nim_is_p_position", ([1, 2, 4],), False),
    ("staircase_nim_winning_move", ([1, 2, 4],), (0x2, 0x3)),
    ("lasker_nim_is_p_position", ([1, 2, 4],), True),
    ("moore_nim_is_p_position", ([1, 2, 4], 2), False),
    ("nim_winning_move", ([],), None),
    ("misere_nim_is_p_position", ([],), False),
    ("staircase_nim_winning_move", ([],), None),
    ("lasker_nim_is_p_position", ([],), True),
    ("moore_nim_is_p_position", ([], 2), True),
    ("lasker_nim_grundy", (3,), 0x4),
    ("lasker_nim_grundy", (0xFFFFFFFFFFFFFFFF,), 0xFFFFFFFFFFFFFFFF),
    ("octal_grundy", ("0.77", [0] * 8), (None, [0x0, 0x1, 0x2, 0x3, 0x1, 0x4, 0x3, 0x2])),
    ("hex_grundy", ("0.77", [0] * 8), (None, [0x0, 0x1, 0x2, 0x3, 0x1, 0x4, 0x3, 0x2])),
    ("octal_grundy", ("0.3", [0] * 8), (None, [0x0, 0x1, 0x0, 0x1, 0x0, 0x1, 0x0, 0x1])),
    ("hex_grundy", ("0.3", [0] * 8), (None, [0x0, 0x1, 0x0, 0x1, 0x0, 0x1, 0x0, 0x1])),
    ("octal_period", ("0.77", [0] * 8), (None, [0x0, 0x1, 0x2, 0x3, 0x1, 0x4, 0x3, 0x2])),
    (
        "octal_period",
        ("0.77", [0] * 400),
        (
            (0x47, 0xC),
            list(
                bytes.fromhex(
                    "00010203010403020104020604010207010403020104060704010208050407020108060704010203"
                    "01040702010802070401020801040702010402070401020801040702010806070401020801040702"
                    "01080207040102080104070201080207040102080104070201080207040102080104070201080207"
                    "04010208010407020108020704010208010407020108020704010208010407020108020704010208"
                    "01040702010802070401020801040702010802070401020801040702010802070401020801040702"
                    "01080207040102080104070201080207040102080104070201080207040102080104070201080207"
                    "04010208010407020108020704010208010407020108020704010208010407020108020704010208"
                    "01040702010802070401020801040702010802070401020801040702010802070401020801040702"
                    "01080207040102080104070201080207040102080104070201080207040102080104070201080207"
                    "04010208010407020108020704010208010407020108020704010208010407020108020704010208"
                )
            ),
        ),
    ),
    ("subtraction_grundy", ([1, 3], [0] * 8), (None, [0x0, 0x1, 0x0, 0x1, 0x0, 0x1, 0x0, 0x1])),
    ("subtraction_period", ([1, 3],), (0x0, 0x2)),
    ("subtraction_grundy", ([2, 5], [0] * 8), (None, [0x0, 0x0, 0x1, 0x1, 0x0, 0x2, 0x1, 0x0])),
    ("subtraction_period", ([2, 5],), (0x0, 0x7)),
    ("birthday", (D(0, 0),), 0x0),
    ("canonical_options", (D(0, 0),), (None, None)),
    ("sign_expansion", (D(0, 0), [0] * 8), (0x0, [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0])),
    (
        "thermograph_of_number",
        (D(0, 0),),
        (
            D(0x0, 0x0),
            D(0xFFFFFFFFFFFFFFFF, 0x0),
            [(D(0xFFFFFFFFFFFFFFFF, 0x0), D(0x0, 0x0))],
            [(D(0xFFFFFFFFFFFFFFFF, 0x0), D(0x0, 0x0))],
        ),
    ),
    ("birthday", (D(-39, 3),), 0x8),
    ("canonical_options", (D(-39, 3),), (D(0xFFFFFFFFFFFFFFFB, 0x0), D(0xFFFFFFFFFFFFFFED, 0x2))),
    (
        "sign_expansion",
        (D(-39, 3), [0] * 8),
        (0x8, [0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x1, 0xFF, 0xFF]),
    ),
    (
        "thermograph_of_number",
        (D(-39, 3),),
        (
            D(0xFFFFFFFFFFFFFFD9, 0x3),
            D(0xFFFFFFFFFFFFFFFF, 0x3),
            [
                (D(0xFFFFFFFFFFFFFFFF, 0x0), D(0xFFFFFFFFFFFFFFFC, 0x0)),
                (D(0xFFFFFFFFFFFFFFFF, 0x3), D(0xFFFFFFFFFFFFFFD9, 0x3)),
            ],
            [
                (D(0xFFFFFFFFFFFFFFFF, 0x0), D(0xFFFFFFFFFFFFFFFB, 0x0)),
                (D(0xFFFFFFFFFFFFFFFF, 0x2), D(0xFFFFFFFFFFFFFFFB, 0x0)),
                (D(0xFFFFFFFFFFFFFFFF, 0x3), D(0xFFFFFFFFFFFFFFD9, 0x3)),
            ],
        ),
    ),
    ("simplest_between", (None, None), D(0x0, 0x0)),
    ("simplest_between", (D(1, 1), D(1, 0)), D(0x3, 0x2)),
    ("from_sign_expansion", ([1, -1, 1],), D(0x3, 0x2)),
    ("from_sign_expansion", ([],), D(0x0, 0x0)),
    ("wythoff_pair", (0,), (0x0, 0x0)),
    ("wythoff_pair", (5,), (0x8, 0xD)),
    ("is_wythoff_p_position", (3, 5), True),
    ("is_wythoff_p_position", (3, 9), False),
    ("wythoff_winning_move", (3, 5), None),
    ("wythoff_winning_move", (3, 9), (0x3, 0x5)),
]


def _plain(value: object) -> object:
    """Normalize only container types so all scalar fields remain exact."""
    if isinstance(value, list | tuple):
        return tuple(_plain(v) for v in value)
    return value


@pytest.mark.parametrize(("name", "args", "expected"), VALUES)
def test_value_equals_core_bits(name: str, args: tuple, expected: object) -> None:
    """Given two inputs per function, when called, then every field matches the Rust bits."""
    result = getattr(cgt, name)(*args)
    if name in {
        "octal_grundy",
        "octal_period",
        "hex_grundy",
        "subtraction_grundy",
        "sign_expansion",
    }:
        result = (result, args[-1])
    assert _plain(result) == _plain(expected)


@pytest.mark.parametrize(
    ("name", "args", "status", "field", "reason", "position"),
    [
        ("moore_nim_is_p_position", ([], 0), 769, "k", "k must be at least 1", 2),
        ("octal_grundy", ("bad", []), 257, "code", "expected prefix 0.", 0),
        ("hex_grundy", ("bad", []), 257, "code", "expected hexadecimal code d0.digits", 0),
        ("subtraction_period", ([],), 257, "set", "must not be empty", 0),
        ("from_sign_expansion", ([0],), 257, "signs", "each entry must be +1 or -1", 0),
        (
            "thermograph_of_number",
            (D(1, 63),),
            257,
            "exp",
            "the denominator in lowest terms is above 2^62",
            0,
        ),
        (
            "wythoff_pair",
            (0xFFFFFFFFFFFFFFFF,),
            2,
            "",
            "the result or an intermediate value does not fit its type",
            None,
        ),
        ("sign_expansion", (D(2, 0), []), 513, "out", "shorter than the birthday of x", 1),
    ],
)
def test_error_detail(
    name: str, args: tuple, status: int, field: str, reason: str, position: int | None
) -> None:
    """Given invalid input, when called, then the exception retains this call's C detail."""
    cls = cgt.NoValueError if status == 2 else cgt.InvalidInputError
    with pytest.raises(cls) as caught:
        getattr(cgt, name)(*args)
    error = caught.value
    assert (error.status, error.name, error.reason, error.position) == (
        status,
        field,
        reason,
        position,
    )
    assert error.kind == status & 255


@pytest.mark.parametrize(
    ("name", "args"),
    [
        ("nim_winning_move", ([-1],)),
        ("lasker_nim_grundy", (1 << 64,)),
        ("subtraction_period", ([1 << 32],)),
        ("from_sign_expansion", ([257],)),
        ("birthday", (D(1 << 63, 0),)),
        ("octal_grundy", ("0.1\0junk", [])),
    ],
)
def test_input_does_not_wrap(name: str, args: tuple) -> None:
    """Given values outside C types, when converted, then they fail before truncation."""
    with pytest.raises(ValueError):
        getattr(cgt, name)(*args)
