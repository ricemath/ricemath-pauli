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
if SPEC is None or SPEC.loader is None:
    msg = "Cannot load the circuit model"
    raise ImportError(msg)
M = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(M)


def transform(gates: Sequence[Gate], *, invert: bool) -> list[Gate]:
    """Invert a circuit or remove inverse pairs across disjoint gates."""
    if invert:
        return [(M.INVERSE_GATE[g[0]], g[1]) if len(g) == 2 else
                (M.INVERSE_GATE[g[0]], g[1], g[2]) for g in reversed(gates)]
    kept: list[Gate] = []
    for g in gates:
        index = next((i for i in reversed(range(len(kept)))
                      if set(g[1:]) & set(kept[i][1:])), None)
        if index is not None:
            h = kept[index]
            same = h[0] == M.INVERSE_GATE[g[0]] and h[1:] == g[1:]
            symmetric = h[0] == g[0] and g[0] in ("CZ", "SWAP")
            if same or (symmetric and set(h[1:]) == set(g[1:])):
                kept.pop(index)
                continue
        kept.append(g)
    return kept


def verify(n: int, gates: Sequence[Gate]) -> str:
    """Check identity via M, dense NumPy O and exact Gaussian integer S."""
    assert M.run_circuit(n, gates) == M.identity(n)
    if n > 4:
        return "M"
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
    assert np.allclose(u, u[0, 0] * np.eye(2**n), atol=1e-12, rtol=0)
    if n > 2:
        return "MO"
    size, hs = 2**n, 0
    rows = [[(int(i == j), 0) for j in range(size)] for i in range(size)]
    for gate in gates:
        old = rows
        rows = [[(0, 0)] * size for _ in range(size)]
        hs += gate[0] == "H"
        for j in range(size):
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
            for target, power in targets:
                for col, (r, i) in enumerate(old[j]):
                    dr, di = ((r, i), (-i, r), (-r, -i), (i, -r))[power]
                    x, y = rows[target][col]
                    rows[target][col] = (x + dr, y + di)
    value = rows[0][0]
    assert value[0] ** 2 + value[1] ** 2 == 2**hs
    assert all(v == (value if i == j else (0, 0))
               for i, row in enumerate(rows) for j, v in enumerate(row))

    return "MOS"


def main() -> None:
    """Generate and validate every row before writing the reference file."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    rng = np.random.default_rng(9544)
    singles: list[Gate] = [(name, 0) for name in M.ONE_QUBIT]
    pairs: list[Gate] = [(name, 0, 1) for name in M.TWO_QUBIT]
    inversions = [(1, [])] + [(2, [g]) for g in singles + pairs]
    inversions += [(n, random_gates(rng, n, 12)) for n in (1, 2, 3, 4, 65)]
    cancellations = [(1, []), (1, [("H", 0), ("S", 0), ("SDG", 0), ("H", 0)]),
                     (1, [("S", 0), ("S", 0)]), (2, [("CX", 0, 1), ("CX", 1, 0)])]
    for g in singles + pairs:
        cancellations.extend(((2, [g, *transform([g], invert=True)]),
                              (3, [g, ("Y", 2), *transform([g], invert=True)])))
    cancellations += [(2, [(name, 0, 1), (name, 1, 0)]) for name in ("CZ", "SWAP")]
    cancellations += [(n, random_gates(rng, n, 16)) for n in (2, 3, 4, 65) for _ in range(4)]
    cancellations[-1] = (65, [("CZ", 0, 64), ("X", 1), ("CZ", 64, 0)])
    cancellations[-16] = (2, [("CX", 0, 1), ("H", 1), ("CX", 0, 1)])
    cases = [("invert_circuit", n, g) for n, g in inversions] + [
        ("cancel_inverse_pairs", n, g) for n, g in cancellations]
    rows = []
    for function, n, gates in cases:
        out = transform(gates, invert=function == "invert_circuit")
        combined = gates + (out if function == "invert_circuit" else transform(out, invert=True))
        route = verify(n, combined)
        rows.append((function, n, M.circuit_text(gates), M.circuit_text(out), route))
    for function, n, gates in (
        ("invert_circuit", 1, [("H", 0), ("S", 1)]),
        ("invert_circuit", 2, [("CX", 0, 0)]),
        ("cancel_inverse_pairs", 1, [("H", 0), ("H", 0), ("Z", 1)]),
        ("cancel_inverse_pairs", 2, [("SWAP", 1, 1)]),
        ("cancel_inverse_pairs", 2, [("CX", 0, 2**40)]),
    ):
        rows.append((function, n, M.circuit_text(gates), "ERROR", "P"))
    header = (f"# generator: tools/oracle/gen_circuit_ops.py version 1; "
              f"Python {platform.python_version()}; numpy {np.__version__}; "
              f"S: Gaussian integers (no sympy); date {args.date}; exact\n")
    path = ROOT / "tests/data/circuit_ops.tsv"
    path.parent.mkdir(exist_ok=True)
    path.write_text(header + "function\tn\tcircuit\to\troute\n" + "".join(
        "\t".join(map(str, row)) + "\n" for row in rows), encoding="utf-8")


def random_gates(rng: np.random.Generator, n: int, length: int) -> list[Gate]:
    """Draw gates reproducibly, inserting inverse pairs in random lists."""
    out = []
    for _ in range(length):
        name = str(rng.choice(M.ONE_QUBIT + (M.TWO_QUBIT if n > 1 else ())))
        qs = tuple(int(q) for q in rng.choice(n, 1 if name in M.ONE_QUBIT else 2, replace=False))
        g: Gate = (name, qs[0]) if len(qs) == 1 else (name, qs[0], qs[1])
        out += [g, *transform([g], invert=True)] if rng.integers(3) == 0 else [g]
    return out


if __name__ == "__main__":
    main()
