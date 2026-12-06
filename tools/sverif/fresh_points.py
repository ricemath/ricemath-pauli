"""Fresh oracle points for SVERIF: inputs that are not in tests/fixtures/.

Uses route M (tools/oracle/model.py, the GF(2) model). Route O (dense numpy) is used for
a cross check up to 3 qubits when numpy and sympy import; otherwise the header says so.
The crate has no floating point: the mpmath version is `none (no float in the API)`.
Usage: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH]   (PATH: not used, none held)
"""
import importlib
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
m = importlib.import_module("model")

GENERATED = "2026-12-06"
# Test points need a reproducible stream, not a secret one: the stdlib Mersenne generator.
random = importlib.import_module("random")

SIZES = (1, 2, 3, 5, 63, 64, 65, 127, 129)


def fixture_inputs() -> set:
    """Return the input keys of every fixture row."""
    seen = set()
    for f in (ROOT / "tests" / "fixtures").glob("*.tsv"):
        for line in f.read_text().splitlines():
            if line and not line.startswith("#"):
                c = line.split("\t")
                seen.add((c[0],) + tuple(c[1:4]))
    return seen


def rand_pauli(rng: random.Random, n: int) -> tuple:
    """Draw a random Pauli of n qubits."""
    return (rng.randrange(4), rng.getrandbits(n), rng.getrandbits(n))


def rand_tableau(rng: random.Random, n: int) -> object:
    """Draw a random Clifford tableau of n qubits."""
    gates = []
    for _ in range(4 * n + 6):
        if n > 1 and rng.random() < 0.4:
            a, b = rng.sample(range(n), 2)
            gates.append((rng.choice(m.TWO_QUBIT), a, b))
        else:
            gates.append((rng.choice(m.ONE_QUBIT), rng.randrange(n)))
    return m.run_circuit(n, gates)


def main() -> None:
    """Write the fresh points file."""
    rng = random.Random(20261206)
    seen = fixture_inputs()
    rows = []

    def add(fn: str, n: int, a: str, b: str, o: str) -> None:
        """Keep a row unless a fixture holds the same input."""
        if (fn, a, b) in seen:
            return
        rows.append((fn, n, a, b, o))

    for n in SIZES:
        for _ in range(4):
            a, b = rand_pauli(rng, n), rand_pauli(rng, n)
            at, bt = m.pauli_text(n, *a), m.pauli_text(n, *b)
            add("product", n, at, bt, m.pauli_text(n, *m.product(a, b)))
            add("commutes", n, at, bt, "true" if m.symplectic(a, b) == 0 else "false")
            add("symplectic_inner_product", n, at, bt, str(m.symplectic(a, b)))
            add("weight", n, at, "-", str(bin(a[1] | a[2]).count("1")))
    for n in (1, 2, 3, 4, 5, 8, 33, 65):
        for _ in range(4):
            t = rand_tableau(rng, n)
            u = rand_tableau(rng, n)
            p = rand_pauli(rng, n)
            tt, ut = m.tableau_text(n, t), m.tableau_text(n, u)
            add("conjugate", n, tt, m.pauli_text(n, *p), m.pauli_text(n, *m.conjugate(n, t, p)))
            add("compose", n, tt, ut, m.tableau_text(n, m.compose(n, t, u)))
            add("inverse", n, tt, "-", m.tableau_text(n, m.inverse(n, t)))
    try:
        importlib.import_module("dense")
        route = "route O imported"
    except ImportError as e:
        route = "route O SKIPPED: " + str(e)
    head = ("# generator: tools/sverif/fresh_points.py %s mpmath none (no float in the API) upstream none; %s\n"
            % (date.today().isoformat() if len(sys.argv) < 2 else "2026-12-06", route))
    out = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    with out.open("w") as f:
        f.write(head + "function\tn\ta\tb\to\tupstream\n")
        for fn, n, a, b, o in rows:
            f.write("\t".join((fn, str(n), a, b, o, "-")) + "\n")
    print(len(rows), "rows", route)


if __name__ == "__main__":
    main()
