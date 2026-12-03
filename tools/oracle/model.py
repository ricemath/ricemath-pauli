"""Route M of the oracle: a plain Python model of Pauli strings and Clifford tableaux over GF(2).

Written new from the stabilizer formalism for this repository (no other library code was read).
It is not the code under test. `gen_fixtures.py` checks every result of this model against the
dense matrices of route O (numpy, up to 4 qubits) and the sympy matrices of route S, and uses
it alone only where the matrices are too large (more than 4 qubits).

Conventions (the same as `PLAN.md`, design points D2 to D5):
- A Pauli string on n qubits is (k, x, z): x and z are Python ints, bit q is qubit q, and the
  operator is i^k times the tensor product of the letters, (x, z) = (0, 0) I, (1, 0) X,
  (1, 1) Y, (0, 1) Z. Qubit 0 is the first letter of the text and the first (leftmost)
  factor of the Kronecker product.
- A tableau of n qubits is a list of 2n rows (x, z, s): row j is the image of X_j and row n + j
  the image of Z_j under conjugation, C P C^dagger; s = 1 is the sign -1.
- A gate is a tuple (name, q) or (name, a, b). Applying a gate G to a tableau of C gives the
  tableau of G C (the gate runs after the circuit of the tableau).
"""

LETTERS = "IXZY"  # index x + 2 z
SIGNS = {0: "+", 1: "+i", 2: "-", 3: "-i"}
ONE_QUBIT = ("H", "S", "SDG", "X", "Y", "Z")
TWO_QUBIT = ("CX", "CZ", "SWAP")


Pauli = tuple[int, int, int]
Row = tuple[int, int, int]
Gate = tuple


def bit(v: int, q: int) -> int:
    """Return bit q of v."""
    return (v >> q) & 1


def pauli_text(n: int, k: int, x: int, z: int) -> str:
    """Return the text form of the Pauli string (k, x, z) on n qubits."""
    return SIGNS[k % 4] + "".join(LETTERS[bit(x, q) + 2 * bit(z, q)] for q in range(n))


def parse_pauli(s: str) -> tuple[int, int, int, int]:
    """Parse the text of a Pauli string into (n, k, x, z)."""
    k = 0
    for sign, sign_k in (("+i", 1), ("-i", 3), ("+", 0), ("-", 2), ("i", 1)):
        if s.startswith(sign):
            s = s[len(sign):]
            k = sign_k
            break
    x = z = 0
    for q, c in enumerate(s):
        v = LETTERS.index(c)
        x |= (v & 1) << q
        z |= (v >> 1) << q
    return len(s), k, x, z


def product(a: Pauli, b: Pauli) -> Pauli:
    """(ka, xa, za) * (kb, xb, zb) as (k, x, z)."""
    ka, xa, za = a
    kb, xb, zb = b
    x, z = xa ^ xb, za ^ zb
    g = (
        (xa & za).bit_count()
        + (xb & zb).bit_count()
        + 2 * (za & xb).bit_count()
        - (x & z).bit_count()
    )
    return ((ka + kb + g) % 4, x, z)


def symplectic(a: Pauli, b: Pauli) -> int:
    """Return the symplectic product (0 or 1) of two Pauli strings."""
    return ((a[1] & b[2]).bit_count() + (a[2] & b[1]).bit_count()) % 2


def identity(n: int) -> list[Row]:
    """Return the tableau of the identity circuit on n qubits."""
    return [(1 << j, 0, 0) for j in range(n)] + [(0, 1 << j, 0) for j in range(n)]


def is_symplectic(n: int, t: list[Row]) -> bool:
    """Return True when the tableau t of n qubits passes the symplectic check."""
    for r in range(2 * n):
        for s in range(r + 1, 2 * n):
            want = 1 if s == r + n else 0
            if symplectic((0, t[r][0], t[r][1]), (0, t[s][0], t[s][1])) != want:
                return False
    return True


