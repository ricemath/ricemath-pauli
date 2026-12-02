"""Generate exact Pauli propagation references, cross-checking M, O and letter route S."""
import argparse
import importlib.util
import platform
from functools import reduce
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("model", ROOT / "tools/oracle/model.py")
assert SPEC is not None
assert SPEC.loader is not None
M = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(M)


def letters(n: int, gates: list, p: tuple) -> str:
    """Apply D6 letter images and the exact one-qubit multiplication table."""
    k, x, z = p
    text = list(M.pauli_text(n, 0, x, z)[1:])
    single = {"H": "IZXY", "S": "IYZX", "SDG": "IYZX",
              "X": "IXZY", "Y": "IXZY", "Z": "IXZY"}
    negatives = {"H": "Y", "S": "Y", "SDG": "X", "X": "ZY", "Y": "XZ", "Z": "XY"}
    images = {"CX": ("XI", "ZI", "IX", "IZ", "XX", "ZI", "IX", "ZZ"),
              "CZ": ("XI", "ZI", "IX", "IZ", "XZ", "ZI", "ZX", "IZ"),
              "SWAP": ("XI", "ZI", "IX", "IZ", "IX", "IZ", "XI", "ZI")}
    cyclic = ("XYZ", "YZX", "ZXY")
    for name, a, *tail in gates:
        if not tail:
            c = text[a]
            k += 2 * (c in negatives[name])
            text[a] = single[name]["IXZY".index(c)]
            continue
        b = tail[0]
        acc = ["I", "I"]
        for site, c in enumerate((text[a], text[b])):
            k += c == "Y"  # Y = i X Z; multiply the transformed generators.
            for offset, active in ((0, c in "XY"), (1, c in "ZY")):
                if not active:
                    continue
                image = images[name][4 + 2 * site + offset]
                for j, d in enumerate(image):
                    old = acc[j]
                    if old == "I":
                        acc[j] = d
                    elif d != "I":
                        acc[j] = "I" if old == d else next(e for e in "XYZ" if e not in (old, d))
                        k += 0 if old == d else (1 if old + d + acc[j] in cyclic else 3)
        text[a], text[b] = acc
    return M.SIGNS[k % 4] + "".join(text)


def dense(n: int, gates: list, p: tuple, out: tuple) -> None:
    """Check U P U-dagger using NumPy matrices for at most four qubits."""
    one = {"I": np.eye(2), "X": np.array([[0, 1], [1, 0]]),
           "Y": np.array([[0, -1j], [1j, 0]]), "Z": np.diag([1, -1]),
           "H": np.array([[1, 1], [1, -1]]) / np.sqrt(2),
           "S": np.diag([1, 1j]), "SDG": np.diag([1, -1j])}
    def matrix(p: tuple) -> np.ndarray:
        return 1j ** p[0] * reduce(np.kron, (one[c] for c in M.pauli_text(n, 0, *p[1:])[1:]))
    u = np.eye(2**n, dtype=complex)
    for name, a, *tail in gates:
        if not tail:
            g = reduce(np.kron, (one[name] if q == a else one["I"] for q in range(n)))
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
    assert np.allclose(u @ matrix(p) @ u.conj().T, matrix(out), atol=1e-12, rtol=0)


def main() -> None:
    """Validate all routes before writing deterministic references."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    rng = np.random.default_rng(7619)
    cases = []
    for name in M.ONE_QUBIT + M.TWO_QUBIT:
        for v in range(16):
            n = 1 if name in M.ONE_QUBIT else 2
            p = (v // 4, v % 2, (v // 2) % 2) if n == 1 else (v % 4, v % 4, v // 4)
            cases.append((n, [(name, 0)] if n == 1 else [(name, 0, 1)], p))
    for n in (2, 3, 4, 5, 6, 64, 65):
        for _ in range(2):
            gates = []
            for _ in range(12):
                name = str(rng.choice(M.ONE_QUBIT + M.TWO_QUBIT))
                qs = rng.choice(n, 1 if name in M.ONE_QUBIT else 2, replace=False)
                gates.append((name, *(int(q) for q in qs)))
            gates += [("CX", 0, n - 1), ("S", n - 1), ("SWAP", 0, n - 1)]
            p = M.parse_pauli("+i" + "".join(rng.choice(list("IXYZ"), n)))[1:]
            cases.append((n, gates, p))
    cases.append((1, [], (3, 1, 1)))
    rows = []
    for index, (n, gates, p) in enumerate(cases):
        back = index % 2 != 0
        effective = [(M.INVERSE_GATE[g[0]], *g[1:]) for g in reversed(gates)] if back else gates
        out = M.conjugate(n, M.run_circuit(n, effective), p)
        expected = M.pauli_text(n, *out)
        assert letters(n, effective, p) == expected, (n, effective, p)
        if n <= 4:
            dense(n, effective, p, out)
        function = "propagate_pauli_back" if back else "propagate_pauli"
        if index >= 144 or index % 16 < 4:
            rows.append((function, n, M.circuit_text(gates), M.pauli_text(n, *p), expected,
                         "MOS" if n <= 4 else "MS"))
    for function in ("propagate_pauli", "propagate_pauli_back"):
        rows.extend((function, 2, M.circuit_text([("S", 0), bad]), "+iYZ", "ERROR", "P")
                    for bad in (("H", 2), ("CX", 0, 0), ("CZ", 0, 2),
                                ("SWAP", 1, 1), ("X", 2**40)))
    header = ("# generator: tools/oracle/gen_propagate.py version 1; "
              f"Python {platform.python_version()}; "
              f"numpy {np.__version__}; S: exact letters (no sympy); date {args.date}; exact\n")
    (ROOT / "tests/data/propagate.tsv").write_text(
        header + "function\tn\tcircuit\tpauli\to\troute\n" + "".join(
            "\t".join(map(str, row)) + "\n" for row in rows), encoding="utf-8")


if __name__ == "__main__":
    main()
