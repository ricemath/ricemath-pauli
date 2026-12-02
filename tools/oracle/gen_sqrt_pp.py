"""Generate exact Pauli-pair square-root rows; compare all 16 images by routes O/S."""
import argparse
import importlib.util
import itertools
import platform
import sys
from collections.abc import Iterator
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("two_more", HERE / "gen_two_more.py")
if spec is None or spec.loader is None:
    message = "Cannot load the two-qubit oracle"
    raise ImportError(message)
ref = importlib.util.module_from_spec(spec)
spec.loader.exec_module(ref)
model = ref.model


def scaled(matrix: list, factor: int) -> list:
    """Scale a Gaussian-integer matrix without floating point."""
    return [[(factor * x, factor * y) for x, y in row] for row in matrix]


def table(p: str, *, dag: bool) -> dict[str, tuple[int, int, int]]:
    """Compare numpy conjugation with scaled Gaussian-integer matrix products."""
    identity = ref.exact_kron(ref.LETTER["I"], ref.LETTER["I"])
    pair = ref.exact_kron(ref.LETTER[p], ref.LETTER[p])
    sign = -1 if dag else 1
    # V = 2 U = (1 + i) I + (1 - i) PP; conjugate for the adjoint.
    v = [[(x[0] + y[0], sign * (x[0] - y[0]))
          for x, y in zip(ra, rb, strict=True)]
         for ra, rb in zip(identity, pair, strict=True)]
    u = ((1 + sign * 1j) * np.eye(4) + (1 - sign * 1j) * ref.dense(pair)) / 2
    strings = {a + b: ref.exact_kron(ref.LETTER[a], ref.LETTER[b])
               for a, b in itertools.product(ref.LETTER, repeat=2)}
    result = {}
    for letters, matrix in strings.items():
        exact = ref.exact_mul(ref.exact_mul(v, matrix), ref.exact_dagger(v))
        result[letters] = ref.find_image(exact, strings,
                           lambda image, m, s: image == scaled(m, 4 * (-1)**s))
        if not np.array_equal(4 * (u @ ref.dense(matrix) @ u.conj().T), ref.dense(exact)):
            sys.exit(f"{p} dag={dag} {letters}: O and S differ")
    return result


def cases(rng: np.random.Generator) -> Iterator[tuple]:
    """Yield identity, seeded random and invalid cases, in reference row order."""
    for n in (2, 3):
        yield n, 0, 1, model.identity(n)
        yield n, 1, 0, ref.random_start(rng, n)
    for a, b in ((0, 63), (63, 64)):
        for start in (model.identity(65), ref.random_start(rng, 65)):
            yield 65, a, b, start
    for a, b in ((0, 0), (2, 0), (0, 2**40)):
        yield 2, a, b, ref.random_start(rng, 2)


def main() -> None:
    """Write only the new reference data file, after both routes agree."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    rng = np.random.default_rng(20261201)
    rows = []
    for p, dag in itertools.product("XYZ", (False, True)):
        images = table(p, dag=dag)
        name = f"apply_sqrt_{p.lower() * 2}" + ("_dag" if dag else "")
        for n, a, b, start in cases(rng):
            out = "ERROR"
            if a != b and max(a, b) < n:
                generators = [images[g] for g in ref.GENERATORS]
                out = model.tableau_text(n, model.compose(n, start, ref.embed(n, generators, a, b)))
            rows.append(f"{name}\t{n}\t{a}\t{b}\t{model.tableau_text(n, start)}\t{out}\tOS")
    header = [(f"# generator: tools/oracle/gen_sqrt_pp.py 1.0; python {platform.python_version()}; "
               f"numpy {np.__version__}; date {date}"),
              "# exact text; O numpy, S exact Gaussian integers; seed 20261201; 66 rows",
              "function\tn\ta\tb\ttableau\to\troute"]
    out_path = HERE.parent.parent / "tests/data/sqrt_pp.tsv"
    out_path.write_text("\n".join(header + rows) + "\n", encoding="utf-8")
    print(f"sqrt_pp.tsv: {len(rows)} rows; all 16 local Pauli images agree")


if __name__ == "__main__":
    main()