def _one_qubit_row(name: str, q: int, x: int, z: int, s: int) -> Row:
    """Conjugate one row by a one-qubit gate."""
    a, b = bit(x, q), bit(z, q)
    if name == "H":
        s ^= a & b
        a, b = b, a
    elif name == "S":
        s ^= a & b
        b ^= a
    elif name == "SDG":
        s ^= a & (1 - b)
        b ^= a
    elif name == "X":
        s ^= b
    elif name == "Y":
        s ^= a ^ b
    elif name == "Z":
        s ^= a
    x = (x & ~(1 << q)) | (a << q)
    z = (z & ~(1 << q)) | (b << q)
    return (x, z, s)


def _two_qubit_row(name: str, cd: tuple[int, int], row: Row) -> Row:
    """Conjugate one row by a two-qubit gate."""
    c, d = cd
    x, z, s = row
    xc, zc, xd, zd = bit(x, c), bit(z, c), bit(x, d), bit(z, d)
    if name == "CX":
        s ^= xc & zd & (xd ^ zc ^ 1)
        xd ^= xc
        zc ^= zd
    elif name == "CZ":
        s ^= xc & xd & (zc ^ zd)
        zc ^= xd
        zd ^= xc
    elif name == "SWAP":
        xc, xd, zc, zd = xd, xc, zd, zc
    x = (x & ~(1 << c) & ~(1 << d)) | (xc << c) | (xd << d)
    z = (z & ~(1 << c) & ~(1 << d)) | (zc << c) | (zd << d)
    return (x, z, s)


def apply_gate(t: list[Row], g: Gate) -> list[Row]:
    """Conjugate each row by the gate: the tableau of G C."""
    name = g[0]
    if name in ONE_QUBIT:
        return [_one_qubit_row(name, g[1], x, z, s) for x, z, s in t]
    return [_two_qubit_row(name, (g[1], g[2]), row) for row in t]


def conjugate(n: int, t: list[Row], p: Pauli) -> Pauli:
    """Return C P C^dagger for the Pauli p = (k, x, z) and the tableau t of C."""
    k, x, z = p
    acc = ((k + (x & z).bit_count()) % 4, 0, 0)
    for j in range(n):
        if bit(x, j):
            r = t[j]
            acc = product(acc, (2 * r[2], r[0], r[1]))
        if bit(z, j):
            r = t[n + j]
            acc = product(acc, (2 * r[2], r[0], r[1]))
    return acc


