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
    "cancel_inverse_pairs",
    "commutes",
    "compose",
    "conjugate",
    "conjugate_inverse",
    "inverse",
    "invert_circuit",
    "is_symplectic",
    "parse_pauli_reversed",
    "parse_pauli_sparse",
    "parse_tableau",
    "pauli_to_z_circuit",
    "product",
    "propagate_pauli",
    "propagate_pauli_back",
    "random_clifford",
    "random_pauli",
    "random_pauli_nonidentity",
    "support",
    "symplectic_inner_product",
    "tableau_bits_len",
    "tableau_signs_len",
    "weight",
    "words",
    "write_pauli_reversed",
    "write_pauli_sparse",
    "write_tableau",
]


def __getattr__(name: str) -> object:
    """Resolve a generated public function from the shared factory table."""
    try:
        return PUBLIC[name]
    except KeyError as error:
        raise AttributeError(name) from error
