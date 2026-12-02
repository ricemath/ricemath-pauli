"""Generate Pauli-to-Z circuits; verify against GF(2), numpy and exact sympy."""

import argparse
import importlib.util
import platform
from pathlib import Path
from types import ModuleType

import numpy as np
import sympy

ROOT = Path(__file__).resolve().parents[2]


def load(name: str) -> ModuleType:
    """Import an existing oracle without changing its sources."""
    spec = importlib.util.spec_from_file_location(name, ROOT / "tools" / "oracle" / f"{name}.py")
    assert spec is not None and spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def cases() -> list[str]:
    """Cover signs, letters, weights, random supports and word boundaries."""
    rng = np.random.default_rng(20261201)
    out = [sign + letter for sign in ("+", "-") for letter in "XYZ"]
    for n in range(2, 7):
        for sign in ("+", "-"):
            for letter in "XYZ":
                out.append(sign + letter * n)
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


def generate(date: str) -> None:
    """Write only generated exact reference values after independent checks."""
    model, dense = load("model"), load("dense")
    rows = [f"# generator gen_pauli_to_z.py version 1; Python {platform.python_version()}; "
            f"numpy {np.__version__}; sympy {sympy.__version__}; date {date}; exact",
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
                u = dense.circuit_unitary(n, gates)
                assert dense.decompose(u @ dense.pauli_matrix(text) @ u.conj().T, n) == want
                route += "O"
                u, scale = sympy.eye(1 << n), 1
                for gate in gates:
                    matrix, factor = dense.s_gate(n, gate)
                    u, scale = matrix * u, scale * factor
                assert u * dense.s_pauli(text) * u.H / scale == dense.s_pauli(want)
        rows.append(f"pauli_to_z_circuit\t{n}\t{text}\t{output}\t{route}")
    for n in (0, 1, 2, 64, 65, 16384, 16385):
        output = str(3 * n) if 1 <= n <= 16384 else "ERROR"
        rows.append(f"pauli_to_z_bound\t{n}\t-\t{output}\tS")
    (ROOT / "tests" / "data" / "pauli_to_z.tsv").write_text("\n".join(rows) + "\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    generate(parser.parse_args().date)
