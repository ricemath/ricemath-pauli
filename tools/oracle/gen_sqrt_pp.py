"""Generate exact Pauli-pair square-root rows; compare all 16 images by routes O/S.

Run: python -I tools/oracle/gen_sqrt_pp.py --date YYYY-MM-DD
"""
import argparse
import importlib.util
import itertools
import platform
import sys

import numpy as np

sys.dont_write_bytecode = True
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("two_more", HERE / "gen_two_more.py")
ref = importlib.util.module_from_spec(spec)
spec.loader.exec_module(ref)
model = ref.model


def table(p, dag):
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
        o = ref.find_image(u @ ref.dense(matrix) @ u.conj().T, strings,
                           lambda image, m, s: np.array_equal(image, (-1)**s * ref.dense(m)))
        exact = ref.exact_mul(ref.exact_mul(v, matrix), ref.exact_dagger(v))
        s = ref.find_image(exact, strings,
                           lambda image, m, s: image == [[(4 * (-1)**s * x, 4 * (-1)**s * y)
                                                         for x, y in row] for row in m])
        if o != s:
            sys.exit(f"{p} dag={dag} {letters}: O and S differ")
        result[letters] = o
    return result


def main():
    """Write only the new reference data file, after both routes agree."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    rng = np.random.default_rng(20261201)
    rows = []
    for p, dag in itertools.product("XYZ", (False, True)):
        images = table(p, dag)
        name = f"apply_sqrt_{p.lower() * 2}" + ("_dag" if dag else "")
        cases = [(n, a, b, start) for n in (2, 3) for a, b, start in
                 [(0, 1, model.identity(n)), (1, 0, ref.random_start(rng, n))]]
        cases += [(65, a, b, start) for a, b in ((0, 63), (63, 64))
                  for start in (model.identity(65), ref.random_start(rng, 65))]
        cases += [(2, a, b, ref.random_start(rng, 2))
                  for a, b in ((0, 0), (2, 0), (0, 2), (0, 2**40))]
        for n, a, b, start in cases:
            out = "ERROR"
            if a != b and max(a, b) < n:
                result = []
                for row in model.tableau_text(n, start).split(','):
                    x, z, s = images[row[a + 1] + row[b + 1]]
                    letters = list(row[1:])
                    letters[a], letters[b] = ["IXZY"[((x >> q) & 1) + 2 * ((z >> q) & 1)] for q in (0, 1)]
                    result.append(("-" if s ^ (row[0] == "-") else "+") + "".join(letters))
                out = ",".join(result)
            rows.append(f"{name}\t{n}\t{a}\t{b}\t{model.tableau_text(n, start)}\t{out}\tOS")
    header = [f"# generator: tools/oracle/gen_sqrt_pp.py 1.0; python {platform.python_version()}; numpy {np.__version__}; date {date}",
              "# exact text; O numpy, S exact Gaussian integers; seed 20261201; 72 rows",
              "function\tn\ta\tb\ttableau\to\troute"]
    (HERE.parent.parent / "tests/data/sqrt_pp.tsv").write_text("\n".join(header + rows) + "\n", encoding="utf-8")
    print(f"sqrt_pp.tsv: {len(rows)} rows; all 16 local Pauli images agree")


if __name__ == "__main__":
    main()
