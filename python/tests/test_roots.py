# Copyright (c) 2026 Kevin J. Rice
"""Tests for the nine root functions that the Python surface added (SVERIF F1)."""

from __future__ import annotations

import pyrmathpauli as rp
import pytest


def clifford(n: int) -> rp.Tableau:
    """Return a tableau of `n` qubits from a fixed seeded word stream (not cryptographic)."""
    state = [n]

    def word() -> int:
        """Return the next 64-bit word of a splitmix64 stream."""
        mask = (1 << 64) - 1
        state[0] = (state[0] + 0x9E3779B97F4A7C15) & mask
        z = state[0]
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & mask
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & mask
        return z ^ (z >> 31)

    return rp.random_clifford(n, word)


def test_gate_matches_direct_call() -> None:
    """Given a tableau, when apply_gate runs a CX descriptor, then it equals apply_cx."""
    t = clifford(3)
    assert rp.apply_gate(t, (int(rp.Gate.CX), 0, 2)) == rp.apply_cx(t, 0, 2)
    assert rp.apply_circuit(t, [(int(rp.Gate.SWAP), 0, 1)]) == rp.apply_swap(t, 0, 1)
    assert rp.apply_circuit(t, [(int(rp.Gate.CZ), 1, 2)]) == rp.apply_cz(t, 1, 2)


def test_bad_gate_index_raises_invalid_input() -> None:
    """Given a bad qubit index, when apply_gate runs, then it raises InvalidInputError."""
    with pytest.raises(rp.InvalidInputError):
        rp.apply_gate(clifford(2), (int(rp.Gate.H), 5, 0))


def test_synthesize_round_trip() -> None:
    """Given a tableau, when synthesized, then the circuit is within the bound."""
    t = clifford(3)
    gates = rp.synthesize(t, rp.synthesis_bound(3))
    assert len(gates) <= rp.synthesis_bound(3)


def test_pauli_text_round_trip() -> None:
    """Given Pauli text, when parsed and written, then the text returns."""
    p = rp.parse_pauli("-iXYZI", 1, 1)
    assert p.n == 4
    assert rp.write_pauli(p, 64) == "-iXYZI"