def compose(n: int, first: list[Row], second: list[Row]) -> list[Row]:
    """Return the tableau of `second` after `first` (first runs first)."""
    out = []
    for x, z, s in first:
        k, x2, z2 = conjugate(n, second, (2 * s, x, z))
        assert k in (0, 2)
        out.append((x2, z2, k // 2))
    return out


def inverse(n: int, t: list[Row]) -> list[Row]:
    """Return the inverse tableau: bits by M^-1 = Omega M^T Omega, signs by conjugation with t."""
    out = []
    for r in range(2 * n):
        i = r % n
        x = z = 0
        for q in range(n):
            if r < n:  # row of X_i
                x |= bit(t[n + q][1], i) << q
                z |= bit(t[q][1], i) << q
            else:  # row of Z_i
                x |= bit(t[n + q][0], i) << q
                z |= bit(t[q][0], i) << q
        out.append([x, z, 0])
    for r in range(2 * n):
        k, x, z = conjugate(n, t, (0, out[r][0], out[r][1]))
        want = (1 << (r % n), 0) if r < n else (0, 1 << (r % n))
        assert (x, z) == want, (n, t, r)
        assert k in (0, 2), (n, t, r)
        out[r][2] = k // 2
    return [(r[0], r[1], r[2]) for r in out]


def tableau_text(n: int, t: list[Row]) -> str:
    """Return the text form of the tableau t of n qubits."""
    return ",".join(pauli_text(n, 2 * s, x, z) for x, z, s in t)


def parse_tableau(text: str) -> tuple[int, list[Row]]:
    """Parse the text of a tableau into (n, rows)."""
    rows = [parse_pauli(r) for r in text.split(",")]
    n = rows[0][0]
    assert len(rows) == 2 * n
    assert all(r[0] == n and r[1] in (0, 2) for r in rows)
    return n, [(x, z, k // 2) for _, k, x, z in rows]


def gate_text(g: Gate) -> str:
    """Return the text form of a gate."""
    return " ".join(str(v) for v in g)


def parse_gate(s: str) -> Gate:
    """Parse the text of a gate."""
    f = s.split()
    return (f[0], *(int(v) for v in f[1:]))


def circuit_text(gates: list[Gate]) -> str:
    """Return the text form of a gate list ("-" when empty)."""
    return ";".join(gate_text(g) for g in gates) if gates else "-"


def run_circuit(n: int, gates: list[Gate]) -> list[Row]:
    """Return the tableau of the gate list on n qubits."""
    t = identity(n)
    for g in gates:
        t = apply_gate(t, g)
    return t


INVERSE_GATE = {
    "H": "H", "S": "SDG", "SDG": "S", "X": "X", "Y": "Y", "Z": "Z",
    "CX": "CX", "CZ": "CZ", "SWAP": "SWAP",
}


def synthesis_bound(n: int) -> int:
    """Return the gate-count bound of `synthesize` for n qubits."""
    return (5 * n * n + 7 * n) // 2


def _clear_x_row(n: int, j: int, t: list[Row], elim: list[Gate]) -> list[Row]:
    """Step a: the row of X_j becomes +-X_j."""
    x, z, _ = t[j]
    gates: list[Gate] = []
    for k in range(j, n):
        a, b = bit(x, k), bit(z, k)
        if a == 0 and b == 1:
            gates.append(("H", k))
        elif a == 1 and b == 1:
            gates.append(("S", k))
    for g in gates:
        elim.append(g)
        t = apply_gate(t, g)
    x = t[j][0]
    assert t[j][1] == 0
    assert x >> j != 0
    assert x & ((1 << j) - 1) == 0
    p = (x & -x).bit_length() - 1
    gates = [("CX", p, k) for k in range(p + 1, n) if bit(x, k)]
    if p != j:
        gates.append(("SWAP", j, p))
    for g in gates:
        elim.append(g)
        t = apply_gate(t, g)
    assert t[j][:2] == (1 << j, 0)
    return t


def _clear_z_row(n: int, j: int, t: list[Row], elim: list[Gate]) -> list[Row]:
    """Step b: the row of Z_j becomes +-Z_j, the row of X_j stays."""
    x, z, _ = t[n + j]
    gates: list[Gate] = []
    for k in range(j + 1, n):
        a, b = bit(x, k), bit(z, k)
        if a == 1 and b == 0:
            gates.append(("H", k))
        elif a == 1 and b == 1:
            gates += [("S", k), ("H", k)]
    for g in gates:
        elim.append(g)
        t = apply_gate(t, g)
    z = t[n + j][1]
    gates = [("CX", k, j) for k in range(j + 1, n) if bit(z, k)]
    for g in gates:
        elim.append(g)
        t = apply_gate(t, g)
    if bit(t[n + j][0], j):
        for g in (("H", j), ("S", j), ("H", j)):
            elim.append(g)
            t = apply_gate(t, g)
    assert t[n + j][:2] == (0, 1 << j)
    assert t[j][:2] == (1 << j, 0)
    return t


def synthesize(n: int, t: list[Row]) -> list[Gate]:
    """Return the gate list (time order) of the tableau by the method of design point D9."""
    elim: list[Gate] = []
    for j in range(n):
        t = _clear_x_row(n, j, t, elim)
        t = _clear_z_row(n, j, t, elim)
    for j in range(n):
        sx, sz = t[j][2], t[n + j][2]
        if sx or sz:
            g = ("Y" if sx and sz else "Z" if sx else "X", j)
            elim.append(g)
            t = apply_gate(t, g)
    assert t == identity(n)
    return [(INVERSE_GATE[g[0]], *g[1:]) for g in reversed(elim)]
