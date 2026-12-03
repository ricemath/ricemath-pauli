# Copyright (c) 2026 Kevin J. Rice
"""Part 2 tests for the nine newly exported C calls and their bindings."""

import ast

import pytest
import ricemath_pauli as rp
from test_part1 import expect, value

# Expected bits from one direct Rust core run, encoded as hex words by that run.
# Gate descriptors are (kind, a, b). There are no floating point values in this crate.
CASES = [
    ("parse_pauli_sparse", ["-Y0*X1", "2", "1", "1"], "P2:2:3:1"),
    ("write_pauli_sparse", ["P2:2:3:1", "32"], "-Y0*X1"),
    ("parse_pauli_sparse", ["+iZ3", "4", "1", "1"], "P4:1:0:8"),
    ("write_pauli_sparse", ["P4:1:0:8", "32"], "+iZ3"),
    ("parse_pauli_reversed", ["-XY", "1", "1"], "P2:2:3:1"),
    ("write_pauli_reversed", ["P2:2:3:1", "32"], "-XY"),
    ("parse_pauli_reversed", ["+iZIII", "1", "1"], "P4:1:0:8"),
    ("write_pauli_reversed", ["P4:1:0:8", "32"], "iZIII"),
    ("invert_circuit", ["2", "G[(0, 0, 0), (1, 1, 0)]", "2"], "G[(2, 1, 0), (0, 0, 0)]"),
    ("cancel_inverse_pairs", ["2", "G[(0, 0, 0), (1, 1, 0)]"], "G[(0, 0, 0), (1, 1, 0)]"),
    ("propagate_pauli", ["G[(0, 0, 0), (1, 1, 0)]", "P2:2:3:1"], "P2:0:3:3"),
    ("propagate_pauli_back", ["G[(0, 0, 0), (1, 1, 0)]", "P2:2:3:1"], "P2:2:3:3"),
    (
        "invert_circuit",
        ["2", "G[(0, 0, 0), (1, 1, 0), (0, 0, 0), (6, 1, 0)]", "4"],
        "G[(6, 1, 0), (0, 0, 0), (2, 1, 0), (0, 0, 0)]",
    ),
    (
        "cancel_inverse_pairs",
        ["2", "G[(0, 0, 0), (1, 1, 0), (0, 0, 0), (6, 1, 0)]"],
        "G[(1, 1, 0), (6, 1, 0)]",
    ),
    ("propagate_pauli", ["G[(0, 0, 0), (1, 1, 0), (0, 0, 0), (6, 1, 0)]", "P2:2:3:1"], "P2:0:2:1"),
    (
        "propagate_pauli_back",
        ["G[(0, 0, 0), (1, 1, 0), (0, 0, 0), (6, 1, 0)]", "P2:2:3:1"],
        "P2:2:2:1",
    ),
    (
        "pauli_to_z_circuit",
        ["P2:2:3:1", "6"],
        "R[(2, 0, 0), (0, 0, 0), (0, 1, 0), (6, 1, 0), (3, 0, 0)];0",
    ),
    ("pauli_to_z_circuit", ["P2:0:0:2", "6"], "R[];1"),
]


def decode(text: str) -> object:
    """Decode hex Pauli words, gate descriptors, or a circuit and target."""
    if text.startswith("G"):
        return tuple(ast.literal_eval(text[1:]))
    if text.startswith("R"):
        gates, target = text[1:].split(";")
        return tuple(ast.literal_eval(gates)), int(target)
    return value(text)


@pytest.mark.parametrize(("name", "args", "want"), CASES)
def test_function_returns_rust_bits(name: str, args: list[str], want: str) -> None:
    """Given Rust inputs, when each binding runs, then its output matches the core bits."""
    expect(ok=getattr(rp, name)(*(decode(a) for a in args)) == decode(want))


P = rp.PauliString(2, (0x3,), (0x1,), 2)
ERRORS = [
    (
        lambda: rp.parse_pauli_sparse("+Q0", 2, 1, 1),
        rp.ParseError,
        4,
        "",
        None,
        "expected X, Y or Z",
        None,
        None,
        1,
    ),
    (
        lambda: rp.propagate_pauli([(0, 2, 0)], P),
        rp.InvalidInputError,
        1,
        "q",
        None,
        "the qubit index must be less than the number of qubits",
        None,
        None,
        None,
    ),
    (
        lambda: rp.pauli_to_z_circuit(rp.PauliString(2, (3,), (1,), 1), 6),
        rp.InvalidInputError,
        257,
        "p",
        0,
        "Pauli is not Hermitian",
        None,
        None,
        None,
    ),
    (lambda: rp.pauli_to_z_circuit(P, 0), rp.BufferTooSmallError, 5, "", None, "", 6, 0, None),
]


@pytest.mark.parametrize(
    ("call", "cls", "status", "name", "position", "reason", "expected", "found", "index"), ERRORS
)
def test_error_detail(
    call: object,
    cls: type[rp.PauliError],
    status: int,
    name: str,
    position: int | None,
    reason: str,
    expected: int | None,
    found: int | None,
    index: int | None,
) -> None:
    """Given bad input, when the binding runs, then it exposes the C status and detail."""
    with pytest.raises(cls) as caught:
        call()
    error = caught.value
    expect(
        ok=(
            error.status,
            error.name,
            error.position,
            error.reason,
            error.expected,
            error.found,
            error.index,
        )
        == (status, name, position, reason, expected, found, index)
    )
