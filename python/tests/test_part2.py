#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Part 2 tests for the nine newly exported C calls and their bindings."""

from __future__ import annotations

import ast
from typing import TYPE_CHECKING

import pytest
import ricemath_pauli as rp
from test_part1 import PART2, SMOKE, expect, fixture_rows, pauli_of_text, text_of_pauli, value

if TYPE_CHECKING:
    from collections.abc import Callable

# Smoke cases of the binding encoding (hex words): inputs and expected values come from
# tests/fixtures/python_smoke.tsv (tools/oracle/gen_fixtures.py, route M). The expected values of
# propagation come from tests/fixtures/python.tsv. No floating point values.
# Gate descriptors are (kind, a, b). cancel_inverse_pairs and pauli_to_z_circuit are checked by
# properties below, so no expected value is written in this file.
CASES = [line for name, line in SMOKE if name in PART2]


def decode(text: str) -> object:
    """Decode hex Pauli words or gate descriptors."""
    if text.startswith("G"):
        return tuple(ast.literal_eval(text[1:]))
    return value(text)


def test_smoke_table_has_every_part2_function() -> None:
    """Given the generated smoke table, when part 2 rows are taken, then each function is there."""
    expect(ok={line.split(";")[0] for line in CASES} == PART2)


@pytest.mark.parametrize("line", CASES)
def test_function_returns_rust_bits(line: str) -> None:
    """Given table inputs, when each binding runs, then its output matches the generated bits."""
    head, want = line.split(";=")
    name, *args = head.split(";")
    expect(ok=getattr(rp, name)(*(decode(a) for a in args)) == decode(want), what=line)


def basis(n: int) -> list[rp.PauliString]:
    """Return X_q and Z_q for every qubit q of n (n <= 64)."""
    return [
        rp.PauliString(n, (x << q,), (z << q,), 0) for q in range(n) for x, z in ((1, 0), (0, 1))
    ]


CANCEL = [
    [(0, 0, 0), (1, 1, 0)],
    [(0, 0, 0), (1, 1, 0), (0, 0, 0), (6, 1, 0)],
    [(1, 0, 0), (2, 0, 0), (6, 0, 1), (6, 0, 1), (3, 1, 0)],
]


@pytest.mark.parametrize("gates", CANCEL)
def test_cancel_inverse_pairs_keeps_the_circuit(gates: list[tuple[int, int, int]]) -> None:
    """Given a circuit, when pairs are cancelled, then each basis image is the same and no longer."""
    out = rp.cancel_inverse_pairs(2, gates)
    expect(ok=len(out) <= len(gates), what=out)
    for p in basis(2):
        expect(ok=rp.propagate_pauli(out, p) == rp.propagate_pauli(gates, p), what=(gates, out))
    expect(ok=rp.cancel_inverse_pairs(2, out) == out, what=out)


def test_cancel_inverse_pairs_removes_an_adjacent_pair() -> None:
    """Given a gate then its inverse, when pairs are cancelled, then both go."""
    gates = [(1, 0, 0), (2, 0, 0), (6, 0, 1), (6, 0, 1), (3, 1, 0)]
    expect(ok=rp.cancel_inverse_pairs(2, gates) == tuple(gates[4:]))


@pytest.mark.parametrize(
    "p",
    [
        rp.PauliString(2, (3,), (1,), 2),
        rp.PauliString(2, (0,), (2,), 0),
        rp.PauliString(3, (5,), (6,), 0),
        rp.PauliString(3, (2,), (0,), 2),
    ],
)
def test_pauli_to_z_circuit_maps_to_one_z(p: rp.PauliString) -> None:
    """Given a Hermitian Pauli, when its circuit runs, then the Pauli becomes +Z on the target."""
    gates, target = rp.pauli_to_z_circuit(p, 6 * p.n)
    expect(ok=0 <= target < p.n, what=target)
    got = rp.propagate_pauli(gates, p)
    expect(ok=got == rp.PauliString(p.n, (0,), (1 << target,), 0), what=(gates, target, got))


KINDS = {"H": 0, "S": 1, "SDG": 2, "X": 3, "Y": 4, "Z": 5, "CX": 6, "CZ": 7, "SWAP": 8}


def circuit_of_text(text: str) -> list[tuple[int, int, int]]:
    """Read the fixture circuit text ("-" is empty) into gate descriptors (kind, a, b)."""
    gates = []
    for item in [] if text == "-" else text.split(";"):
        name, *qubits = item.split()
        gates.append((KINDS[name], int(qubits[0]), int(qubits[1]) if len(qubits) > 1 else 0))
    return gates


PROPAGATION_ROWS = fixture_rows("python.tsv")


@pytest.mark.parametrize("row", PROPAGATION_ROWS, ids=lambda r: f"{r['function']}-{r['n']}")
def test_propagation_matches_generated_oracle(row: dict[str, str]) -> None:
    """Given oracle propagation rows (all phases, qubits 63 and 64), when run, then they match."""
    gates = circuit_of_text(row["circuit"])
    got = getattr(rp, row["function"])(gates, pauli_of_text(row["pauli"]))
    expect(ok=text_of_pauli(got) == row["o"], what=row)


P = rp.PauliString(2, (0x3,), (0x1,), 2)
QUBIT_REASON = "the qubit index must be less than the number of qubits"
ERRORS = [
    (
        lambda: rp.parse_pauli_sparse("+Q0", 2, 1, 1),
        rp.ParseError,
        (4, "", None, "expected I or ascending XYZ indices joined by *", None, None, 1),
    ),
    (
        lambda: rp.propagate_pauli([(0, 2, 0)], P),
        rp.InvalidInputError,
        (1, "gate", None, QUBIT_REASON, None, None, None),
    ),
    (
        lambda: rp.pauli_to_z_circuit(rp.PauliString(2, (3,), (1,), 1), 6),
        rp.InvalidInputError,
        (257, "p", 0, "Pauli is not Hermitian", None, None, None),
    ),
    (lambda: rp.pauli_to_z_circuit(P, 0), rp.BufferTooSmallError, (5, "", None, "", 6, 0, None)),
]
FIELDS = ("status", "name", "position", "reason", "expected", "found", "index")


@pytest.mark.parametrize(("call", "cls", "want"), ERRORS)
def test_error_detail(
    call: Callable[[], object],
    cls: type[rp.PauliError],
    want: tuple[object, ...],
) -> None:
    """Given bad input, when the binding runs, then it exposes the C status and detail."""
    with pytest.raises(cls) as caught:
        call()
    expect(ok=tuple(getattr(caught.value, field) for field in FIELDS) == want)


@pytest.mark.parametrize("length", [0, 65])
def test_empty_and_long_circuit_round_trip(length: int) -> None:
    """Given empty or long circuits, when inverted and replayed, then the Pauli is restored."""
    gates = [(0, 0, 0)] * length
    forward = rp.propagate_pauli(gates, P)
    expect(ok=rp.propagate_pauli(rp.invert_circuit(2, gates, length), forward) == P)
    expect(ok=rp.propagate_pauli_back(gates, forward) == P)
    expect(ok=rp.cancel_inverse_pairs(2, gates) == tuple(gates[: length % 2]))
