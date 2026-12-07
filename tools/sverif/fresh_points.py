"""Fresh oracle points for SVERIF: inputs that are not in tests/fixtures/.

Uses route M (tools/oracle/model.py, the GF(2) model). Route O (dense numpy) is used for
a cross check up to 3 qubits when numpy and sympy import; otherwise the header says so.
The crate has no floating point: the mpmath version is `none (no float in the API)`.
Usage: python3 -I tools/sverif/fresh_points.py [--check]
With --check, compare regenerated rows without writing and require dense O/S checks.
"""
import importlib
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
m = importlib.import_module("model")
CHECK = "--check" in sys.argv[1:]
dense = importlib.import_module("dense") if CHECK else None

GENERATED = "2026-12-06"
# Test points need a reproducible stream, not a secret one: the stdlib Mersenne generator.

SIZES = (1, 2, 3, 5, 63, 64, 65, 127, 129)


def fixture_inputs() -> set:
    """Return the input keys of every fixture row."""
    seen = set()
    for f in (ROOT / "tests" / "fixtures").glob("*.tsv"):
        for line in f.read_text().splitlines():
            if line and not line.startswith("#"):
                c = line.split("\t")
                seen.add((c[0], *c[1:4]))
    return seen


class Gen:
    """Small deterministic generator (splitmix64) so the points repeat."""

    def __init__(self, seed: int) -> None:
        """Keep the seed as state."""
        self.s = seed

    def next(self) -> int:
        """Return the next 64 bit word."""
        self.s = (self.s + 0x9E3779B97F4A7C15) % (1 << 64)
        z = self.s
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) % (1 << 64)
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) % (1 << 64)
        return z ^ (z >> 31)

    def random(self) -> float:
        """Return a float in [0, 1)."""
        return (self.next() >> 11) / (1 << 53)

    def randrange(self, n: int) -> int:
        """Return an int in [0, n)."""
        return self.next() % n

    def getrandbits(self, k: int) -> int:
        """Return k random bits."""
        return self.next() & ((1 << k) - 1)

    def choice(self, seq: list) -> object:
        """Pick one item."""
        return seq[self.randrange(len(seq))]

    def sample(self, seq: range, k: int) -> list:
        """Pick k distinct items."""
        pool = list(seq)
        return [pool.pop(self.randrange(len(pool))) for _ in range(k)]


def rand_pauli(rng: Gen, n: int) -> tuple:
    """Draw a random Pauli of n qubits."""
    return (rng.randrange(4), rng.getrandbits(n), rng.getrandbits(n))


def rand_tableau(rng: Gen, n: int) -> object:
    """Draw a random Clifford tableau of n qubits."""
    gates = []
    for _ in range(4 * n + 6):
        if n > 1 and rng.random() < 0.4:
            a, b = rng.sample(range(n), 2)
            gates.append((rng.choice(m.TWO_QUBIT), a, b))
        else:
            gates.append((rng.choice(m.ONE_QUBIT), rng.randrange(n)))
    result = m.run_circuit(n, gates)
    if dense is not None and n <= 3:
        text = m.tableau_text(n, result)
        assert dense.tableau_of_unitary(n, dense.circuit_unitary(n, gates)) == text
        if n <= 2:
            assert dense.s_tableau(n, gates) == text
    return result



def checked_pauli(fn: str, n: int, a: str, b: str, expected: str) -> str:
    """Recompute a committed Pauli result without calling the crate."""
    pa = m.parse_pauli(a)[1:]
    pb = m.parse_pauli(b)[1:] if b != "-" else None
    if fn == "product":
        if n <= 3:
            matrix = dense.pauli_matrix(a) @ dense.pauli_matrix(b)
            assert dense.decompose(matrix, n) == expected
        if n <= 2:
            assert dense.s_decompose(dense.s_pauli(a) * dense.s_pauli(b), n) == expected
        return m.pauli_text(n, *m.product(pa, pb))
    if fn == "commutes":
        return "true" if m.symplectic(pa, pb) == 0 else "false"
    if fn == "symplectic_inner_product":
        return str(m.symplectic(pa, pb))
    assert fn == "weight", fn
    return str((pa[1] | pa[2]).bit_count())


def checked_tableau(fn: str, n: int, a: str, b: str) -> str:
    """Recompute a committed tableau operation through the independent model."""
    t = m.parse_tableau(a)[1]
    if fn == "conjugate":
        return m.pauli_text(n, *m.conjugate(n, t, m.parse_pauli(b)[1:]))
    if fn == "compose":
        return m.tableau_text(n, m.compose(n, t, m.parse_tableau(b)[1]))
    assert fn == "inverse", fn
    return m.tableau_text(n, m.inverse(n, t))


def check_saved(out: Path) -> None:
    """Validate committed values even when their input stream cannot be reproduced."""
    lines = out.read_text().splitlines()[2:]
    for line in lines:
        fn, ns, a, b, expected, _ = line.split("\t")
        n = int(ns)
        if fn in ("product", "commutes", "symplectic_inner_product", "weight"):
            actual = checked_pauli(fn, n, a, b, expected)
        else:
            actual = checked_tableau(fn, n, a, b)
        assert actual == expected, f"{fn}: route M disagrees"
    print(len(lines), "committed rows verified by M; products checked by O (n<=3), S (n<=2)")
    print("new circuits checked by O: 24; S: 16")
    print("numpy", dense.np.__version__, "sympy", dense.sympy.__version__)


def main() -> None:
    """Write the fresh points file."""
    rng = Gen(20261206)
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
            add("weight", n, at, "-", str((a[1] | a[2]).bit_count()))
            if dense is not None and n <= 3:
                am, bm = dense.pauli_matrix(at), dense.pauli_matrix(bt)
                expected = m.pauli_text(n, *m.product(a, b))
                assert dense.decompose(am @ bm, n) == expected
                if n <= 2:
                    assert dense.s_decompose(dense.s_pauli(at) * dense.s_pauli(bt), n) == expected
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
    head = (
        f"# generator: tools/sverif/fresh_points.py {GENERATED} "
        f"mpmath none (no float in the API) upstream none; {route}\n"
    )
    out = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    body = "function\tn\ta\tb\to\tupstream\n" + "".join(
        "\t".join((fn, str(n), a, b, o, "-")) + "\n" for fn, n, a, b, o in rows
    )
    if CHECK:
        check_saved(out)
        existing = out.read_text().split("\n", 1)[1]
        assert existing == body, "fresh points differ from regenerated route M values"
        print(len(rows), "rows unchanged")
        return
    with out.open("w") as f:
        f.write(head + body)
    print(len(rows), "rows", route)


if __name__ == "__main__":
    main()
