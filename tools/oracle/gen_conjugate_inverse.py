"""Generate exact references for pulling Pauli strings back through Clifford tableaux."""
import argparse
import importlib.util
import platform
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("model", ROOT / "tools/oracle/model.py")
assert SPEC is not None and SPEC.loader is not None
M = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(M)


def dense(n: int, gates: list, pauli: tuple, result: tuple) -> None:
    """Check U-dagger P U with NumPy matrices for up to four qubits."""
    dense_spec = importlib.util.spec_from_file_location("dense", ROOT / "tools/oracle/dense.py")
    assert dense_spec is not None and dense_spec.loader is not None
    dense_module = importlib.util.module_from_spec(dense_spec)
    dense_spec.loader.exec_module(dense_module)

    u = dense_module.circuit_unitary(n, gates)
    source = M.pauli_text(n, *pauli)
    target = M.pauli_text(n, *result)
    assert np.allclose(u.conj().T @ dense_module.pauli_matrix(source) @ u,
                       dense_module.pauli_matrix(target), atol=1e-12, rtol=0)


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
        for k in range(4):
            cases.append((n, gates, (k, 1, 1)))
    for n in (1, 2, 3, 4, 5, 6, 64, 65):
        gates = []
        for _ in range(12):
            name = str(rng.choice(M.ONE_QUBIT if n == 1 else M.ONE_QUBIT + M.TWO_QUBIT))
            qs = rng.choice(n, 1 if name in M.ONE_QUBIT else 2, replace=False)
            gates.append((name, *(int(q) for q in qs)))
        gates.extend([("CX", 0, n - 1), ("S", n - 1)])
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
        rows.append(("conjugate_inverse", n, M.tableau_text(n, t), M.pauli_text(n, *p),
                     M.pauli_text(n, *out), "MOS" if n <= 4 else "MS"))
    rows.append(("conjugate_inverse", 2, "+XI,+IX,+ZI,+IZ", "+X", "ERROR", "P"))
    header = (f"# generator: tools/oracle/gen_conjugate_inverse.py version 1; Python {platform.python_version()}; "
              f"numpy {np.__version__}; S: independent model; date {args.date}; exact\n")
    path = ROOT / "tests/data/conjugate_inverse.tsv"
    path.write_text(header + "function\tn\ttableau\tpauli\tout\troute\n" + "".join(
        "\t".join(map(str, row)) + "\n" for row in rows), encoding="utf-8")


if __name__ == "__main__":
    main()
