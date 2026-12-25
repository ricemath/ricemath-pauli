"""Generator of tests/data/state_measure.tsv: reference rows of stabilizer states and measurement.

Route O: dense complex state vectors in numpy (up to 4 qubits), with its own matrices. The
generator shares no code with the crate and does not use model.py. For each circuit it gives the
state |psi> = U|0>; for each operation the probabilities of the outcomes
(p(+1) = <psi|(I+P)/2|psi>), and the full list of signed Pauli strings that stabilize the state
after the measurement (exactly 2^n of them, checked). A test checks that the stabilizer rows of
the crate are all in that list; n independent rows in a group of 2^n elements are the group.

Run: python -I tools/oracle/gen_state_measure.py --date YYYY-MM-DD
"""

import argparse
import itertools
import pathlib
import platform
from collections.abc import Sequence
from typing import TypeVar

import numpy as np

Gate = tuple[str | int, ...]
T = TypeVar("T")

HERE = pathlib.Path(__file__).resolve().parent
OUT = HERE.parent.parent / "tests" / "data" / "state_measure.tsv"
VERSION = "1.0"
SEED = 20261224


I2 = np.eye(2, dtype=complex)
MATS = {
    "I": I2,
    "X": np.array([[0, 1], [1, 0]], dtype=complex),
    "Y": np.array([[0, -1j], [1j, 0]], dtype=complex),
    "Z": np.array([[1, 0], [0, -1]], dtype=complex),
    "H": np.array([[1, 1], [1, -1]], dtype=complex) / np.sqrt(2),
    "S": np.array([[1, 0], [0, 1j]], dtype=complex),
    "SDG": np.array([[1, 0], [0, -1j]], dtype=complex),
}


def kron_all(ms: list[np.ndarray]) -> np.ndarray:
    """Kronecker product, qubit 0 leftmost (the most significant bit of an index)."""
    out = np.eye(1, dtype=complex)
    for m in ms:
        out = np.kron(out, m)
    return out


def pauli_matrix(text: str) -> np.ndarray:
    """Matrix of a signed Pauli string text such as -XZI."""
    sign = -1 if text[0] == "-" else 1
    return sign * kron_all([MATS[c] for c in text[1:]])


def gate_matrix(n: int, g: Gate) -> np.ndarray:
    """Matrix of a gate on n qubits."""
    if g[0] in MATS:
        return kron_all([MATS[g[0]] if q == g[1] else I2 for q in range(n)])
    d = 1 << n
    u = np.zeros((d, d), dtype=complex)
    a, b = int(g[1]), int(g[2])
    for i in range(d):
        ba, bb = (i >> (n - 1 - a)) & 1, (i >> (n - 1 - b)) & 1
        if g[0] == "CX":
            u[i ^ (ba << (n - 1 - b)), i] = 1
        elif g[0] == "CZ":
            u[i, i] = -1 if ba and bb else 1
        else:
            j = i & ~(1 << (n - 1 - a)) & ~(1 << (n - 1 - b))
            u[j | (bb << (n - 1 - a)) | (ba << (n - 1 - b)), i] = 1
    return u


def run_state(n: int, gates: list[Gate]) -> np.ndarray:
    """State vector U|0...0>."""
    psi = np.zeros(1 << n, dtype=complex)
    psi[0] = 1
    for g in gates:
        psi = gate_matrix(n, g) @ psi
    return psi


ONE_Q = ["H", "S", "SDG", "X", "Y", "Z"]
TWO_Q = ["CX", "CZ", "SWAP"]


def random_gates(rng: "Lcg", n: int, depth: int) -> list[Gate]:
    """Return a random gate list on n qubits."""
    gates = []
    for _ in range(depth):
        if n >= 2 and rng.below(10) < 4:
            a = rng.below(n)
            b = (a + 1 + rng.below(n - 1)) % n
            gates.append((rng.choice(TWO_Q), a, b))
        else:
            gates.append((rng.choice(ONE_Q), rng.below(n)))
    return gates


def gate_text(g: Gate) -> str:
    """Text of one gate."""
    return " ".join(str(v) for v in g)


def circuit_text(gates: list[Gate]) -> str:
    """Text of a gate list."""
    return ";".join(gate_text(g) for g in gates) if gates else "-"


def pauli_text(n: int, rng: "Lcg") -> str:
    """Return a random Hermitian signed Pauli string text."""
    return rng.choice("+-") + "".join(rng.choice("IXYZ") for _ in range(n))


def expect(psi: np.ndarray, text: str) -> float:
    """Return <psi|P|psi> as a real number for a Hermitian string."""
    v = np.vdot(psi, pauli_matrix(text) @ psi)
    assert abs(v.imag) < 1e-9
    return float(v.real)


