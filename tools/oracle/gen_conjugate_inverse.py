"""Generate exact references for pulling Pauli strings back through Clifford tableaux."""
import argparse
import importlib.util
import platform
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("model", ROOT / "tools/oracle/model.py")
assert SPEC is not None
assert SPEC.loader is not None
M = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(M)


def dense(n: int, gates: list, pauli: tuple, result: tuple) -> None:
    """Check U-dagger P U with NumPy matrices for up to four qubits."""
    one = {"I": np.eye(2), "X": np.array([[0, 1], [1, 0]]),
           "Y": np.array([[0, -1j], [1j, 0]]), "Z": np.diag([1, -1]),
           "H": np.array([[1, 1], [1, -1]]) / np.sqrt(2),
           "S": np.diag([1, 1j]), "SDG": np.diag([1, -1j])}
    def kron(parts: list[np.ndarray]) -> np.ndarray:
        out = np.eye(1)
        for item in parts:
            out = np.kron(out, item)
        return out
    u = np.eye(2**n, dtype=complex)
    for name, a, *tail in gates:
        if not tail:
            g = kron([one[name] if q == a else one["I"] for q in range(n)])
        else:
            b = tail[0]
            g = np.zeros_like(u)
            for j in range(2**n):
                aa, bb = 1 << (n - 1 - a), 1 << (n - 1 - b)
                va, vb = bool(j & aa), bool(j & bb)
                dest = j ^ (bb if name == "CX" and va else 0)
                if name == "SWAP" and va != vb:
                    dest ^= aa | bb
                g[dest, j] = -1 if name == "CZ" and va and vb else 1
        u = g @ u
    def matrix(p: tuple) -> np.ndarray:
        k, x, z = p
        letters = "IXZY"
        return (1j ** k) * kron([one[letters[((x >> q) & 1) + 2 * ((z >> q) & 1)]]
                                for q in range(n)])
    valid = np.allclose(u.conj().T @ matrix(pauli) @ u, matrix(result), atol=1e-12, rtol=0)
    assert valid, (n, gates, pauli, result)


def main() -> None:
    """Validate independent model and dense routes before writing rows."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    rng = np.random.default_rng(20261201)
    cases = []
    for name in M.ONE_QUBIT + M.TWO_QUBIT:
        n = 1 if name in M.ONE_QUBIT else 2
        gates = [(name, 0)] if n == 1 else [(name, 0, 1)]
        cases.extend((n, gates, (k, 1, 1)) for k in range(4))
    for n in (1, 2, 3, 4, 5, 6, 64, 65):
        gates = []
        for _ in range(12):
            name = str(rng.choice(M.ONE_QUBIT if n == 1 else M.ONE_QUBIT + M.TWO_QUBIT))
            qs = rng.choice(n, 1 if name in M.ONE_QUBIT else 2, replace=False)
            gates.append((name, *(int(q) for q in qs)))
        if n > 1:
            gates.append(("CX", 0, n - 1))
        gates.append(("S", n - 1))
        letters = "".join(rng.choice(list("IXYZ"), n))
        p = M.parse_pauli("-i" + letters)[1:]
        cases.append((n, gates, p))
    rows = []
    for n, gates, p in cases:
        t = M.run_circuit(n, gates)
        out = M.conjugate(n, M.inverse(n, t), p)
        assert M.conjugate(n, t, out) == p
        if n <= 4:
            dense(n, gates, p, out)
        rows.extend([("conjugate_inverse", n, M.tableau_text(n, t), M.pauli_text(n, *p),
                      M.pauli_text(n, *out), "MOS" if n <= 4 else "MS")])
    rows.append(("conjugate_inverse", 2, "+XI,+IX,+ZI,+IZ", "+X", "ERROR", "P"))
    header = (
        f"# generator: tools/oracle/gen_conjugate_inverse.py version 1; "
        f"Python {platform.python_version()}; numpy {np.__version__}; "
        f"S: independent model; date {args.date}; exact\n"
    )
    path = ROOT / "tests/data/conjugate_inverse.tsv"
    path.write_text(header + "function\tn\ttableau\tpauli\tout\troute\n" + "".join(
        "\t".join(map(str, row)) + "\n" for row in rows), encoding="utf-8")


if __name__ == "__main__":
    main()
