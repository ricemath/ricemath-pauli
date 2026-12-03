# Copyright (c) 2026 Kevin J. Rice
"""Pure-Python ctypes bindings over the ricemath-pauli C library."""

from __future__ import annotations

from ._errors import (
    BufferTooSmallError,
    InvalidInputError,
    NotSymplecticError,
    NullPointerError,
    PanicError,
    ParseError,
    PauliError,
    SizeMismatchError,
    UnknownError,
)
from ._functions import PUBLIC, Gate, Letter, PauliString, Tableau, version
from ._native import LibraryNotFoundError

globals().update(PUBLIC)
__version__ = version()
__all__ = [
    "BufferTooSmallError",
    "Gate",
    "InvalidInputError",
    "Letter",
    "LibraryNotFoundError",
    "NotSymplecticError",
    "NullPointerError",
    "PanicError",
    "ParseError",
    "PauliError",
    "PauliString",
    "SizeMismatchError",
    "Tableau",
    "UnknownError",
    "__version__",
]
__all__ += list(PUBLIC)
