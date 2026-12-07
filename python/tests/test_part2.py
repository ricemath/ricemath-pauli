#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Part 2 tests for the nine newly exported C calls and their bindings."""

from __future__ import annotations

import ast
from typing import TYPE_CHECKING

import pytest
import ricemath_pauli as rp
from test_part1 import expect, fixture_rows, pauli_of_text, text_of_pauli, value

if TYPE_CHECKING:
    from collections.abc import Callable

# Smoke cases of the binding encoding (hex words); the expected values of propagation come from
# tests/fixtures/python.tsv (tools/oracle), tested below. No floating point values.
# Gate descriptors are (kind, a, b).
CASES = """parse_pauli_sparse;-Y0*X1;2;1;1;=P2:2:3:1
write_pauli_sparse;P2:2:3:1;32;=-Y0*X1
parse_pauli_sparse;+iZ3;4;1;1;=P4:1:0:8
write_pauli_sparse;P4:1:0:8;32;=+iZ3
parse_pauli_reversed;-XY;1;1;=P2:2:3:1
write_pauli_reversed;P2:2:3:1;32;=-XY
parse_pauli_reversed;+iZIII;1;1;=P4:1:0:8
write_pauli_reversed;P4:1:0:8;32;=iZIII
invert_circuit;2;G[(0,0,0),(1,1,0)];2;=G[(2,1,0),(0,0,0)]
cancel_inverse_pairs;2;G[(0,0,0),(1,1,0)];=G[(0,0,0),(1,1,0)]
propagate_pauli;G[(0,0,0),(1,1,0)];P2:2:3:1;=P2:0:3:3
propagate_pauli_back;G[(0,0,0),(1,1,0)];P2:2:3:1;=P2:2:3:3
invert_circuit;2;G[(0,0,0),(1,1,0),(0,0,0),(6,1,0)];4;=G[(6,1,0),(0,0,0),(2,1,0),(0,0,0)]
cancel_inverse_pairs;2;G[(0,0,0),(1,1,0),(0,0,0),(6,1,0)];=G[(1,1,0),(6,1,0)]
propagate_pauli;G[(0,0,0),(1,1,0),(0,0,0),(6,1,0)];P2:2:3:1;=P2:0:2:1
propagate_pauli_back;G[(0,0,0),(1,1,0),(0,0,0),(6,1,0)];P2:2:3:1;=P2:2:2:1
pauli_to_z_circuit;P2:2:3:1;6;=R[(2,0,0),(0,0,0),(0,1,0),(6,1,0),(3,0,0)];0
pauli_to_z_circuit;P2:0:0:2;6;=R[];1"""


def decode(text: str) -> object:
    """Decode hex Pauli words, gate descriptors, or a circuit and target."""
    if text.startswith("G"):
        return tuple(ast.literal_eval(text[1:]))
    if text.startswith("R"):
        gates, target = text[1:].split(";")
        return tuple(ast.literal_eval(gates)), int(target)
    return value(text)


@pytest.mark.parametrize("line", CASES.splitlines())
def test_function_returns_rust_bits(line: str) -> None:
    """Given Rust inputs, when each binding runs, then its output matches the core bits."""
    head, want = line.split(";=")
    name, *args = head.split(";")
    expect(ok=getattr(rp, name)(*(decode(a) for a in args)) == decode(want))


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
