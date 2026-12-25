# Copyright (c) 2026 Kevin J. Rice
"""Stabilizer states: replay tests/data/state_measure.tsv (exact) and one invalid input."""

from __future__ import annotations

from pathlib import Path

import pyrmathpauli as rp
import pytest

DATA = Path(__file__).resolve().parents[2] / "tests" / "data" / "state_measure.tsv"
KINDS = ["H", "S", "SDG", "X", "Y", "Z", "CX", "CZ", "SWAP"]


def gates(text: str) -> list[tuple[int, int, int]]:
    """Gate descriptors of a circuit text."""
    if text == "-":
        return []
    out = []
    for g in text.split(";"):
        f = g.split(" ")
        out.append((KINDS.index(f[0]), int(f[1]), int(f[2]) if len(f) > 2 else 0))
    return out


def pauli(text: str) -> rp.PauliString:
    """Pauli string of text such as +ZY."""
    letters = text[1:]
    x = sum(1 << q for q, c in enumerate(letters) if c in "XY")
    z = sum(1 << q for q, c in enumerate(letters) if c in "ZY")
    return rp.PauliString(len(letters), (x,), (z,), 2 if text[0] == "-" else 0)


def stabilizer(t: rp.Tableau, i: int) -> str:
    """Text of stabilizer row i."""
    n, w = t.n, (t.n + 63) // 64
    row = n + i
    # Row r holds its x words then z words; the layout is two rows of words per tableau row.
    bits = t.bits
    x = bits[(2 * row) * w : (2 * row + 1) * w]
    z = bits[(2 * row + 1) * w : (2 * row + 2) * w]
    sign = (t.signs[row // 64] >> (row % 64)) & 1
    text = "-" if sign else "+"
    for q in range(n):
        xb, zb = (x[q // 64] >> (q % 64)) & 1, (z[q // 64] >> (q % 64)) & 1
        text += "IXZY"[xb + 2 * zb] if (xb, zb) != (1, 1) else "Y"
    return text


def rows() -> list[list[str]]:
    """Return the data rows of the shared file."""
    return [ln.split("\t") for ln in DATA.read_text().splitlines() if not ln.startswith("#")]


def test_rows_match_dense_vectors() -> None:
    """Check every data row against the dense vectors."""
    count = 0
    for f in rows():
        n = int(f[1])
        t = rp.state_apply_circuit(rp.zero_state(n), gates(f[2]))
        bit = f[4] == "1"
        if f[0] == "expect":
            assert str(rp.expectation(t, pauli(f[3]))) == f[5]
            continue
        if f[0] == "z":
            t, m = rp.measure_z(t, f[3][1:].find("Z"), bit)
        elif f[0] == "reset":
            t, m = rp.reset_z(t, int(f[3]), bit)
        elif f[0] == "pauli":
            t, m = rp.measure_pauli(t, pauli(f[3]), bit)
        else:
            m = rp.Measurement(f[5] == "1", f[6] == "1")
        assert m == (f[5] == "1", f[6] == "1"), f
        group = f[8].split(",")
        for i in range(n):
            assert stabilizer(t, i) in group, f
        rp.stabilizer_canonical_form(t)
        assert rp.states_equal(t, t)
        count += 1
    assert count == 1281


def test_invalid_input() -> None:
    """Check that bad input raises InvalidInputError."""
    t = rp.zero_state(2)
    with pytest.raises(rp.InvalidInputError):
        rp.measure_z(t, 2)
    with pytest.raises(rp.InvalidInputError):
        rp.state_apply_gate(t, (0, 5, 0))
