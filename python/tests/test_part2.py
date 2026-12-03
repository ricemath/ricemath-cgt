"""Given valid inputs, bindings return core results; invalid inputs retain C details."""

import pytest
import ricemath_cgt as cgt


@pytest.mark.parametrize(
    "name",
    [
        "nim_winning_move",
        "misere_nim_is_p_position",
        "moore_nim_is_p_position",
        "staircase_nim_winning_move",
        "lasker_nim_grundy",
        "lasker_nim_is_p_position",
        "octal_grundy",
        "octal_period",
        "hex_grundy",
        "subtraction_grundy",
        "subtraction_period",
        "birthday",
        "simplest_between",
        "sign_expansion",
        "from_sign_expansion",
        "canonical_options",
        "thermograph_of_number",
        "wythoff_pair",
        "is_wythoff_p_position",
        "wythoff_winning_move",
    ],
)
def test_public_binding_exists(name: str) -> None:
    """Given the package, when a function is selected, then it is public and callable."""
    assert name in cgt.__all__
    assert callable(getattr(cgt, name))
