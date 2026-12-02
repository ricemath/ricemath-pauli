"""Generate Pauli-to-Z circuits; verify against GF(2), numpy and the stated method."""

import argparse
import importlib.util
import platform
from pathlib import Path
from types import ModuleType

import numpy as np

ROOT = Path(__file__).resolve().parents[2]


def load(name: str) -> ModuleType:
    """Import an existing oracle without changing its sources."""
    spec = importlib.util.spec_from_file_location(name, ROOT / "tools" / "oracle" / f"{name}.py")
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def cases() -> list[str]:
    """Cover signs, letters, weights, random supports and word boundaries."""
    rng = np.random.default_rng(20261201)
    out = [sign + letter for sign in ("+", "-") for letter in "XYZ"]
    for n in range(2, 7):
        for sign in ("+", "-"):
            out.extend(sign + letter * n for letter in "XYZ")
    for n in (2, 3, 4, 6, 64, 65):
        for _ in range(4):
            letters = rng.choice(list("IXYZ"), n).tolist()
            letters[-1] = "Y"
            out.append(str(rng.choice(["+", "-"])) + "".join(letters))
    out.extend(["+" + "I" * 64 + "X", "-" + "Y" * 65, "+" + "Z" * 65])
    out.extend(sign + letter for sign in ("+i", "-i") for letter in "IXYZ")
    out.extend(["+I", "-I", "+" + "I" * 65])
    return out


def circuit(text: str) -> tuple[list[tuple], int]:
    """Route S: construct the exact gate text from the stated method."""
    letters = text[1:]
    support = [q for q, c in enumerate(letters) if c != "I"]
    target = support[0]
    gates = []
    for q in support:
        if letters[q] == "Y":
            gates.append(("SDG", q))
        if letters[q] in "XY":
            gates.append(("H", q))
    gates.extend(("CX", q, target) for q in support[1:])
    if text[0] == "-":
        gates.append(("X", target))
    assert len(gates) <= 3 * len(support)
    return gates, target


def pauli_matrix(text: str) -> np.ndarray:
    """Build the independent dense matrix with qubit zero leftmost."""
    one = {"I": np.eye(2), "X": np.array([[0, 1], [1, 0]]),
           "Y": np.array([[0, -1j], [1j, 0]]), "Z": np.diag([1, -1])}
    result = np.array([[1 if text[0] == "+" else -1]])
    for c in text[1:]:
        result = np.kron(result, one[c])
    return result


def gate_matrix(n: int, gate: tuple) -> np.ndarray:
    """Construct the unitary independently of the GF(2) model."""
    name, q, *other = gate
    if name == "CX":
        out = np.zeros((1 << n, 1 << n))
        for i in range(1 << n):
            out[i ^ (((i >> (n - 1 - q)) & 1) << (n - 1 - other[0])), i] = 1
        return out
    local = {"H": np.array([[1, 1], [1, -1]]) / np.sqrt(2),
             "SDG": np.diag([1, -1j]), "X": np.array([[0, 1], [1, 0]])}[name]
    out = np.eye(1)
    for k in range(n):
        out = np.kron(out, local if k == q else np.eye(2))
    return out


def generate(date: str) -> None:
    """Write only generated exact reference values after independent checks."""
    model = load("model")
    rows = [(f"# generator gen_pauli_to_z.py version 1; Python {platform.python_version()}; "
            f"numpy {np.__version__}; sympy not used (route S is method text); date {date}; exact"),
            "function\tn\tpauli\to\troute"]
    for text in cases():
        n, phase, x, z = model.parse_pauli(text)
        output, route = "ERROR", "S"
        if phase % 2 == 0 and x | z:
            gates, target = circuit(text)
            tableau = model.run_circuit(n, gates)
            assert model.conjugate(n, tableau, (phase, x, z)) == (0, 0, 1 << target)
            output, route = f"{model.circuit_text(gates)}|{target}", "SM"
            if n <= 4:
                want = "+" + "I" * target + "Z" + "I" * (n - target - 1)
                matrix = pauli_matrix(text)
                for gate in gates:
                    u = gate_matrix(n, gate)
                    matrix = u @ matrix @ u.conj().T
                assert np.allclose(matrix, pauli_matrix(want), rtol=0, atol=1e-12)
                route += "O"
        rows.append(f"pauli_to_z_circuit\t{n}\t{text}\t{output}\t{route}")
    for n in (0, 1, 2, 64, 65, 16384, 16385):
        output = str(3 * n) if 1 <= n <= 16384 else "ERROR"
        rows.append(f"pauli_to_z_bound\t{n}\t-\t{output}\tS")
    (ROOT / "tests" / "data" / "pauli_to_z.tsv").write_text("\n".join(rows) + "\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    generate(parser.parse_args().date)
