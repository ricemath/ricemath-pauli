"""Cross-surface matrix inputs for SVERIF-FIX-R2-2: 50 inputs for each of ten operations.

Uses route M (tools/oracle/model.py) for every expected value; the crate is not called.
Output: tools/sverif/generated/surface_matrix.tsv (function, n, a, b, o).
Usage: python3 -I tools/sverif/surface_matrix.py [--check]
"""

import importlib
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
fp = importlib.import_module("fresh_points")
m = fp.m
COUNT = 50
PAULI_SIZES = (1, 2, 3, 5, 63, 64, 65, 127, 129)
TABLEAU_SIZES = (1, 2, 3, 4, 5, 8, 33, 65)


def rows() -> list:
    """Build the matrix rows from route M only."""
    rng = fp.Gen(20261207)
    out = []
    for i in range(COUNT):
        n = PAULI_SIZES[i % len(PAULI_SIZES)]
        a, b = fp.rand_pauli(rng, n), fp.rand_pauli(rng, n)
        at, bt = m.pauli_text(n, *a), m.pauli_text(n, *b)
        out.append(("product", n, at, bt, m.pauli_text(n, *m.product(a, b))))
        out.append(
            ("commutes", n, at, bt, "true" if m.symplectic(a, b) == 0 else "false")
        )
        out.append(("symplectic_inner_product", n, at, bt, str(m.symplectic(a, b))))
        out.append(("weight", n, at, "-", str((a[1] | a[2]).bit_count())))
        out.append(("parse_pauli", n, at, "-", m.pauli_text(n, *m.parse_pauli(at)[1:])))
    for i in range(COUNT):
        n = TABLEAU_SIZES[i % len(TABLEAU_SIZES)]
        t, u, p = (
            fp.rand_tableau(rng, n),
            fp.rand_tableau(rng, n),
            fp.rand_pauli(rng, n),
        )
        tt, ut = m.tableau_text(n, t), m.tableau_text(n, u)
        out.append(
            (
                "conjugate",
                n,
                tt,
                m.pauli_text(n, *p),
                m.pauli_text(n, *m.conjugate(n, t, p)),
            )
        )
        out.append(("compose", n, tt, ut, m.tableau_text(n, m.compose(n, t, u))))
        out.append(("inverse", n, tt, "-", m.tableau_text(n, m.inverse(n, t))))
        gates = []
        for _ in range(3 * n + 4):
            if n > 1 and rng.random() < 0.4:
                c, d = rng.sample(range(n), 2)
                gates.append((rng.choice(m.TWO_QUBIT), c, d))
            else:
                gates.append((rng.choice(m.ONE_QUBIT), rng.randrange(n)))
        out.append(
            (
                "apply_circuit",
                n,
                m.circuit_text(gates),
                "-",
                m.tableau_text(n, m.run_circuit(n, gates)),
            )
        )
        k = 1 + (i * 37) % 1000
        out.append(("synthesis_bound", k, "-", "-", str(m.synthesis_bound(k))))
    return out


def main() -> None:
    """Write or check the matrix file."""
    body = "function\tn\ta\tb\to\n" + "".join(
        "\t".join(map(str, r)) + "\n" for r in rows()
    )
    head = (
        "# generator: tools/sverif/surface_matrix.py route M; "
        "50 inputs per operation, 10 operations\n"
    )
    out = HERE / "generated" / "surface_matrix.tsv"
    if "--check" in sys.argv[1:]:
        assert out.read_text() == head + body, "surface matrix differs from route M"
        print("surface matrix unchanged")
        return
    out.parent.mkdir(exist_ok=True)
    out.write_text(head + body)
    print(len(body.splitlines()) - 1, "rows")


if __name__ == "__main__":
    main()
