import enum
from collections.abc import Sequence
from dataclasses import dataclass

__all__ = [
    "CgtError",
    "Dyadic",
    "ErrorKind",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
    "__version__",
    "blue_red_string_value",
    "green_graph_value",
    "green_tree_value",
    "nim_discrete_log",
    "nim_inverse",
    "nim_inverse_128",
    "nim_is_primitive",
    "nim_order",
    "nim_power",
    "nim_power_128",
    "nim_product",
    "nim_product_128",
    "nim_sqrt",
    "nim_square",
    "nim_square_128",
    "nim_trace",
]
__version__: str

class LibraryNotFoundError(OSError): ...

class ErrorKind(enum.IntEnum):
    OK = 0
    INVALID_INPUT = 1
    NO_VALUE = 2
    NULL_POINTER = 3
    PANIC = 4
    UNKNOWN_ERROR = 5

class CgtError(Exception):
    status: int
    kind: int
    kind_name: str
    name: str
    reason: str
    position: int | None
    expected: int | None
    found: int | None
    index: int | None
    expected_value: float | None
    found_value: float | None

class InvalidInputError(CgtError, ValueError): ...
class NoValueError(CgtError, ArithmeticError): ...
class NullPointerError(CgtError): ...
class PanicError(CgtError): ...
class UnknownError(CgtError): ...

@dataclass(frozen=True)
class Dyadic:
    num: int
    exp: int

def nim_product(a: int, b: int) -> int: ...
def nim_square(a: int) -> int: ...
def nim_power(a: int, e: int) -> int: ...
def nim_inverse(a: int) -> int: ...
def nim_sqrt(a: int) -> int: ...
def nim_trace(a: int) -> int: ...
def nim_order(a: int) -> int: ...
def nim_discrete_log(base: int, a: int) -> int: ...
def nim_is_primitive(a: int) -> bool: ...
def nim_product_128(a: int, b: int) -> int: ...
def nim_square_128(a: int) -> int: ...
def nim_power_128(a: int, e: int) -> int: ...
def nim_inverse_128(a: int) -> int: ...
def blue_red_string_value(blue: Sequence[int]) -> Dyadic: ...
def green_tree_value(parent: Sequence[int]) -> int: ...
def green_graph_value(edges: Sequence[int]) -> int: ...
