"""Routes O and S of the oracle: Pauli strings and Clifford gates as explicit matrices.

Route O: dense complex matrices in numpy (complex128) for up to 4 qubits. Route S: exact
matrices in sympy (entries in Z[i]) for 1 and 2 qubits, and the exact 1-qubit product table
for long strings. Written new for this repository; no other library code was read. Neither
route calls the model of `model.py` or the code under test.

The Kronecker order: qubit 0 is the leftmost factor, so it is the most significant bit of a
basis index.
"""

from __future__ import annotations

from itertools import product
from typing import TYPE_CHECKING, Any, cast

import numpy as np

if TYPE_CHECKING:
    from collections.abc import Sequence

sympy: Any
try:
    import sympy
except ImportError:  # route S is not used then; the random check needs numpy only
    sympy = None

SymMatrix = Any  # a sympy Matrix; sympy may be absent, so the name is not used as a type

I2 = np.eye(2, dtype=complex)
PX = np.array([[0, 1], [1, 0]], dtype=complex)
PY = np.array([[0, -1j], [1j, 0]], dtype=complex)
PZ = np.array([[1, 0], [0, -1]], dtype=complex)
ONE = {"I": I2, "X": PX, "Y": PY, "Z": PZ,
       "H": np.array([[1, 1], [1, -1]], dtype=complex) / np.sqrt(2),
       "S": np.array([[1, 0], [0, 1j]], dtype=complex),
       "SDG": np.array([[1, 0], [0, -1j]], dtype=complex)}
PHASE = {0: 1, 1: 1j, 2: -1, 3: -1j}


def kron_all(ms: Sequence[np.ndarray]) -> np.ndarray:
    """Return the Kronecker product of the matrices, qubit 0 leftmost."""
    out = np.eye(1, dtype=complex)
    for m in ms:
        out = np.kron(out, m)
    return out


def pauli_matrix(text: str) -> np.ndarray:
    """Return the matrix of a Pauli string in the text form (+, -, +i, -i, then the letters)."""
    k = 0
    for sign, v in (("+i", 1), ("-i", 3), ("+", 0), ("-", 2)):
        if text.startswith(sign):
            text, k = text[len(sign):], v
            break
    return PHASE[k] * kron_all([ONE[c] for c in text])


def decompose(m: np.ndarray, n: int) -> str | None:
    """Return the Pauli string text of a matrix that is a phase times a Pauli string, else None."""
    d = 1 << n
    col = m[:, 0]
    xi = int(np.argmax(np.abs(col)))
    for zi in range(d):
        letters = []
        for q in range(n):
            xb = (xi >> (n - 1 - q)) & 1
            zb = (zi >> (n - 1 - q)) & 1
            letters.append("IXZY"[xb + 2 * zb])
        p = kron_all([ONE[c] for c in letters])
        c = np.trace(p.conj().T @ m) / d
        for k, v in PHASE.items():
            if abs(c - v) < 1e-9 and np.allclose(m, v * p, atol=1e-9):
                return {0: "+", 1: "+i", 2: "-", 3: "-i"}[k] + "".join(letters)
    return None


def gate_matrix(n: int, g: Sequence[int | str]) -> np.ndarray:
    """Return the matrix of gate g on n qubits."""
    name = g[0]
    if name in ONE:
        return kron_all([ONE[name] if q == g[1] else I2 for q in range(n)])
    d = 1 << n
    u = np.zeros((d, d), dtype=complex)
    a, b = int(g[1]), int(g[2])
    for i in range(d):
        ba = (i >> (n - 1 - a)) & 1
        bb = (i >> (n - 1 - b)) & 1
        if name == "CX":
            j = i ^ (ba << (n - 1 - b))
            u[j, i] = 1
        elif name == "CZ":
            u[i, i] = -1 if ba and bb else 1
        elif name == "SWAP":
            j = i & ~(1 << (n - 1 - a)) & ~(1 << (n - 1 - b))
            j |= (bb << (n - 1 - a)) | (ba << (n - 1 - b))
            u[j, i] = 1
    return u


def circuit_unitary(n: int, gates: Sequence[Sequence[int | str]]) -> np.ndarray:
    """Return the unitary of the gate list on n qubits."""
    u = np.eye(1 << n, dtype=complex)
    for g in gates:
        u = gate_matrix(n, g) @ u
    return u


