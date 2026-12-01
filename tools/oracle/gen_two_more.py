"""Generator of tests/data/two_more.tsv: the reference rows of CY, ISWAP and ISWAP_DAG.

Route O: numpy matrices give the images of X and Z on the two qubits under conjugation.
Route S: the same by exact Gaussian integers in plain Python.
Route M: model.py composes the start tableau with the gate tableau on the qubits a, b.
The generator stops when two routes differ. Every value is exact.

Run: python -I tools/oracle/gen_two_more.py --date YYYY-MM-DD
"""

import argparse
import importlib.util
import itertools
import pathlib
import platform
import sys
from collections.abc import Callable, Iterator
from types import ModuleType

import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
OUT = HERE.parent.parent / "tests" / "data" / "two_more.tsv"
VERSION = "1.0"
SEED = 20261201


def load_model() -> ModuleType:
    """Load model.py read-only, with no bytecode file."""
    sys.dont_write_bytecode = True
    spec = importlib.util.spec_from_file_location("model", HERE / "model.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


model = load_model()

Matrix = list[list[tuple[int, int]]]  # entries are Gaussian integers (re, im)
Row = tuple[int, int, int]  # (x, z, s) of one tableau row

# The first qubit is the left factor of every matrix.
NIL, P1, M1, IM, MI = (0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)
LETTER = {
    "I": [[P1, NIL], [NIL, P1]],
    "X": [[NIL, P1], [P1, NIL]],
    "Y": [[NIL, MI], [IM, NIL]],
    "Z": [[P1, NIL], [NIL, M1]],
}
GATES = {
    "apply_cy": [
        [P1, NIL, NIL, NIL],
        [NIL, P1, NIL, NIL],
        [NIL, NIL, NIL, MI],
        [NIL, NIL, IM, NIL],
    ],
    "apply_iswap": [
        [P1, NIL, NIL, NIL],
        [NIL, NIL, IM, NIL],
        [NIL, IM, NIL, NIL],
        [NIL, NIL, NIL, P1],
    ],
    "apply_iswap_dag": [
        [P1, NIL, NIL, NIL],
        [NIL, NIL, MI, NIL],
        [NIL, MI, NIL, NIL],
        [NIL, NIL, NIL, P1],
    ],
}
GENERATORS = ("XI", "IX", "ZI", "IZ")  # the row order of a 2-qubit tableau


def exact_mul(a: Matrix, b: Matrix) -> Matrix:
    """Multiply two exact matrices."""
    out = []
    for row in a:
        line = []
        for col in zip(*b, strict=True):
            re = sum(x[0] * y[0] - x[1] * y[1] for x, y in zip(row, col, strict=True))
            im = sum(x[0] * y[1] + x[1] * y[0] for x, y in zip(row, col, strict=True))
            line.append((re, im))
        out.append(line)
    return out


def exact_kron(a: Matrix, b: Matrix) -> Matrix:
    """Kronecker product, a is the left factor."""
    return [
        [(x[0] * y[0] - x[1] * y[1], x[0] * y[1] + x[1] * y[0]) for x in ra for y in rb]
        for ra in a
        for rb in b
    ]


def exact_dagger(a: Matrix) -> Matrix:
    """Conjugate transpose."""
    return [[(v[0], -v[1]) for v in col] for col in zip(*a, strict=True)]


def dense(a: Matrix) -> np.ndarray:
    """Make the numpy form of an exact matrix."""
    return np.array([[complex(*v) for v in row] for row in a])


def find_image(image: object, strings: dict, same: Callable[..., bool]) -> Row:
    """Return (x, z, s) of the one signed 2-qubit Pauli string equal to image."""
    found = []
    for letters, matrix in strings.items():
        for sign, s in (("+", 0), ("-", 1)):
            if same(image, matrix, s):
                _, _, x, z = model.parse_pauli(sign + letters)
                found.append((x, z, s))
    if len(found) != 1:
        sys.exit(f"no single Pauli image: {found}")
    return found[0]


def table_numpy(gate: Matrix) -> list[Row]:
    """Route O: the conjugation table by numpy."""
    u = dense(gate)
    strings = {
        a + b: np.kron(dense(LETTER[a]), dense(LETTER[b]))
        for a, b in itertools.product(LETTER, repeat=2)
    }

    def same(image: np.ndarray, matrix: np.ndarray, s: int) -> bool:
        return np.array_equal(image, -matrix if s else matrix)

    return [find_image(u @ strings[g] @ u.conj().T, strings, same) for g in GENERATORS]


def table_exact(gate: Matrix) -> list[Row]:
    """Route S: the conjugation table by exact Gaussian integers."""
    strings = {
        a + b: exact_kron(LETTER[a], LETTER[b]) for a, b in itertools.product(LETTER, repeat=2)
    }

    def same(image: Matrix, matrix: Matrix, s: int) -> bool:
        k = -1 if s else 1
        return image == [[(k * v[0], k * v[1]) for v in row] for row in matrix]

    return [
        find_image(exact_mul(exact_mul(gate, strings[g]), exact_dagger(gate)), strings, same)
        for g in GENERATORS
    ]


def embed(n: int, table: list[Row], a: int, b: int) -> list[Row]:
    """Build the n-qubit tableau of the 2-qubit gate tableau on the qubits a, b."""
    t = model.identity(n)
    for row, (x, z, s) in zip((a, b, n + a, n + b), table, strict=True):
        wide_x = ((x & 1) << a) | ((x >> 1) << b)
        wide_z = ((z & 1) << a) | ((z >> 1) << b)
        t[row] = (wide_x, wide_z, s)
    return t


def equal_list(table: list[Row]) -> list[tuple]:
    """Search breadth first for a shortest list of H, S, SDG, CX, CZ, SWAP with this tableau."""
    gates = [(name, q) for name in ("H", "S", "SDG") for q in (0, 1)]
    gates += [("CX", 0, 1), ("CX", 1, 0), ("CZ", 0, 1), ("SWAP", 0, 1)]
    start = model.identity(2)
    seen = {tuple(start)}
    level = [(start, [])]
    while level:
        following = []
        for t, path in level:
            if t == table:
                return path
            for g in gates:
                u = model.apply_gate(t, g)
                if tuple(u) not in seen:
                    seen.add(tuple(u))
                    following.append((u, [*path, g]))
        level = following
    return sys.exit("no equal list")


def random_start(rng: np.random.Generator, n: int) -> list[Row]:
    """Make the tableau of a random H, S, CX circuit."""
    gates = []
    for _ in range(6 * n):
        name = ("H", "S", "CX")[int(rng.integers(3))]
        q, r = (int(v) for v in rng.choice(n, size=2, replace=False))
        gates.append((name, q, r) if name == "CX" else (name, q))
    return model.run_circuit(n, gates)


def cases(rng: np.random.Generator) -> Iterator[tuple]:
    """Yield (n, a, b, start tableau, is_error)."""
    for _ in range(6):
        start = random_start(rng, 2)
        yield 2, 0, 1, start, False
        yield 2, 1, 0, start, False
    yield 4, 0, 3, random_start(rng, 4), False
    yield 4, 2, 1, random_start(rng, 4), False
    yield 65, 64, 3, random_start(rng, 65), False
    for a, b in ((1, 1), (2, 0), (0, 2**40)):
        yield 2, a, b, random_start(rng, 2), True


def main() -> None:
    """Check the routes and write the file."""
    parser = argparse.ArgumentParser(description="Write tests/data/two_more.tsv.")
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    rng = np.random.default_rng(SEED)
    equal, rows = [], []
    for name, gate in GATES.items():
        table = table_numpy(gate)
        if table != table_exact(gate):
            sys.exit(f"{name}: route O and route S differ")
        path = equal_list(table)
        equal.append(f"# equal: {name} {model.circuit_text(path)}")
        for n, a, b, start, is_error in cases(rng):
            if is_error:
                out = "ERROR"
            else:
                result = model.compose(n, start, embed(n, table, a, b))
                other = start
                for g in path:
                    other = model.apply_gate(other, (g[0], *((a, b)[q] for q in g[1:])))
                if result != other or not model.is_symplectic(n, result):
                    sys.exit(f"{name} n={n} a={a} b={b}: route M differs")
                out = model.tableau_text(n, result)
            start_text = model.tableau_text(n, start)
            rows.append(f"{name}\t{n}\t{a}\t{b}\t{start_text}\t{out}\tOSM")
    header = [
        (
            f"# generator: tools/oracle/gen_two_more.py {VERSION}; "
            f"python {platform.python_version()}; numpy {np.__version__}; date {date}"
        ),
        f"# file: CY, ISWAP, ISWAP_DAG on a tableau; {len(rows)} rows; seed {SEED}",
        "# values are exact: compare the text form; ERROR: the function must return an Err",
        "# route: O numpy table, S exact Gaussian integers, M model.py compose",
        "# equal lists: gates in time order, qubit 0 is a and qubit 1 is b",
        *equal,
        "function\tn\ta\tb\ttableau\to\troute",
    ]
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join(header + rows) + "\n", encoding="utf-8")
    print(f"{OUT.name}: {len(rows)} rows")
    print("\n".join(equal))


if __name__ == "__main__":
    main()
