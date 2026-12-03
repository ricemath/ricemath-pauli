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
from ._functions import PART2, PUBLIC, Gate, Letter, PauliString, Tableau, version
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
    "apply_h",
    "apply_s",
    "apply_s_dag",
    "apply_sqrt_x",
    "apply_sqrt_x_dag",
    "apply_sqrt_y",
    "apply_sqrt_y_dag",
    "apply_x",
    "apply_y",
    "apply_z",
    "commutes",
    "compose",
    "conjugate",
    "conjugate_inverse",
    "inverse",
    "is_symplectic",
    "parse_tableau",
    "product",
    "random_clifford",
    "random_pauli",
    "random_pauli_nonidentity",
    "support",
    "symplectic_inner_product",
    "tableau_bits_len",
    "tableau_signs_len",
    "weight",
    "words",
    "write_tableau",
]

__all__ += list(PART2)