def tableau_of_unitary(n: int, u: np.ndarray) -> str | None:
    """Return the tableau text of unitary u, or None if it is not Clifford."""
    rows = []
    for t in ("+" + "".join(letter if q == j else "I" for q in range(n))
              for letter in "XZ" for j in range(n)):
        r = decompose(u @ pauli_matrix(t) @ u.conj().T, n)
        if r is None or r.startswith(("+i", "-i")):
            return None
        rows.append(r)
    return ",".join(rows)


# Route S (sympy, exact)

if sympy is not None:
    S_ONE = {"I": sympy.eye(2), "X": sympy.Matrix([[0, 1], [1, 0]]),
             "Y": sympy.Matrix([[0, -sympy.I], [sympy.I, 0]]), "Z": sympy.Matrix([[1, 0], [0, -1]]),
             "S": sympy.Matrix([[1, 0], [0, sympy.I]]),
             "SDG": sympy.Matrix([[1, 0], [0, -sympy.I]])}
    S_H2 = sympy.Matrix([[1, 1], [1, -1]])  # sqrt(2) H: same conjugation as H, over 2
    S_PHASE = {0: sympy.Integer(1), 1: sympy.I, 2: sympy.Integer(-1), 3: -sympy.I}


def s_kron(ms: Sequence[SymMatrix]) -> SymMatrix:
    """Return the exact Kronecker product of the matrices."""
    out = sympy.eye(1)
    for m in ms:
        out = sympy.kronecker_product(out, m)
    return out


def s_pauli(text: str) -> SymMatrix:
    """Return the exact matrix of a Pauli string text."""
    k = 0
    for sign, v in (("+i", 1), ("-i", 3), ("+", 0), ("-", 2)):
        if text.startswith(sign):
            text, k = text[len(sign):], v
            break
    return S_PHASE[k] * s_kron([S_ONE[c] for c in text])


def s_decompose(m: SymMatrix, n: int) -> str | None:
    """Return the Pauli string text of an exact matrix, else None."""
    d = 1 << n
    for letters in product("IXYZ", repeat=n):
        p = s_kron([S_ONE[c] for c in letters])
        c = sympy.expand((p.H * m).trace() / d)
        for k, v in S_PHASE.items():
            if c == v and sympy.expand(m - v * p) == sympy.zeros(d, d):
                return {0: "+", 1: "+i", 2: "-", 3: "-i"}[k] + "".join(letters)
    return None


def s_gate(n: int, g: Sequence[int | str]) -> tuple[SymMatrix, int]:
    """Return the exact matrix of a gate times its scale (H: sqrt(2) H), and the scale squared."""
    name = g[0]
    if name == "H":
        return s_kron([S_H2 if q == g[1] else sympy.eye(2) for q in range(n)]), 2
    if name in S_ONE:
        return s_kron([S_ONE[name] if q == g[1] else sympy.eye(2) for q in range(n)]), 1
    return sympy.Matrix(gate_matrix(n, g).real.astype(int)), 1


def s_tableau(n: int, gates: Sequence[Sequence[int | str]]) -> str:
    """Return the tableau text of a circuit, by exact conjugation of each generator."""
    u, scale = sympy.eye(1 << n), 1
    for g in gates:
        m, s = s_gate(n, g)
        u, scale = m * u, scale * s
    rows = []
    for t in ("+" + "".join(letter if q == j else "I" for q in range(n))
              for letter in "XZ" for j in range(n)):
        c = (u * s_pauli(t) * u.H) / scale
        rows.append(cast("str", s_decompose(sympy.expand(c), n)))
    return ",".join(rows)


def s_one_qubit_table() -> dict[tuple[str, str], tuple[int, str]]:
    """Exact products of the 16 pairs of letters: (a, b) -> (k, letter), a b = i^k letter."""
    table = {}
    for a in "IXYZ":
        for b in "IXYZ":
            r = cast("str", s_decompose(S_ONE[a] * S_ONE[b], 1))
            k = {"+": 0, "+i": 1, "-": 2, "-i": 3}[r[:-1]]
            table[(a, b)] = (k, r[-1])
    return table
