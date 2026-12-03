# Copyright (c) 2026 Kevin J. Rice
"""Part 2: the nine C exports and their Python wrappers."""

import pytest
import ricemath_pauli as rp


@pytest.mark.parametrize(
    "name",
    [
        "parse_pauli_sparse",
        "write_pauli_sparse",
        "parse_pauli_reversed",
        "write_pauli_reversed",
        "invert_circuit",
        "cancel_inverse_pairs",
        "propagate_pauli",
        "propagate_pauli_back",
        "pauli_to_z_circuit",
    ],
)
def test_exports(name: str) -> None:
    """Given the package, when looking up a binding, then it is public."""
    assert name in rp.__all__
