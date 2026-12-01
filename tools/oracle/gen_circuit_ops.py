"""Generate exact circuit-operation references with independent M, O and S checks."""

import argparse
import importlib.util
import platform
from collections.abc import Sequence
from pathlib import Path

import numpy as np

Gate = tuple[str, int] | tuple[str, int, int]

ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("model", ROOT / "tools/oracle/model.py")
M = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(M)


def inverse(gates: Sequence[Gate]) -> list[Gate]:
    """Reverse time order and invert each gate."""
    return [(M.INVERSE_GATE[g[0]], *g[1:]) for g in reversed(gates)]


def cancel(gates: Sequence[Gate]) -> list[Gate]:
    """Remove inverse pairs across disjoint intervening gates."""
    kept = []
    for g in gates:
        index = next((i for i in reversed(range(len(kept)))
                      if set(g[1:]) & set(kept[i][1:])), None)
        h = kept[index] if index is not None else None
        same = h == inverse([g])[0]
        symmetric = h and h[0] == g[0] and g[0] in ("CZ", "SWAP")
        if same or (symmetric and set(h[1:]) == set(g[1:])):
            kept.pop(index)
        else:
            kept.append(g)
    return kept


def unitary(n: int, gates: Sequence[Gate]) -> np.ndarray:
    """Route O: multiply dense NumPy gate matrices."""
    one = {"H": np.array([[1, 1], [1, -1]]) / np.sqrt(2),
           "S": np.diag([1, 1j]), "SDG": np.diag([1, -1j]),
           "X": np.array([[0, 1], [1, 0]]), "Y": np.array([[0, -1j], [1j, 0]]),
           "Z": np.diag([1, -1])}
    u = np.eye(2**n, dtype=complex)
    for name, *qs in gates:
        if name in one:
            g = np.ones((1, 1))
            for q in range(n):
                g = np.kron(g, one[name] if q == qs[0] else np.eye(2))
        else:
            a, b = (1 << (n - 1 - q) for q in qs)
            g = np.zeros_like(u)
            for j in range(2**n):
                k, sign = j, 1
                if name == "CX" and j & a:
                    k ^= b
                if name == "SWAP" and bool(j & a) != bool(j & b):
                    k ^= a | b
                if name == "CZ" and j & a and j & b:
                    sign = -1
                g[k, j] = sign
        u = g @ u
    return u


def targets_for(gate: Gate, j: int) -> list[tuple[int, int]]:
    """Return basis destinations and powers of i for one scaled gate."""
    name, *qs = gate
    a = 1 << qs[0]
    k, phase = j, 0
    if name in ("X", "Y"):
        k ^= a
    if name == "Y":
        phase = 3 if j & a else 1
    if name == "Z" and j & a:
        phase = 2
    if name in ("S", "SDG") and j & a:
        phase = 1 if name == "S" else 3
    if len(qs) == 2:
        b = 1 << qs[1]
        if name == "CX" and j & a:
            k ^= b
        if name == "CZ" and j & a and j & b:
            phase = 2
        if name == "SWAP" and bool(j & a) != bool(j & b):
            k ^= a | b
    targets = [(k, phase)]
    if name == "H":
        targets = [(j & ~a, 0), (j | a, 2 if j & a else 0)]
    return targets


def exact_identity(n: int, gates: Sequence[Gate]) -> None:
    """Route S: Gaussian integer amplitudes, with each H scaled by sqrt(2)."""
    size, hs = 2**n, 0
    rows = [[(int(i == j), 0) for j in range(size)] for i in range(size)]
    for gate in gates:
        old = rows
        rows = [[(0, 0)] * size for _ in range(size)]
        hs += gate[0] == "H"
        for j in range(size):
            targets = targets_for(gate, j)
            for target, power in targets:
                for col, (r, i) in enumerate(old[j]):
                    dr, di = ((r, i), (-i, r), (-r, -i), (i, -r))[power]
                    x, y = rows[target][col]
                    rows[target][col] = (x + dr, y + di)
    value = rows[0][0]
    assert value[0] ** 2 + value[1] ** 2 == 2**hs
    assert all(v == (value if i == j else (0, 0))
               for i, row in enumerate(rows) for j, v in enumerate(row))


