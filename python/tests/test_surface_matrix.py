#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Replay the generated cross-surface matrix (D5.21) through the Python package, tolerance 0."""

from __future__ import annotations

import time
from pathlib import Path

import ricemath_pauli as rp

MATRIX = Path(__file__).resolve().parents[2] / "tools" / "sverif" / "generated" / "surface_matrix.tsv"
GATES = {
    "H": rp.Gate.H,
    "S": rp.Gate.S,
    "SDG": rp.Gate.S_DAG,
    "X": rp.Gate.X,
    "Y": rp.Gate.Y,
    "Z": rp.Gate.Z,
    "CX": rp.Gate.CX,
    "CZ": rp.Gate.CZ,
    "SWAP": rp.Gate.SWAP,
}


def pauli(s: str) -> rp.PauliString:
    """Parse a Pauli string through the package."""
    w = rp.words(len(s))
    return rp.parse_pauli(s, w, w)


def tableau_n(s: str) -> int:
    """Return the qubit count of a tableau text."""
    return len(s.split(",")[0].lstrip("+-"))


def tableau(s: str) -> rp.Tableau:
    """Parse a tableau text through the package."""
    n = tableau_n(s)
    return rp.parse_tableau(s, rp.tableau_bits_len(n), rp.tableau_signs_len(n))


def identity(n: int) -> rp.Tableau:
    """Parse the identity tableau: destabilizer rows X_i, then stabilizer rows Z_i."""
    rows = ["+" + "".join(c if j == i else "I" for j in range(n)) for c in "XZ" for i in range(n)]
    return tableau(",".join(rows))


def ptext(p: rp.PauliString) -> str:
    """Write a Pauli string through the package."""
    return rp.write_pauli(p, p.n + 3)


def ttext(t: rp.Tableau) -> str:
    """Write a tableau through the package."""
    return rp.write_tableau(t, 2 * t.n * (t.n + 2) + 1)


def gate(s: str) -> tuple[rp.Gate, int, int]:
    """Return a gate tuple from the text form `NAME a [b]`."""
    f = s.split()
    return (GATES[f[0]], int(f[1]), int(f[2]) if len(f) > 2 else 0)


def run(f: list[str]) -> str:  # noqa: PLR0911 -- one return per operation of the matrix
    """Run one matrix row and return the result text."""
    op, n = f[0], int(f[1])
    if op == "product":
        return ptext(rp.product(pauli(f[2]), pauli(f[3]), n))
    if op == "commutes":
        return "true" if rp.commutes(pauli(f[2]), pauli(f[3])) else "false"
    if op == "symplectic_inner_product":
        return str(rp.symplectic_inner_product(pauli(f[2]), pauli(f[3])))
    if op == "weight":
        return str(rp.weight(pauli(f[2])))
    if op == "parse_pauli":
        return ptext(pauli(f[2]))
    if op == "conjugate":
        return ptext(rp.conjugate(tableau(f[2]), pauli(f[3]), n))
    if op == "compose":
        return ttext(rp.compose(tableau(f[2]), tableau(f[3]), n))
    if op == "inverse":
        return ttext(rp.inverse(tableau(f[2]), n))
    if op == "apply_circuit":
        return ttext(rp.apply_circuit(identity(n), [gate(g) for g in f[2].split(";")]))
    if op == "synthesis_bound":
        return str(rp.synthesis_bound(n))
    raise AssertionError(op)


def test_surface_matrix_python_matches_exactly() -> None:
    """Given surface_matrix.tsv, when the Python surface runs every row, then each result is column o."""
    start = time.monotonic()
    text = MATRIX.read_text(encoding="utf-8")
    assert text.startswith("# generator: tools/sverif/surface_matrix.py ")
    lines = [line for line in text.splitlines() if not line.startswith("#")]
    assert lines[0] == "function\tn\ta\tb\to"
    for line in lines[1:]:
        f = line.split("\t")
        assert run(f) == f[4], line
    assert len(lines) - 1 == 500
    assert time.monotonic() - start < 60


if __name__ == "__main__":
    test_surface_matrix_python_matches_exactly()
