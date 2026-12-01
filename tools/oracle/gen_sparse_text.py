"""Generate exact sparse text cases; route M uses only the repository model."""

import argparse
import importlib.util
import platform
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location("model", ROOT / "tools/oracle/model.py")
assert spec is not None
assert spec.loader is not None
M = importlib.util.module_from_spec(spec)
spec.loader.exec_module(M)
SIGNS = ("+", "+i", "-", "-i")
MATRICES = tuple(np.array(a, dtype=complex) for a in (
    [[1, 0], [0, 1]], [[0, 1], [1, 0]], [[0, -1j], [1j, 0]], [[1, 0], [0, -1]],
))


def tensor(letters: str) -> np.ndarray:
    """Build a dense tensor product independently of the GF(2) model."""
    out = np.ones((1, 1), dtype=complex)
    for letter in letters:
        out = np.kron(out, MATRICES["IXYZ".index(letter)])
    return out


def generate() -> list[tuple]:
    """Check accepted forms by M/O and enumerate refused forms by hand rules S."""
    rng = np.random.default_rng(20261201)
    cases = [(1, sign + body) for sign in (*SIGNS, "i", "") for body in ("I", "X0", "Y0", "Z0")]
    cases += [(n, body) for n, body in ((64, "X63"), (65, "-iX0*Z63*Y64"),
                                      (16384, "+Y16383"), (16384, "I"))]
    for n in (2, 3, 4, 64, 65):
        indices = sorted(rng.choice(n, size=min(n, 3), replace=False))
        cases.append((n, SIGNS[int(rng.integers(4))] + "*".join(
            f'{rng.choice(list("XYZ"))}{q}' for q in indices)))
    rows = []
    for n, text in cases:
        sign = next((s for s in ("+i", "-i", "+", "-", "i") if text.startswith(s)), "")
        phase = {"": 0, "+": 0, "i": 1, "+i": 1, "-": 2, "-i": 3}[sign]
        body = text[len(sign):]
        factors = [] if body == "I" else [(f[0], int(f[1:])) for f in body.split("*")]
        letters = ["I"] * n
        for letter, q in factors:
            letters[q] = letter
        dense = SIGNS[phase] + "".join(letters)
        parsed = M.parse_pauli(dense)
        assert parsed[0] == n
        assert M.pauli_text(*parsed) == dense
        route = "M"
        if n <= 4:
            product = np.eye(2**n, dtype=complex) * (1j**phase)
            for letter, q in factors:
                product = product @ tensor("I" * q + letter + "I" * (n - q - 1))
            assert np.array_equal(product, (1j**phase) * tensor("".join(letters)))
            route += "O"
        canonical = SIGNS[phase] + ("*".join(f"{a}{q}" for a, q in factors) or "I")
        rows.extend((("parse_pauli_sparse", n, text, dense, route),
                     ("write_pauli_sparse", n, dense, canonical, route)))
    # Each refused form violates the grammar, range, or strict index order (route S).
    bad = [(1, s) for s in ("", "+", "-i", "x0", " X0", "X0 ", "I*X0", "X0*X0",
                            "X01", "X", "X-1", "X0*", "X0**Y1", "X0I", "I0", "Xé")]
    bad += [(6, "X5*X3"), (64, "X64"), (0, "I"), (16385, "I"),
            (65, "X9999999999999999999999999999999999999999")]
    return [*rows, *(("parse_pauli_sparse", n, s, "ERROR", "S") for n, s in bad)]


def main() -> None:
    """Write the deterministic table with an explicit generation date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    header = ("# generator: tools/oracle/gen_sparse_text.py 1.0; "
              f"python {platform.python_version()}; "
              f"numpy {np.__version__}; sympy unused; date {args.date}\n# values are exact\n")
    rows = generate()
    (ROOT / "tests/data/sparse_text.tsv").write_text(
        header + "function\tn\tinput\to\troute\n" +
        "".join("\t".join(map(str, row)) + "\n" for row in rows), encoding="utf-8")


if __name__ == "__main__":
    main()
