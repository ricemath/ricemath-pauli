# Copyright (c) 2026 Kevin J. Rice
"""Bindings over ricemath-pauli: the compiled pyo3 module when it is present, else ctypes."""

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
    "apply_circuit",
    "apply_cx",
    "apply_cz",
    "apply_gate",
    "apply_h",
    "apply_s",
    "apply_s_dag",
    "apply_sqrt_x",
    "apply_sqrt_x_dag",
    "apply_sqrt_y",
    "apply_sqrt_y_dag",
    "apply_swap",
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
    "parse_pauli",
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
    "synthesis_bound",
    "synthesize",
    "tableau_bits_len",
    "tableau_signs_len",
    "weight",
    "words",
    "write_pauli",
    "write_pauli_reversed",
    "write_pauli_sparse",
    "write_tableau",
]
