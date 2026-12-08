"""Error classes: one per kind of C status code, and the helper that raises them."""

import enum

from ._native import LIB, ErrorDetail

# Bits of `ErrorDetail.set`: the number field that each bit makes valid.
_NUMBERS = (
    (1, "expected"),
    (2, "found"),
    (4, "index"),
    (8, "expected_value"),
    (16, "found_value"),
)
_SMALLEST_POSITIONED = 256


class ErrorKind(enum.IntEnum):
    """The kind of a status code (its low byte)."""

    OK = 0
    INVALID_INPUT = 1
    NO_VALUE = 2
    NULL_POINTER = 3
    PANIC = 4
    UNKNOWN_ERROR = 5


class CgtError(Exception):
    """A failed call: the status code and the detail of that call."""

    def __init__(self, status: int, detail: ErrorDetail) -> None:
        """Copy the fields out of the C detail struct, which the caller owns."""
        self.status = status
        self.kind = LIB.rm_cgt_error_kind(status)
        self.kind_name = (LIB.rm_cgt_error_kind_name(status) or b"").decode()
        self.name = detail.field.decode()
        self.reason = detail.reason.decode()
        self.position = (status >> 8) - 1 if status >= _SMALLEST_POSITIONED else None
        for bit, field in _NUMBERS:
            setattr(self, field, getattr(detail, field) if detail.set & bit else None)
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(CgtError, ValueError):
    """The input is not valid."""


class NoValueError(CgtError, ArithmeticError):
    """The result does not exist or does not fit."""


class NullPointerError(CgtError):
    """A required pointer was null."""


class PanicError(CgtError):
    """The library caught a panic."""


class UnknownError(CgtError):
    """The status code has no known kind."""


_CLASSES = {
    ErrorKind.INVALID_INPUT: InvalidInputError,
    ErrorKind.NO_VALUE: NoValueError,
    ErrorKind.NULL_POINTER: NullPointerError,
    ErrorKind.PANIC: PanicError,
}


def check(code: int, detail: ErrorDetail) -> None:
    """Raise the error class of a status code, unless the code is 0."""
    if code == 0:
        return
    raise _CLASSES.get(LIB.rm_cgt_error_kind(code), UnknownError)(code, detail)
