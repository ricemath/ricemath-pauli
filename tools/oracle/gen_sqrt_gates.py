"""Generator of tests/data/sqrt_gates.tsv: the square-root gates SQRT_X, SQRT_Y and their adjoints.

Route O: numpy conjugation table of the one-qubit gate (images of X and Z).
Route S: the same table by exact Gaussian integers (the matrices times 2).
Route M: model.compose(n, start, tableau of the gate on q) of tools/oracle/model.py.
The run stops on a difference between routes.

Run: python3 -I tools/oracle/gen_sqrt_gates.py --date YYYY-MM-DD
"""

import argparse
import importlib.util
import platform
import sys
from pathlib import Path

import numpy as np

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
OUT = HERE.parent.parent / "tests" / "data" / "sqrt_gates.tsv"
SEED = 20261201
SX = [[1 + 1j, 1 - 1j], [1 - 1j, 1 + 1j]]
SY = [[1 + 1j, -1 - 1j], [1 + 1j, 1 + 1j]]
PAULIS = {
    "I": [[1, 0], [0, 1]],
    "X": [[0, 1], [1, 0]],
    "Y": [[0, -1j], [1j, 0]],
    "Z": [[1, 0], [0, -1]],
}
GATES = {
    "apply_sqrt_x": SX,
    "apply_sqrt_x_dag": [[v.conjugate() for v in col] for col in zip(*SX, strict=True)],
    "apply_sqrt_y": SY,
    "apply_sqrt_y_dag": [[v.conjugate() for v in col] for col in zip(*SY, strict=True)],
}
LETTER = {(0, 0): "I", (1, 0): "X", (1, 1): "Y", (0, 1): "Z"}
BITS = {v: k for k, v in LETTER.items()}


def load_model() -> object:
    """Load tools/oracle/model.py read-only."""
    spec = importlib.util.spec_from_file_location("model", HERE / "model.py")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def table_numpy(m2: list) -> dict:
    """Letter -> (letter, sign bit) of U P U^dagger by numpy (U = m2 / 2)."""
    u = np.array(m2, dtype=complex) / 2
    out = {}
    for name, p in PAULIS.items():
        r = u @ np.array(p, dtype=complex) @ u.conj().T
        for other, q in PAULIS.items():
            for sign in (1, -1):
                if np.allclose(r, sign * np.array(q, dtype=complex)):
                    out[name] = (other, int(sign < 0))
    assert len(out) == 4
    return out


def gmul(a: tuple, b: tuple) -> tuple:
    """Product of Gaussian integers (re, im)."""
    return (a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0])


def gmat(a: list, b: list) -> list:
    """Product of 2x2 matrices of Gaussian integers."""
    return [
        [
            tuple(sum(gmul(a[i][k], b[k][j])[c] for k in range(2)) for c in (0, 1))
            for j in range(2)
        ]
        for i in range(2)
    ]


def table_exact(m2: list) -> dict:
    """Return the same table by exact Gaussian integers: M P M^dagger = 4 (+-) letter."""
    m = [[(int(v.real), int(v.imag)) for v in row] for row in m2]
    md = [[(m[j][i][0], -m[j][i][1]) for j in range(2)] for i in range(2)]
    ints = {
        name: [[(int(v.real), int(v.imag)) for v in row] for row in p]
        for name, p in PAULIS.items()
    }
    out = {}
    for name, p in ints.items():
        r = gmat(gmat(m, p), md)
        for other, q in ints.items():
            for sign in (1, -1):
                if r == [[(4 * sign * v[0], 4 * sign * v[1]) for v in row] for row in q]:
                    out[name] = (other, int(sign < 0))
    assert len(out) == 4
    return out


def apply_table(table: dict, tab: list, q: int) -> list:
    """Conjugate each row (x, z, s) of the tableau at qubit q by the table."""
    out = []
    for x, z, s in tab:
        letter, flip = table[LETTER[((x >> q) & 1, (z >> q) & 1)]]
        a, b = BITS[letter]
        out.append(((x & ~(1 << q)) | (a << q), (z & ~(1 << q)) | (b << q), s ^ flip))
    return out


def gate_tableau(n: int, q: int, table: dict) -> list:
    """Return the tableau of the gate on qubit q, from the images of X and Z."""
    rows = []
    for j in range(2 * n):
        letter = "X" if j < n else "Z"
        if j % n == q:
            other, flip = table[letter]
            a, b = BITS[other]
            rows.append((a << q, b << q, flip))
        else:
            rows.append((1 << (j % n), 0, 0) if j < n else (0, 1 << (j % n), 0))
    return rows


def random_start(model: object, rng: np.random.Generator, n: int) -> list:
    """Return a valid tableau of n qubits from a random circuit."""
    t = model.identity(n)
    for _ in range(6 * n + 8):
        if n > 1 and rng.random() < 0.4:
            a, b = (int(v) for v in rng.choice(n, size=2, replace=False))
            t = model.apply_gate(t, (str(rng.choice(model.TWO_QUBIT)), a, b))
        else:
            t = model.apply_gate(t, (str(rng.choice(model.ONE_QUBIT)), int(rng.integers(n))))
    assert model.is_symplectic(n, t)
    return t


def main() -> None:
    """Write the file."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    date = ap.parse_args().date
    model = load_model()
    rng = np.random.default_rng(SEED)
    starts = []
    for n, count in ((1, 6), (2, 4), (4, 2), (65, 1)):
        for _ in range(count):
            q = 64 if n == 65 else int(rng.integers(n))
            starts.append((n, q, random_start(model, rng, n)))
    rows = []
    for name, m2 in GATES.items():
        to, ts = table_numpy(m2), table_exact(m2)
        assert to == ts, (name, to, ts)
        for n, q, start in starts:
            got = model.tableau_text(n, model.compose(n, start, gate_tableau(n, q, to)))
            route = "M"
            if n <= 4:
                o = model.tableau_text(n, apply_table(to, start, q))
                s = model.tableau_text(n, apply_table(ts, start, q))
                assert o == s == got, (name, n, q, o, s, got)
                route = "OSM"
            rows.append((name, n, q, model.tableau_text(n, start), got, route))
        base = model.tableau_text(2, starts[6][2])
        rows.append((name, 2, 2, base, "ERROR", "-"))
        rows.append((name, 2, 2**40, base, "ERROR", "-"))
    head = [
        (
            f"# generator: tools/oracle/gen_sqrt_gates.py 1.0; python {platform.python_version()}; "
            f"numpy {np.__version__}; date {date}; exact"
        ),
        f"# file: SQRT_X, SQRT_X_DAG, SQRT_Y, SQRT_Y_DAG after a tableau; {len(rows)} rows",
        "# values are exact: compare the text form; ERROR: the function must return an Err",
        "# o: the tableau of G C for the gate G on qubit q and the tableau C",
        "# route: O numpy table, S Gaussian integers, M model.compose; every route of a row agrees",
        "function\tn\tq\ttableau\to\troute",
    ]
    body = ["\t".join(str(v) for v in r) for r in rows]
    OUT.write_text("\n".join([*head, *body]) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
