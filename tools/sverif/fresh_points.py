"""Fresh oracle points for SVERIF: inputs that are not in tests/fixtures/.

Uses route M (tools/oracle/model.py, the GF(2) model). Route O (dense numpy) is used for
a cross check up to 3 qubits when numpy and sympy import; otherwise the header says so.
The crate has no floating point: the mpmath version is `none (no float in the API)`.
Usage: python3 -I tools/sverif/fresh_points.py [--check]
With --check, compare regenerated rows without writing and require dense O/S checks.
"""
import importlib
import sys
from collections.abc import Callable
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
m = importlib.import_module("model")
CHECK = "--check" in sys.argv[1:]
dense = importlib.import_module("dense") if CHECK else None

GENERATED = "2026-12-26"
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


WIDTH = 1 << 9


def stab_rows(n: int, gates: list) -> list:
    """Return the stabilizer generators (k, x, z) of U|0..0>: the images of Z_q (route M)."""
    t = m.run_circuit(n, gates)
    return [(2 * t[n + q][2], t[n + q][0], t[n + q][1]) for q in range(n)]


def expectation_m(gens: list, p: tuple) -> int:
    """Return 0, 1 or -1 for the Pauli p=(k, x, z): group membership by GF(2) elimination."""
    pivots = {}

    def reduce(v: int, mask: int) -> tuple:
        """Reduce v by the pivots, keeping the mask of generators used."""
        while v:
            h = v.bit_length() - 1
            if h not in pivots:
                return v, mask
            pv, pm = pivots[h]
            v ^= pv
            mask ^= pm
        return 0, mask

    for i, g in enumerate(gens):
        v, mask = reduce(g[1] | (g[2] << WIDTH), 1 << i)
        if v:
            pivots[v.bit_length() - 1] = (v, mask)
    v, mask = reduce(p[1] | (p[2] << WIDTH), 0)
    if v:
        return 0
    acc = (0, 0, 0)
    for i in range(len(gens)):
        if (mask >> i) & 1:
            acc = m.product(acc, gens[i])
    assert acc[1:] == p[1:]
    if acc[0] == p[0]:
        return 1
    assert (acc[0] + 2) % 4 == p[0]
    return -1


def rand_circuit(rng: Gen, n: int, length: int) -> list:
    """Draw a random gate list."""
    gates = []
    for _ in range(length):
        if n > 1 and rng.random() < 0.4:
            a, b = rng.sample(range(n), 2)
            gates.append((rng.choice(m.TWO_QUBIT), a, b))
        else:
            gates.append((rng.choice(m.ONE_QUBIT), rng.randrange(n)))
    return gates


def zero_fixing(rng: Gen, n: int) -> list:
    """Draw gates that fix |0..0> (diagonal gates, CX, CZ, SWAP)."""
    gates = []
    for _ in range(2 * n + 2):
        if n > 1 and rng.random() < 0.5:
            a, b = rng.sample(range(n), 2)
            gates.append((rng.choice(["CX", "CZ", "SWAP"]), a, b))
        else:
            gates.append((rng.choice(["S", "SDG", "Z"]), rng.randrange(n)))
    return gates


def state_rows(add: Callable[..., None]) -> None:
    """Add the state_expectation and state_equal rows (seeded stream apart from the others)."""
    rng = Gen(20261226)
    for n in (1, 2, 3, 5, 63, 64, 65, 129):
        for _ in range(2):
            gates = rand_circuit(rng, n, 4 * n + 6)
            gens = stab_rows(n, gates)
            subset = [g for g in gens if rng.random() < 0.5] or gens[:1]
            acc = (0, 0, 0)
            for g in subset:
                acc = m.product(acc, g)
            same = (acc[0] % 4, acc[1], acc[2])
            flipped = ((acc[0] + 2) % 4, acc[1], acc[2])
            rnd = (2 * rng.randrange(2), rng.getrandbits(n), rng.getrandbits(n))
            ident = (2 * rng.randrange(2), 0, 0)
            for p in (same, flipped, rnd, ident):
                add("state_expectation", n, m.circuit_text(gates), m.pauli_text(n, *p),
                    str(expectation_m(gens, p)))
        for extra in range(3):
            gates = rand_circuit(rng, n, 4 * n + 6)
            gens = stab_rows(n, gates)
            if extra == 0:
                other = zero_fixing(rng, n) + gates
            elif extra == 1:
                other = gates + rand_circuit(rng, n, 1)
            else:
                other = rand_circuit(rng, n, 4 * n + 6)
            equal = all(expectation_m(gens, (g[0], g[1], g[2])) == 1 for g in stab_rows(n, other))
            add("state_equal", n, m.circuit_text(gates), m.circuit_text(other),
                "true" if equal else "false")


def crosscheck_product(n: int, a: str, b: str, expected: str) -> None:
    """Compare small products with matrix routes when checking is requested."""
    if dense is not None and n <= 3:
        assert dense.decompose(dense.pauli_matrix(a) @ dense.pauli_matrix(b), n) == expected
        if n <= 2:
            assert dense.s_decompose(dense.s_pauli(a) * dense.s_pauli(b), n) == expected


def checked_pauli(fn: str, n: int, a: str, b: str, expected: str) -> str:
    """Recompute a committed Pauli result without calling the crate."""
    pa = m.parse_pauli(a)[1:]
    pb = m.parse_pauli(b)[1:] if b != "-" else None
    if fn == "product":
        crosscheck_product(n, a, b, expected)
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


def parse_circuit(text: str) -> list:
    """Parse a gate list text."""
    return [m.parse_gate(g) for g in text.split(";")] if text != "-" else []


def check_saved(out: Path) -> None:
    """Validate committed values even when their input stream cannot be reproduced."""
    assert dense is not None, "checking saved points requires dense oracle routes"
    lines = out.read_text().splitlines()[2:]
    for line in lines:
        fn, ns, a, b, expected, _ = line.split("\t")
        n = int(ns)
        if fn == "state_expectation":
            p = m.parse_pauli(b)[1:]
            assert str(expectation_m(stab_rows(n, parse_circuit(a)), p)) == expected
            continue
        if fn == "state_equal":
            ga, gb = stab_rows(n, parse_circuit(a)), stab_rows(n, parse_circuit(b))
            eq = all(expectation_m(ga, g) == 1 for g in gb)
            assert ("true" if eq else "false") == expected
            continue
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
            crosscheck_product(n, at, bt, m.pauli_text(n, *m.product(a, b)))
    for n in (1, 2, 3, 4, 5, 8, 33, 65):
        for _ in range(4):
            t = rand_tableau(rng, n)
            u = rand_tableau(rng, n)
            p = rand_pauli(rng, n)
            tt, ut = m.tableau_text(n, t), m.tableau_text(n, u)
            add("conjugate", n, tt, m.pauli_text(n, *p), m.pauli_text(n, *m.conjugate(n, t, p)))
            add("compose", n, tt, ut, m.tableau_text(n, m.compose(n, t, u)))
            add("inverse", n, tt, "-", m.tableau_text(n, m.inverse(n, t)))
    state_rows(add)
    try:
        importlib.import_module("dense")
        route = "route O imported"
    except ImportError as e:
        route = "route O SKIPPED: " + str(e)
    try:
        version = importlib.import_module("mpmath").__version__
        mp = f"mpmath {version} (unused: no float in the API)"
    except ImportError:
        mp = "mpmath none (no float in the API)"
    head = (
        f"# generator: tools/sverif/fresh_points.py {GENERATED} "
        f"{mp} upstream none; {route}\n"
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
