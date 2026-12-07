"""The class `Dyadic`, without the C library, so that the ctypes layer and the pyo3 module share it."""

from dataclasses import dataclass


@dataclass(frozen=True)
class Dyadic:
    """The dyadic rational `num / 2**exp`, in lowest terms."""

    num: int
    exp: int