def stabilizer_group(n: int, psi: np.ndarray) -> list[str]:
    """Return all signed Pauli strings with <P> = +1 on psi; there must be 2^n."""
    out = []
    for letters in itertools.product("IXYZ", repeat=n):
        for sign in "+-":
            text = sign + "".join(letters)
            if abs(expect(psi, text) - 1) < 1e-9:
                out.append(text)
    assert len(out) == 1 << n, (n, len(out))
    return out


def project(psi: np.ndarray, text: str, outcome: int) -> tuple[np.ndarray, float]:
    """Return the normalized state after the outcome (0: +1, 1: -1) of P, and its probability."""
    d = len(psi)
    m = pauli_matrix(text)
    proj = (np.eye(d) + (-1 if outcome else 1) * m) / 2
    out = proj @ psi
    p = float(np.vdot(out, out).real)
    return (out / np.sqrt(p) if p > 1e-12 else out), p


Case = tuple[int, list[Gate], np.ndarray]  # qubits, circuit, state vector


def row(fields: list[object], group: list[str] | None) -> str:
    """One tab separated data row: kind n circuit arg bit outcome random prob, then the group."""
    return "\t".join([*(str(f) for f in fields), ",".join(group) if group else "-"])


def measure_rows(case: Case, kind: str, text: str, q: int, rows: list[str]) -> None:
    """Add the rows of measuring the string text (Z_q for kind z and reset)."""
    n, gates, psi = case
    p0 = project(psi, text, 0)[1]
    for bit in (0, 1):
        if 1e-9 < p0 < 1 - 1e-9:
            assert abs(p0 - 0.5) < 1e-9
            outcome, rnd, prob = bit, 1, "1/2"
        else:
            outcome, rnd, prob = (0 if p0 > 0.5 else 1), 0, "1"
        post, _ = project(psi, text, outcome)
        if kind == "reset" and outcome == 1:
            post = gate_matrix(n, ("X", q)) @ post
        arg = text if kind != "reset" else str(q)
        fields = [kind, n, circuit_text(gates), arg, bit, outcome, rnd, prob]
        rows.append(row(fields, stabilizer_group(n, post)))


class Lcg:
    """A small seeded generator (64-bit linear congruential, high bits), written here."""

    def __init__(self, seed: int) -> None:
        """Start from the seed."""
        self.state = seed

    def below(self, m: int) -> int:
        """Return an integer in 0..m-1."""
        self.state = (self.state * 6364136223846793005 + 1442695040888963407) % (1 << 64)
        return (self.state >> 33) % m

    def choice(self, items: Sequence[T]) -> T:
        """Return one item."""
        return items[self.below(len(items))]


def build(rng: "Lcg") -> list[str]:
    """Build all data rows."""
    rows = []
    fixed = [
        (2, [("H", 0), ("CX", 0, 1)]),
        (3, [("H", 0), ("CX", 0, 1), ("CX", 1, 2)]),
        (4, [("H", 0), ("CX", 0, 1), ("CX", 1, 2), ("CX", 2, 3)]),
    ]
    cases = fixed.copy()
    for n in (1, 2, 3, 4):
        cases.extend((n, random_gates(rng, n, [0, 1, 3, 6, 10, 14][k % 6])) for k in range(18))
    for n, gates in cases:
        psi = run_state(n, gates)
        case = (n, gates, psi)
        for q in range(n):
            measure_rows(case, "z", "+" + "I" * q + "Z" + "I" * (n - q - 1), q, rows)
        for q in range(n):
            text = "+" + "I" * q + "Z" + "I" * (n - q - 1)
            measure_rows(case, "reset", text, q, rows)
        for _ in range(3):
            text = pauli_text(n, rng)
            measure_rows(case, "pauli", text, 0, rows)
            val = round(expect(psi, text))
            assert abs(expect(psi, text) - val) < 1e-9
            rows.append(row(["expect", n, circuit_text(gates), text, 0, val, 0, "-"], None))
        rows.append(
            row(["group", n, circuit_text(gates), "-", 0, 0, 0, "-"], stabilizer_group(n, psi))
        )
    return rows


def main() -> None:
    """Write the data file."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    args = ap.parse_args()
    rows = build(Lcg(SEED))
    header = [
        (
            f"# generator: tools/oracle/gen_state_measure.py {VERSION}; "
            f"python {platform.python_version()}; numpy {np.__version__}; date {args.date}"
        ),
        f"# file: stabilizer states and measurement; {len(rows)} rows; seed {SEED}",
        "# columns: kind(z|pauli|reset|expect|group) n circuit arg bit outcome random prob group",
        "# route: O dense state vectors in numpy; group = all 2^n signed Paulis with <P> = +1",
        "# after the operation (reset: after Z_q measure and X if -1); expect: outcome is -1, 0, 1",
        "# circuit: gates in time order, text H 0;CX 0 1; outcome 1 is the eigenvalue -1",
    ]
    OUT.write_text("\n".join(header + rows) + "\n", encoding="utf-8")
    print(f"{len(rows)} rows")


if __name__ == "__main__":
    main()