def cases(rng: np.random.Generator) -> list[tuple[str, int, list[Gate]]]:
    """Cover empty, nested, blocked, symmetric, disjoint and random circuits."""
    singles = [(name, 0) for name in M.ONE_QUBIT]
    pairs = [(name, 0, 1) for name in M.TWO_QUBIT]
    inversions = [(1, [])] + [(2, [g]) for g in singles + pairs]
    inversions += [(n, random_gates(rng, n, 12)) for n in (1, 2, 3, 4, 65)]
    cancellations = [(1, []), (1, [("H", 0), ("S", 0), ("SDG", 0), ("H", 0)]),
                     (1, [("S", 0), ("S", 0)]), (2, [("CX", 0, 1), ("CX", 1, 0)])]
    for g in singles + pairs:
        cancellations.append((2, [g, *inverse([g])]))
        cancellations.append((3, [g, ("Y", 2), *inverse([g])]))
    cancellations += [(2, [(name, 0, 1), (name, 1, 0)]) for name in ("CZ", "SWAP")]
    cancellations += [(n, random_gates(rng, n, 16)) for n in (2, 3, 4, 65) for _ in range(4)]
    cancellations[-1] = (65, [("CZ", 0, 64), ("X", 1), ("CZ", 64, 0)])
    cancellations[-16] = (2, [("CX", 0, 1), ("H", 1), ("CX", 0, 1)])
    return [("invert_circuit", n, g) for n, g in inversions] + [
        ("cancel_inverse_pairs", n, g) for n, g in cancellations]


def random_gates(rng: np.random.Generator, n: int, length: int) -> list[Gate]:
    """Draw gates reproducibly, inserting inverse pairs in random lists."""
    out = []
    for _ in range(length):
        name = str(rng.choice(M.ONE_QUBIT + (M.TWO_QUBIT if n > 1 else ())))
        qs = tuple(int(q) for q in rng.choice(n, 1 if name in M.ONE_QUBIT else 2, replace=False))
        g = (name, *qs)
        out += [g, *inverse([g])] if rng.integers(3) == 0 else [g]
    return out


def main() -> None:
    """Validate every generated row before writing the reference file."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    rows = []
    for function, n, gates in cases(np.random.default_rng(9544)):
        out = inverse(gates) if function == "invert_circuit" else cancel(gates)
        combined = gates + (out if function == "invert_circuit" else inverse(out))
        assert M.run_circuit(n, combined) == M.identity(n)
        route = "M"
        if n <= 4:
            u = unitary(n, combined)
            assert np.allclose(u, u[0, 0] * np.eye(2**n), atol=1e-12, rtol=0)
            route += "O"
        if n <= 2:
            exact_identity(n, combined)
            route += "S"
        rows.append((function, n, M.circuit_text(gates), M.circuit_text(out), route))
    for function, n, gates in [
        ("invert_circuit", 1, [("H", 0), ("S", 1)]),
        ("invert_circuit", 2, [("CX", 0, 0)]),
        ("cancel_inverse_pairs", 1, [("H", 0), ("H", 0), ("Z", 1)]),
        ("cancel_inverse_pairs", 2, [("SWAP", 1, 1)]),
        ("cancel_inverse_pairs", 2, [("CX", 0, 2**40)]),
    ]:
        rows.append((function, n, M.circuit_text(gates), "ERROR", "P"))
    header = (f"# generator: tools/oracle/gen_circuit_ops.py version 1; "
              f"Python {platform.python_version()}; numpy {np.__version__}; "
              f"S: Gaussian integers (no sympy); date {args.date}; exact\n")
    path = ROOT / "tests/data/circuit_ops.tsv"
    path.parent.mkdir(exist_ok=True)
    path.write_text(header + "function\tn\tcircuit\to\troute\n" + "".join(
        "\t".join(map(str, row)) + "\n" for row in rows), encoding="utf-8")


if __name__ == "__main__":
    main()
