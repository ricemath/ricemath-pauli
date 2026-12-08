# Copyright (c) 2026 Kevin J. Rice
"""Bindings over ricemath-pauli: the compiled pyo3 module when it is present, else ctypes."""

from __future__ import annotations

from ._errors import (
    BufferTooSmallError as BufferTooSmallError,
    InvalidInputError as InvalidInputError,
    NotSymplecticError as NotSymplecticError,
    NullPointerError as NullPointerError,
    PanicError as PanicError,
    ParseError as ParseError,
    PauliError as PauliError,
    SizeMismatchError as SizeMismatchError,
    UnknownError as UnknownError,
)
from ._functions import PUBLIC, Gate as Gate, Letter as Letter, PauliString as PauliString, Tableau as Tableau, version
from ._native import LibraryNotFoundError as LibraryNotFoundError

try:
    from . import _native_pyo3
except ImportError:
    _native_pyo3 = None

BACKEND = "ctypes"
if _native_pyo3 is not None:
    from ._pyo3 import adopt

    PUBLIC = adopt(PUBLIC, _native_pyo3)
    BACKEND = "pyo3"

globals().update(PUBLIC)
apply_circuit = PUBLIC["apply_circuit"]
apply_cx = PUBLIC["apply_cx"]
apply_cz = PUBLIC["apply_cz"]
apply_gate = PUBLIC["apply_gate"]
apply_swap = PUBLIC["apply_swap"]
parse_pauli = PUBLIC["parse_pauli"]
synthesis_bound = PUBLIC["synthesis_bound"]
synthesize = PUBLIC["synthesize"]
write_pauli = PUBLIC["write_pauli"]
__version__ = version()
# The public functions come from PUBLIC (bound above with globals().update), so they are listed
# through the dict keys; a string literal here would name a symbol that static checkers cannot see.
_NAMED_EXPORTS = [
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
__all__ = _NAMED_EXPORTS + sorted(str(name) for name in PUBLIC)
