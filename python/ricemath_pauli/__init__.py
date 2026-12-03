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

apply_h = PUBLIC["apply_h"]
apply_s = PUBLIC["apply_s"]
apply_s_dag = PUBLIC["apply_s_dag"]
apply_sqrt_x = PUBLIC["apply_sqrt_x"]
apply_sqrt_x_dag = PUBLIC["apply_sqrt_x_dag"]
apply_sqrt_y = PUBLIC["apply_sqrt_y"]
apply_sqrt_y_dag = PUBLIC["apply_sqrt_y_dag"]
apply_x = PUBLIC["apply_x"]
apply_y = PUBLIC["apply_y"]
apply_z = PUBLIC["apply_z"]
cancel_inverse_pairs = PUBLIC["cancel_inverse_pairs"]
commutes = PUBLIC["commutes"]
compose = PUBLIC["compose"]
conjugate = PUBLIC["conjugate"]
conjugate_inverse = PUBLIC["conjugate_inverse"]
inverse = PUBLIC["inverse"]
invert_circuit = PUBLIC["invert_circuit"]
is_symplectic = PUBLIC["is_symplectic"]
parse_pauli_reversed = PUBLIC["parse_pauli_reversed"]
parse_pauli_sparse = PUBLIC["parse_pauli_sparse"]
parse_tableau = PUBLIC["parse_tableau"]
pauli_to_z_circuit = PUBLIC["pauli_to_z_circuit"]
product = PUBLIC["product"]
propagate_pauli = PUBLIC["propagate_pauli"]
propagate_pauli_back = PUBLIC["propagate_pauli_back"]
random_clifford = PUBLIC["random_clifford"]
random_pauli = PUBLIC["random_pauli"]
random_pauli_nonidentity = PUBLIC["random_pauli_nonidentity"]
support = PUBLIC["support"]
symplectic_inner_product = PUBLIC["symplectic_inner_product"]
tableau_bits_len = PUBLIC["tableau_bits_len"]
tableau_signs_len = PUBLIC["tableau_signs_len"]
weight = PUBLIC["weight"]
words = PUBLIC["words"]
write_pauli_reversed = PUBLIC["write_pauli_reversed"]
write_pauli_sparse = PUBLIC["write_pauli_sparse"]
write_tableau = PUBLIC["write_tableau"]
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
