"""Writes every fixture of tests/fixtures/ and the MANIFEST.

Run from the repository root:  nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Routes (PLAN.md, "Sources and validation routes"):
- O: dense complex matrices in numpy (tools/oracle/dense.py), up to 4 qubits.
- S: exact sympy matrices (tools/oracle/dense.py), 1 and 2 qubits, and the exact 1-qubit
  product table for Pauli strings of any length.
- M: the GF(2) model (tools/oracle/model.py). The generator stops when M differs from O or S
  on any row where O or S exists. Rows with more than 4 qubits have route M (and S for Pauli
  products) only.
The values are exact (bits, signs, phases): there is no tolerance.
"""

import argparse
import hashlib
import importlib
import pathlib
import platform
import random
import sys
from typing import Any

import numpy as np

sympy: Any
try:
    import sympy
except ImportError:  # only the table writer needs it; the random check does not
    sympy = None

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
dense = importlib.import_module("dense")
model = importlib.import_module("model")

VERSION = "1.0"
ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
FIX = ROOT / "tests" / "fixtures"
SOURCES = ["tools/oracle/model.py", "tools/oracle/dense.py", "tools/oracle/gen_fixtures.py"]
ERROR = "ERROR"
Pauli = tuple[int, int, int]
Tab = list[Any]


class _FixtureRandom(random.Random):
    """Reproduce the fixed, non-cryptographic sequence used by the fixtures."""

    def __init__(self) -> None:
        super().__init__(20261130)


def header(date: str, what: str, lines: list[str]) -> list[str]:
    """Return the header lines of a fixture file."""
    head = [
        (
            f"# generator: tools/oracle/gen_fixtures.py {VERSION}; "
            f"python {platform.python_version()}; "
            f"numpy {np.__version__}; sympy {sympy.__version__}; date {date}"
        ),
        f"# file: {what}",
    ]
    return head + [f"# {t}" for t in lines]


def write(name: str, head: list[str], columns: list[str], rows: list[Any]) -> tuple[str, int]:
    """Write one fixture file and return its name and row count."""
    text = (
        "\n".join(head + ["\t".join(columns)] + ["\t".join(str(v) for v in r) for r in rows]) + "\n"
    )
    put(FIX / name, text)
    return name, len(rows)


CHANGED: list[str] = []
CHECK = {"on": False}


def put(path: pathlib.Path, text: str) -> None:
    """Write the file; in check mode, only record a file whose text would change."""
    if not CHECK["on"]:
        path.write_text(text, encoding="utf-8")
    elif not path.is_file() or path.read_text(encoding="utf-8") != text:
        CHANGED.append(str(path.relative_to(ROOT)))


def random_pauli(rng: random.Random, n: int, *, hermitian: bool = False) -> Pauli:
    """Return a random Pauli (phase, x bits, z bits) of n qubits."""
    k = rng.choice((0, 2)) if hermitian else rng.randrange(4)
    return (k, rng.getrandbits(n), rng.getrandbits(n))


def text(n: int, p: Pauli) -> str:
    """Return the text form of a Pauli."""
    return model.pauli_text(n, *p)


def random_circuit(rng: random.Random, n: int, length: int) -> list[tuple[Any, ...]]:
    """Return a random circuit of the given length."""
    gates = []
    for _ in range(length):
        if n > 1 and rng.random() < 0.4:
            a, b = rng.sample(range(n), 2)
            gates.append((rng.choice(model.TWO_QUBIT), a, b))
        else:
            gates.append((rng.choice(model.ONE_QUBIT), rng.randrange(n)))
    return gates


def all_gates(n: int) -> list[tuple[Any, ...]]:
    """Return every gate on n qubits."""
    out = [(g, q) for q in range(n) for g in model.ONE_QUBIT]
    out += [(g, a, b) for g in model.TWO_QUBIT for a in range(n) for b in range(n) if a != b]
    return out


def check(cond: object, what: str) -> None:
    """Stop the generator when a condition is false."""
    if not cond:
        sys.exit(f"gen_fixtures: routes differ: {what}")


# ---------------------------------------------------------------- Pauli strings


def _s_product(table: dict[Any, Any], n: int, a: Pauli, b: Pauli) -> str:
    """Return the product text by the exact 1-qubit table."""
    ka, kb = a[0], b[0]
    sa, sb = text(n, (0, a[1], a[2])).lstrip("+"), text(n, (0, b[1], b[2])).lstrip("+")
    k, letters = ka + kb, []
    for ca, cb in zip(sa, sb, strict=False):
        dk, c = table[(ca, cb)]
        k += dk
        letters.append(c)
    return {0: "+", 1: "+i", 2: "-", 3: "-i"}[k % 4] + "".join(letters)


RANDOM_PAIR_COUNTS = (
    (3, 120),
    (4, 120),
    (5, 40),
    (63, 20),
    (64, 20),
    (65, 20),
    (127, 10),
    (128, 10),
    (129, 10),
    (1000, 6),
)


def _pauli_pairs(rng: random.Random) -> list[tuple[int, Pauli, Pauli]]:
    """Return the Pauli pairs of the product rows: small n in full, then random, then hard cases."""
    pairs: list[tuple[int, Pauli, Pauli]] = []
    for n in (1, 2):
        for xa in range(1 << n):
            for za in range(1 << n):
                for xb in range(1 << n):
                    pairs.extend(
                        (n, (rng.randrange(4), xa, za), (rng.randrange(4), xb, zb))
                        for zb in range(1 << n)
                    )
    for n, count in RANDOM_PAIR_COUNTS:
        pairs.extend((n, random_pauli(rng, n), random_pauli(rng, n)) for _ in range(count))
    # hard cases: all Y (the phase of each qubit adds up), all qubits anticommuting
    for n in (1, 3, 64, 65, 1000):
        ally = (1 << n) - 1
        pairs.append((n, (0, ally, ally), (0, ally, ally)))
        pairs.append((n, (1, ally, ally), (3, ally, 0)))
        pairs.append((n, (0, ally, 0), (0, 0, ally)))
    return pairs


def _product_rows(pairs: list[tuple[int, Pauli, Pauli]]) -> list[tuple[Any, ...]]:
    """Return the product, commutes and symplectic rows, checked by routes O, S and M."""
    table = dense.s_one_qubit_table()
    rows: list[tuple[Any, ...]] = []
    for n, a, b in pairs:
        ta, tb = text(n, a), text(n, b)
        p = model.product(a, b)
        sp = model.symplectic(a, b)
        route = "MS"
        check(_s_product(table, n, a, b) == text(n, p), f"product S {ta} {tb}")
        if n <= 4:
            ma, mb = dense.pauli_matrix(ta), dense.pauli_matrix(tb)
            check(dense.decompose(ma @ mb, n) == text(n, p), f"product O {ta} {tb}")
            check(np.allclose(ma @ mb, mb @ ma) == (sp == 0), f"commutes O {ta} {tb}")
            if n <= 2:
                check(
                    dense.s_decompose(dense.s_pauli(ta) * dense.s_pauli(tb), n) == text(n, p),
                    f"product S matrix {ta} {tb}",
                )
            route = "OMS"
        rows.append(("product", n, ta, tb, text(n, p), route))
        rows.append(("commutes", n, ta, tb, "true" if sp == 0 else "false", route))
        rows.append(("symplectic_inner_product", n, ta, tb, sp, route))
    return rows


def _weight_rows(pairs: list[tuple[int, Pauli, Pauli]]) -> list[tuple[Any, ...]]:
    """Return the weight and support rows of each distinct Pauli of the pairs."""
    rows: list[tuple[Any, ...]] = []
    seen: set[str] = set()
    for n, a, b in pairs:
        for p in (a, b):
            t = text(n, p)
            if t in seen:
                continue
            seen.add(t)
            w = (p[1] | p[2]).bit_count()
            support = ",".join(str(q) for q in range(n) if model.bit(p[1] | p[2], q)) or "-"
            check(w == sum(c != "I" for c in t.lstrip("+-i")), f"weight {t}")
            rows.append(("weight", n, t, "-", w, "M"))
            rows.append(("support", n, t, "-", support, "M"))
    return rows


def _length_error_rows(rng: random.Random) -> list[tuple[Any, ...]]:
    """Return the rows for Pauli strings of different lengths: an error."""
    rows: list[tuple[Any, ...]] = []
    for na, nb in ((1, 2), (3, 2), (64, 65)):
        a, b = random_pauli(rng, na), random_pauli(rng, nb)
        rows.extend(
            (f, f"{na}/{nb}", text(na, a), text(nb, b), ERROR, "M")
            for f in ("product", "commutes", "symplectic_inner_product")
        )
    return rows


def pauli_rows(rng: random.Random) -> list[tuple[Any, ...]]:
    """Return the rows of the Pauli string fixture."""
    pairs = _pauli_pairs(rng)
    rows = _product_rows(pairs)
    rows += _weight_rows(pairs)
    rows += _length_error_rows(rng)
    return rows


def words_of(n: int) -> int:
    """Return the number of 64-bit words for n qubits (ceiling of n / 64)."""
    return (n + 63) // 64


def bits_len_of(n: int) -> int:
    """Return the length of the tableau bit storage: 4 rows of n times the words."""
    return 4 * n * words_of(n)


def signs_len_of(n: int) -> int:
    """Return the number of words of the 2n sign bits."""
    return (2 * n + 63) // 64


def synthesis_bound_of(n: int) -> int:
    """Return the gate-count bound of the synthesis, from the GF(2) model."""
    return model.synthesis_bound(n)


def size_rows() -> list[tuple[Any, ...]]:
    """Return the rows of the sizes fixture."""
    rows: list[tuple[Any, ...]] = [
        ("words", n, words_of(n))
        for n in (0, 1, 2, 63, 64, 65, 127, 128, 129, 1000, 16383, 16384, 16385)
    ]
    for n in (1, 2, 3, 63, 64, 65, 1000, 16384, 0, 16385):
        ok = 1 <= n <= 16384
        rows.append(("tableau_bits_len", n, bits_len_of(n) if ok else ERROR))
        rows.append(("tableau_signs_len", n, signs_len_of(n) if ok else ERROR))
        rows.append(("synthesis_bound", n, synthesis_bound_of(n) if ok else ERROR))
    return rows


TEXT_PAULI = [
    ("X", "+X"),
    ("+X", "+X"),
    ("-X", "-X"),
    ("iY", "+iY"),
    ("+iZ", "+iZ"),
    ("-iI", "-iI"),
    ("IIII", "+IIII"),
    ("-iXYZI", "-iXYZI"),
    ("+iXYZI", "+iXYZI"),
    ("I" * 64, "+" + "I" * 64),
    ("-" + "Y" * 65, "-" + "Y" * 65),
    ("i" + "XZ" * 100, "+i" + "XZ" * 100),
    ("", ERROR),
    ("+", ERROR),
    ("-i", ERROR),
    ("i", ERROR),
    ("x", ERROR),
    ("XA", ERROR),
    ("X Y", ERROR),
    ("+-X", ERROR),
    ("ii", ERROR),
    ("iiX", ERROR),
    ("+iiX", ERROR),
    ("-+X", ERROR),
    ("X-", ERROR),
    ("Xi", ERROR),
    ("_X", ERROR),
    (" X", ERROR),
    ("X,", ERROR),
    ("I" * 16385, ERROR),
    ("I" * 16384, "+" + "I" * 16384),
]


def text_rows(rng: random.Random, valid: list[str]) -> list[tuple[Any, ...]]:
    """Return the rows of the text fixture."""
    rows = [("parse_pauli", i, o) for i, o in TEXT_PAULI]
    for n in (1, 2, 5, 64, 65):
        for _ in range(4):
            t = text(n, random_pauli(rng, n))
            rows.append(("parse_pauli", t, t))
    rows.extend(("parse_tableau", t, t) for t in valid)
    rows += [
        ("parse_tableau", "X,Z", "+X,+Z"),
        ("parse_tableau", "+X,-Z", "+X,-Z"),
        ("parse_tableau", "+Z,+X", "+Z,+X"),
        ("parse_tableau", "-Y,+X", "-Y,+X"),
        ("parse_tableau", "", ERROR),
        ("parse_tableau", "+X", ERROR),
        ("parse_tableau", "+X,+X", ERROR),
        ("parse_tableau", "+iX,+Z", ERROR),
        ("parse_tableau", "-iX,+Z", ERROR),
        ("parse_tableau", "+X,+Z,", ERROR),
        ("parse_tableau", "+XI,+IX,+ZI", ERROR),
        ("parse_tableau", "+XI,+IX,+ZI,+I", ERROR),
        ("parse_tableau", "+X, +Z", ERROR),
        ("parse_tableau", "+XI,+IX,+ZI,+IZ,+II,+II", ERROR),
        ("parse_tableau", "+I,+Z", ERROR),
        ("parse_tableau", "+XI,+XI,+ZI,+IZ", ERROR),
        ("parse_tableau", "+XX,+IX,+ZI,+IZ", ERROR),
    ]
    # each valid row agrees with the model
    for f, i, o in rows:
        if o == ERROR:
            continue
        if f == "parse_pauli":
            check(model.pauli_text(*model.parse_pauli(i)) == o, f"text {i}")
        else:
            n, t = model.parse_tableau(i)
            check(model.is_symplectic(n, t) and model.tableau_text(n, t) == o, f"tableau text {i}")
    return rows


# ---------------------------------------------------------------- tableaux


def enumerate_cliffords(n: int) -> list[Any]:
    """Enumerate tableaux of n qubits (n = 1 or 2) by breadth-first search over H, S and CX.

    Return each tableau with the shortest circuit (first found) and its unitary.
    """
    gens = [("H", q) for q in range(n)] + [("S", q) for q in range(n)]
    if n == 2:
        gens += [("CX", 0, 1)]
    start = tuple(model.identity(n))
    found = {start: []}
    order = [start]
    i = 0
    while i < len(order):
        t = order[i]
        i += 1
        for g in gens:
            u = tuple(model.apply_gate(list(t), g))
            if u not in found:
                found[u] = found[t] + [g]
                order.append(u)
    return [(list(t), found[t]) for t in order]


def _tableau_sets(rng: random.Random) -> list[Any]:
    """Return (n, index, tableau, circuit) for all 1 and 2 qubit tableaux and random circuits."""
    one = enumerate_cliffords(1)
    two = enumerate_cliffords(2)
    check(len(one) == 24 and len(two) == 11520, f"group orders {len(one)} {len(two)}")
    sets = [(1, i, t, c) for i, (t, c) in enumerate(one)] + [
        (2, i, t, c) for i, (t, c) in enumerate(two)
    ]
    for n, count, length in (
        (3, 300, 40),
        (4, 200, 60),
        (6, 40, 120),
        (10, 20, 200),
        (64, 3, 900),
        (65, 3, 900),
        (129, 2, 1500),
    ):
        for i in range(count):
            c = random_circuit(rng, n, length)
            sets.append((n, i, model.run_circuit(n, c), c))
    return sets


def _valid_row(n: int, i: int, t: Tab, c: list[tuple[Any, ...]]) -> list[Any]:
    """Check one valid tableau by every route that exists for it and return its row."""
    route = "M"
    check(model.is_symplectic(n, t), f"symplectic {n} {i}")
    if n <= 4 and (n < 4 or i < 120):
        got = dense.tableau_of_unitary(n, dense.circuit_unitary(n, c))
        check(got == model.tableau_text(n, t), f"tableau O {n} {i}")
        route = "OM"
    if n == 1 or (n == 2 and i < 60):
        check(dense.s_tableau(n, c) == model.tableau_text(n, t), f"tableau S {n} {i}")
        route = "OMS"
    return [f"c{n}-{i}", n, model.circuit_text(c), model.tableau_text(n, t), "true", route]


def _sympy_symplectic_check(n: int, t: Tab, *, ok: bool) -> None:
    """Check the symplectic test of a tableau of at most 2 qubits with exact sympy matrices."""
    omega = sympy.zeros(2 * n, 2 * n)
    for j in range(n):
        omega[j, n + j] = omega[n + j, j] = 1
    mat = sympy.Matrix(
        [[model.bit(x, q) for q in range(n)] + [model.bit(z, q) for q in range(n)] for x, z, _ in t]
    )
    check(((mat * omega * mat.T).applyfunc(lambda v: v % 2) == omega) == ok, "symplectic S")


def _bad_tableau_rows(rng: random.Random, valid: list[Any]) -> list[list[Any]]:
    """Return rows of tableaux made by one or two bit changes of valid ones."""
    rows = []
    for n, count in ((1, 12), (2, 60), (3, 40), (4, 30), (65, 2)):
        pool = [v for v in valid if v[0] == n]
        made = 0
        while made < count:
            _, t, _ = rng.choice(pool)
            t = [list(r) for r in t]
            for _ in range(rng.choice((1, 1, 2))):
                r = rng.randrange(2 * n)
                t[r][rng.randrange(2)] ^= 1 << rng.randrange(n)
            t = [tuple(r) for r in t]
            ok = model.is_symplectic(n, t)
            if n <= 2:
                _sympy_symplectic_check(n, t, ok=ok)
            rows.append(
                [
                    f"m{n}-{made}",
                    n,
                    "-",
                    model.tableau_text(n, t),
                    "true" if ok else "false",
                    "MS" if n <= 2 else "M",
                ]
            )
            made += 1
    return rows


def tableau_rows(rng: random.Random) -> tuple[list[Any], list[Any]]:
    """Return the tableau rows and the valid tableaux."""
    rows, valid = [], []
    for n, i, t, c in _tableau_sets(rng):
        rows.append(_valid_row(n, i, t, c))
        valid.append((n, t, c))
    # tableaux that are not symplectic: one or two bit changes of valid ones, and a sign-free copy
    rows += _bad_tableau_rows(rng, valid)
    return rows, valid


def gate_rows(rng: random.Random, valid: list[Any]) -> list[tuple[Any, ...]]:
    """Return the rows of the gates fixture."""
    rows = []
    picks = [v for v in valid if v[0] == 1]
    sampled = rng.sample([v for v in valid if v[0] == 2], 300)
    picks += sampled
    picks += rng.sample([v for v in valid if v[0] == 3], 80)
    picks += rng.sample([v for v in valid if v[0] == 4], 30)
    picks += [v for v in valid if v[0] in (64, 65)][:2]
    for n, t, c in picks:
        u = dense.circuit_unitary(n, c) if n <= 4 else None
        gates = all_gates(n) if n <= 4 else rng.sample(all_gates(n), 12)
        for g in gates:
            o = model.apply_gate(t, g)
            route = "M"
            if u is not None:
                got = dense.tableau_of_unitary(n, dense.gate_matrix(n, g) @ u)
                check(got == model.tableau_text(n, o), f"gate O {g} {c}")
                route = "OM"
            rows.append(
                (model.gate_text(g), model.tableau_text(n, t), model.tableau_text(n, o), route)
            )
    # every two-qubit tableau is a gate input at least once (D7.4): one gate each, rotating
    seen = {id(v) for v in sampled}
    two = all_gates(2)
    for k, (n, t, c) in enumerate(v for v in valid if v[0] == 2 and id(v) not in seen):
        g = two[k % len(two)]
        o = model.apply_gate(t, g)
        got = dense.tableau_of_unitary(n, dense.gate_matrix(n, g) @ dense.circuit_unitary(n, c))
        check(got == model.tableau_text(n, o), f"gate O {g} {c}")
        rows.append((model.gate_text(g), model.tableau_text(n, t), model.tableau_text(n, o), "OM"))
    for n, g in (
        (1, ("H", 1)),
        (1, ("CX", 0, 0)),
        (2, ("CX", 1, 1)),
        (2, ("SWAP", 0, 2)),
        (2, ("CZ", 2, 0)),
        (3, ("S", 3)),
        (65, ("X", 65)),
        (2, ("H", 1 << 40)),
    ):
        t = next(v[1] for v in valid if v[0] == n)
        rows.append((model.gate_text(g), model.tableau_text(n, t), ERROR, "M"))
    return rows


def _unitary(cache: dict[int, Any], v: Tab) -> np.ndarray:
    """Return the cached unitary of a valid tableau row."""
    key = id(v)
    if key not in cache:
        cache[key] = dense.circuit_unitary(v[0], v[2])
    return cache[key]


def _compose_rows(n: int, comps: list[Any], cache: dict[int, Any]) -> list[tuple[Any, ...]]:
    """Return the compose rows of the pairs, checked with the dense route for n <= 4."""
    rows = []
    for a, b in comps:
        o = model.compose(n, a[1], b[1])
        route = "M"
        if n <= 4:
            check(
                dense.tableau_of_unitary(n, _unitary(cache, b) @ _unitary(cache, a))
                == model.tableau_text(n, o),
                "compose O",
            )
            route = "OM"
        rows.append(
            (
                "compose",
                model.tableau_text(n, a[1]),
                model.tableau_text(n, b[1]),
                model.tableau_text(n, o),
                route,
            )
        )
    return rows


def _inverse_rows(n: int, invs: list[Any], cache: dict[int, Any]) -> list[tuple[Any, ...]]:
    """Return the inverse rows, checked with the dense route for n <= 4."""
    rows = []
    for v in invs:
        o = model.inverse(n, v[1])
        route = "M"
        if n <= 4:
            check(
                dense.tableau_of_unitary(n, _unitary(cache, v).conj().T)
                == model.tableau_text(n, o),
                "inverse O",
            )
            route = "OM"
        check(model.compose(n, v[1], o) == model.identity(n), "inverse P")
        rows.append(("inverse", model.tableau_text(n, v[1]), "-", model.tableau_text(n, o), route))
    return rows


def _conjugate_rows(
    rng: random.Random, n: int, pool: list[Any], count: int, cache: dict[int, Any]
) -> list[tuple[Any, ...]]:
    """Return the conjugate rows, checked with the dense route for n <= 4."""
    rows = []
    for _ in range(count):
        v = rng.choice(pool)
        p = random_pauli(rng, n)
        o = model.conjugate(n, v[1], p)
        route = "M"
        if n <= 4:
            u = _unitary(cache, v)
            got = dense.decompose(u @ dense.pauli_matrix(text(n, p)) @ u.conj().T, n)
            check(got == text(n, o), "conjugate O")
            route = "OM"
        rows.append(("conjugate", model.tableau_text(n, v[1]), text(n, p), text(n, o), route))
    return rows


OP_PLAN = (
    (1, 576, 384, 24),
    (2, 600, 600, 600),
    (3, 200, 200, 120),
    (4, 80, 80, 60),
    (6, 20, 20, 20),
    (10, 10, 10, 10),
    (65, 2, 3, 3),
    (129, 1, 2, 2),
)


def op_rows(rng: random.Random, valid: list[Any]) -> list[tuple[Any, ...]]:
    """Return the rows of the ops fixture."""
    rows: list[tuple[Any, ...]] = []
    by_n: dict[int, list[Any]] = {}
    for v in valid:
        by_n.setdefault(v[0], []).append(v)
    cache: dict[int, Any] = {}
    for n, n_comp, n_conj, n_inv in OP_PLAN:
        pool = by_n[n]
        if n == 1:
            comps = [(a, b) for a in pool for b in pool]
            invs = pool
        else:
            comps = [
                tuple(rng.sample(pool, 2)) if len(pool) > 1 else (pool[0], pool[0])
                for _ in range(n_comp)
            ]
            invs = rng.sample(pool, min(n_inv, len(pool)))
        rows += _compose_rows(n, comps, cache)
        rows += _inverse_rows(n, invs, cache)
        rows += _conjugate_rows(rng, n, pool, n_conj, cache)
    a, b = by_n[1][3], by_n[2][5]
    rows.append(("compose", model.tableau_text(1, a[1]), model.tableau_text(2, b[1]), ERROR, "M"))
    rows.append(("conjugate", model.tableau_text(2, b[1]), "+XYZ", ERROR, "M"))
    return rows


def synthesis_check(valid: list[Any]) -> dict[int, int]:
    """Check that the elimination method of D9 rebuilds each valid tableau within the bound.

    Return the largest gate count for each n.
    """
    worst = {}
    for n, t, _ in valid:
        if n > 65:
            continue
        gates = model.synthesize(n, t)
        check(len(gates) <= model.synthesis_bound(n), f"synthesis bound {n}")
        check(model.run_circuit(n, gates) == t, f"synthesis rebuild {n}")
        worst[n] = max(worst.get(n, 0), len(gates))
    return worst


def python_rows(rng: random.Random) -> list[tuple[Any, ...]]:
    """Return propagation rows for the Python binding tests (D7.7).

    Phases +, +i, -, -i and the word boundary (qubits 63, 64 of 65) are covered; the dense
    route O checks every row of at most 4 qubits.
    """
    cases: list[tuple[int, list[Any], Pauli]] = []
    for k in range(4):
        cases.extend(((2, [("H", 0), ("S", 1), ("CX", 1, 0)], (k, 2, 3)), (2, [], (k, 1, 1))))
    cases.extend(
        (
            (65, [("H", 63), ("CX", 63, 64), ("S", 64)], (1, 1 << 63, 1 << 64)),
            (65, [("SWAP", 0, 64), ("CZ", 64, 63)], (3, (1 << 64) | 1, 1 << 63)),
        )
    )
    cases.append((64, [("CX", 63, 0), ("H", 63)], (2, 1 << 63, 1)))
    for n in (1, 2, 3, 4, 65):
        for _ in range(8):
            gates = random_circuit(rng, n, rng.randrange(0, 9))
            cases.append((n, gates, random_pauli(rng, n, hermitian=True)))
    rows = []
    for n, gates, p in cases:
        t = model.run_circuit(n, gates)
        forward = model.conjugate(n, t, p)
        back = model.conjugate(n, model.inverse(n, t), p)
        route = "M"
        if n <= 4:
            u = dense.circuit_unitary(n, gates)
            for want, mat in ((forward, u), (back, u.conj().T)):
                got = dense.decompose(mat @ dense.pauli_matrix(text(n, p)) @ mat.conj().T, n)
                check(got == text(n, want), f"propagate O {gates} {p}")
            route = "OM"
        circuit = model.circuit_text(gates)
        rows.extend(
            (
                ("propagate_pauli", n, circuit, text(n, p), text(n, forward), route),
                ("propagate_pauli_back", n, circuit, text(n, p), text(n, back), route),
            )
        )
    return rows


MASK64 = (1 << 64) - 1
KIND = {"H": 0, "S": 1, "SDG": 2, "X": 3, "Y": 4, "Z": 5, "CX": 6, "CZ": 7, "SWAP": 8}
# The square-root gates as products of model gates (time order); the dense route O checks them.
SQRT = {
    "sqrt_x": [("H",), ("S",), ("H",)],
    "sqrt_x_dag": [("H",), ("SDG",), ("H",)],
    "sqrt_y": [("Z",), ("H",)],
    "sqrt_y_dag": [("H",), ("Z",)],
}
SQRT_MATRIX = {
    "sqrt_x": np.array([[1 + 1j, 1 - 1j], [1 - 1j, 1 + 1j]]) / 2,
    "sqrt_x_dag": np.array([[1 - 1j, 1 + 1j], [1 + 1j, 1 - 1j]]) / 2,
    "sqrt_y": np.array([[1 + 1j, -1 - 1j], [1 + 1j, 1 + 1j]]) / 2,
    "sqrt_y_dag": np.array([[1 - 1j, 1 - 1j], [-1 + 1j, 1 - 1j]]) / 2,
}


def _nwords(n: int) -> int:
    return (n + 63) // 64


def _hex(v: int, count: int) -> str:
    """Return v as `count` comma separated hex words, low word first."""
    return ",".join(f"{(v >> (64 * i)) & MASK64:x}" for i in range(count))


def _enc_p(n: int, p: Pauli) -> str:
    """Encode a Pauli string as P<n>:<phase>:<x words>:<z words> (the binding test form)."""
    return f"P{n}:{p[0] % 4}:{_hex(p[1], _nwords(n))}:{_hex(p[2], _nwords(n))}"


def _bits(n: int, t: Tab) -> list[int]:
    """Return the bit words of a tableau: x words then z words, row by row."""
    out: list[int] = []
    for x, z, _ in t:
        for v in (x, z):
            out.extend((v >> (64 * i)) & MASK64 for i in range(_nwords(n)))
    return out


def _enc_t(n: int, t: Tab) -> str:
    """Encode a tableau as T<n>:<bit words>:<sign words>; sign bit j is row j."""
    signs = sum(s << j for j, (_, _, s) in enumerate(t))
    return f"T{n}:{','.join(f'{w:x}' for w in _bits(n, t))}:{_hex(signs, _nwords(2 * n))}"


def _enc_g(gates: list[Any]) -> str:
    """Encode gate descriptors (kind, a, b) of the binding."""
    items = (f"({KIND[g[0]]},{g[1]},{g[2] if len(g) > 2 else 0})" for g in gates)
    return "G[" + ",".join(items) + "]"


def _sparse(p: Pauli, n: int) -> str:
    k, x, z = p
    terms = [f"{model.LETTERS[model.bit(x, q) + 2 * model.bit(z, q)]}{q}" for q in range(n)]
    return model.SIGNS[k] + "*".join(t for t in terms if t[0] != "I")


def _apply_named(t: Tab, name: str, q: int) -> Tab:
    for g in SQRT.get(name, [(name.upper().replace("_DAG", "DG"),)]):
        t = model.apply_gate(t, (g[0], q))
    return t


def _check_sqrt() -> None:
    """Route O: each SQRT product equals its matrix up to a global phase."""
    for name, gates in SQRT.items():
        u = dense.circuit_unitary(1, [(g[0], 0) for g in gates])
        m = SQRT_MATRIX[name]
        k =np.vdot(m.ravel(), u.ravel()) / 2
        check(abs(abs(k) - 1) < 1e-12 and np.allclose(u, k * m, atol=1e-12), f"sqrt {name}")


class _StreamRandom(random.Random):
    """The fixed, non-cryptographic word stream of the random function smoke rows."""

    def __init__(self) -> None:
        super().__init__(20261207)


Adder = Any


def smoke_rows() -> list[tuple[Any, ...]]:
    """Return the binding encoding smoke rows of python/tests (D7.7): inputs and route M outputs.

    The rows use the hex word form of the binding tests: P<n>:<phase>:<x>:<z>, T<n>:<bits>:<signs>,
    L<hex words>, B0/B1, G[(kind, a, b), ...], a number or a text. Fields are joined by ';'.
    """
    _check_sqrt()
    rows: list[tuple[Any, ...]] = []

    def add(name: str, args: list[Any], out: object) -> None:
        rows.append((name, ";".join(str(a) for a in args), out, "M"))

    _smoke_paulis(add)
    _smoke_tableaux(add)
    _smoke_random(add)
    _smoke_part2(add)
    return rows


def _smoke_paulis(add: Adder) -> None:
    """Sizes and Pauli string functions."""
    for n in (3, 70):
        add("words", [n], _nwords(n))
        add("tableau_bits_len", [n], 4 * n * _nwords(n))
        add("tableau_signs_len", [n], _nwords(2 * n))
    pairs = [
        (3, (1, 5, 3), (2, 2, 6)),
        (70, (3, 5 | 1 << 64, 2 | 3 << 64), (1, 7 | 2 << 64, 1 | 1 << 64)),
    ]
    for n, a, b in pairs:
        pa, pb = _enc_p(n, a), _enc_p(n, b)
        add("weight", [pa], (a[1] | a[2]).bit_count())
        support = [q for q in range(n) if model.bit(a[1] | a[2], q)]
        add("support", [pa], "L" + ",".join(f"{q:x}" for q in support))
        add("product", [pa, pb, n], _enc_p(n, model.product(a, b)))
        add("symplectic_inner_product", [pa, pb], model.symplectic(a, b))
        add("commutes", [pa, pb], f"B{1 - model.symplectic(a, b)}")


SMOKE_PAULIS = ((1, 5, 3), (2, 2, 6))


def _smoke_tableaux(add: Adder) -> None:
    """Tableau functions, gates and the tableau text form on 3 qubits."""
    texts = ["-ZII,-IYI,-IIZ,-XII,+IXI,+IIX", "+XII,+IZI,+IIZ,-YII,-IXI,+IIY"]
    tabs = [model.parse_tableau(s)[1] for s in texts]
    n = 3
    bits = _bits(n, tabs[0])
    for words in (bits, [bits[0] ^ 1, *bits[1:]]):
        t = [(words[2 * j], words[2 * j + 1], 0) for j in range(2 * n)]
        add("is_symplectic", [n, "L" + ",".join(f"{w:x}" for w in words)],
            f"B{int(model.is_symplectic(n, t))}")
    for t, p in zip(tabs, SMOKE_PAULIS, strict=True):
        check(model.is_symplectic(n, t), "smoke tableau")
        tt, pp = _enc_t(n, t), _enc_p(n, p)
        inv = model.inverse(n, t)
        add("conjugate", [tt, pp, n], _enc_p(n, model.conjugate(n, t, p)))
        add("conjugate_inverse", [tt, pp, n, 2], _enc_p(n, model.conjugate(n, inv, p)))
        add("inverse", [tt, n], _enc_t(n, inv))
    for first, second in ((0, 1), (1, 0)):
        add("compose", [_enc_t(n, tabs[first]), _enc_t(n, tabs[second]), n],
            _enc_t(n, model.compose(n, tabs[first], tabs[second])))
    for name in ("h", "s", "s_dag", "x", "y", "z", "sqrt_x", "sqrt_x_dag", "sqrt_y",
                 "sqrt_y_dag"):
        for t, q in ((tabs[0], 0), (tabs[1], 2)):
            add(f"apply_{name}", [_enc_t(n, t), q], _enc_t(n, _apply_named(t, name, q)))
    for s, t in zip(texts, tabs, strict=True):
        add("parse_tableau", [s, 256, 4], _enc_t(n, t))
        add("write_tableau", [_enc_t(n, t), 64], model.tableau_text(n, t))


def _smoke_random(add: Adder) -> None:
    """Add the random function rows.

    The stream words are inputs; x takes words(n) words, then z takes words(n) words, the last
    word of each masked to n bits; then one word gives the sign: bit 0 set is phase -1 (2).
    """
    src = _StreamRandom()
    stream = [src.getrandbits(64) for _ in range(40)]
    s_field = "S" + ",".join(f"{w:x}" for w in stream)
    for n in (3, 70):
        c = _nwords(n)
        x = sum(stream[i] << (64 * i) for i in range(c)) & ((1 << n) - 1)
        z = sum(stream[c + i] << (64 * i) for i in range(c)) & ((1 << n) - 1)
        check(x | z != 0, "smoke random identity")
        phase = 2 * (stream[2 * c] & 1)
        for name in ("random_pauli", "random_pauli_nonidentity"):
            add(name, [n, s_field], _enc_p(n, (phase, x, z)))


def _smoke_part2(add: Adder) -> None:
    """Part 2: text forms, circuit inversion and propagation."""
    for n, p in ((2, (2, 3, 1)), (4, (1, 0, 8))):
        sparse = _sparse(p, n)
        rev = model.pauli_text(n, *p)
        rev = {"+i": "i", "-": "-"}[model.SIGNS[p[0]]] + rev.lstrip("+-i")[::-1]
        pp = _enc_p(n, p)
        add("parse_pauli_sparse", [sparse, n, 1, 1], pp)
        add("write_pauli_sparse", [pp, 32], sparse)
        add("parse_pauli_reversed", ["+" + rev if rev[0] == "i" else rev, 1, 1], pp)
        add("write_pauli_reversed", [pp, 32], rev)
    p = (2, 3, 1)
    for gates in ([("H", 0), ("S", 1)], [("H", 0), ("S", 1), ("H", 0), ("CX", 1, 0)]):
        inverse = [(model.INVERSE_GATE[g[0]], *g[1:]) for g in reversed(gates)]
        add("invert_circuit", [2, _enc_g(gates), len(gates)], _enc_g(inverse))
        t = model.run_circuit(2, gates)
        add("propagate_pauli", [_enc_g(gates), _enc_p(2, p)], _enc_p(2, model.conjugate(2, t, p)))
        back = model.conjugate(2, model.inverse(2, t), p)
        add("propagate_pauli_back", [_enc_g(gates), _enc_p(2, p)], _enc_p(2, back))


def main() -> None:
    """Write every fixture and the MANIFEST."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    ap.add_argument(
        "--check", action="store_true", help="write nothing; exit 1 when a fixture would change"
    )
    args = ap.parse_args()
    date = args.date
    CHECK["on"] = args.check
    rng = _FixtureRandom()
    FIX.mkdir(parents=True, exist_ok=True)
    written = []
    rules = [
        "values are exact: compare the text form; ERROR: the function must return an Err",
        (
            "Pauli text: a sign (+, -, +i, -i) and one letter I, X, Y, Z "
            "for each qubit; qubit 0 is the first letter"
        ),
        (
            "tableau text: 2n Pauli texts with sign + or -, separated by "
            "','; row j is the image of X_j, row n + j the image of Z_j"
        ),
        (
            "route: O dense numpy matrices (n <= 4), S exact sympy "
            "(matrices for n <= 2; the 1-qubit product table for "
            "Pauli products of any n), M the GF(2) model of "
            "tools/oracle/model.py; every route of a row agrees"
        ),
    ]
    rows = pauli_rows(rng)
    written.append(
        write(
            "paulis.tsv",
            header(
                date,
                f"Pauli string functions; {len(rows)} rows",
                [
                    *rules,
                    (
                        "n: the number of qubits (a/b: two different lengths, an "
                        "error); b '-': a function of one "
                        "Pauli string; support: the qubits in rising order, '-' when empty"
                    ),
                ],
            ),
            ["function", "n", "a", "b", "o", "route"],
            rows,
        )
    )
    rows = size_rows()
    written.append(
        write(
            "sizes.tsv",
            header(
                date,
                f"storage sizes and the synthesis bound; {len(rows)} rows",
                [
                    (
                        "words(n) = ceil(n / 64); tableau_bits_len(n) = 4 n "
                        "words(n); tableau_signs_len(n) = "
                        "words(2 n); synthesis_bound(n) = (5 n^2 + 7 n) / 2; ERROR: "
                        "n outside 1 to 16384"
                    )
                ],
            ),
            ["function", "n", "o", "route"],
            [(*r, "M") for r in rows],
        )
    )
    t_rows, valid = tableau_rows(rng)
    worst = synthesis_check(valid)
    written.append(
        write(
            "tableaux.tsv",
            header(
                date,
                f"Clifford tableaux; {len(t_rows)} rows",
                [
                    *rules,
                    (
                        "ids c1-*: all 24 tableaux of 1 qubit; c2-*: all 11520 of 2 "
                        "qubits (breadth-first search over H, S, CX "
                        "from the identity; circuit: the first circuit found); "
                        "c<n>-*: random circuits; m<n>-*: bit changes of a "
                        "valid tableau (symplectic: the GF(2) check, and exact sympy for n <= 2)"
                    ),
                    (
                        "circuit: gates in time order separated by ';' ('-': empty, "
                        "or no circuit for an m row); gate text: "
                        "H, S, SDG, X, Y, Z with one qubit; CX (control, target), "
                        "CZ, SWAP with two"
                    ),
                    "synthesis (design point D9, model.py synthesize) rebuilds "
                    "each valid row within synthesis_bound(n); "
                    "largest gate count by n: "
                    + ", ".join(
                        f"n={n}: {w} (bound {model.synthesis_bound(n)})"
                        for n, w in sorted(worst.items())
                    ),
                ],
            ),
            ["id", "n", "circuit", "tableau", "symplectic", "route"],
            t_rows,
        )
    )
    texts = [r[3] for r in t_rows if r[4] == "true" and r[1] <= 3][:40] + [
        r[3] for r in t_rows if r[1] == 65
    ][:1]
    rows = text_rows(rng, texts)
    written.append(
        write(
            "text.tsv",
            header(
                date,
                f"text forms; {len(rows)} rows",
                [
                    *rules,
                    (
                        "input: the text given to the parse function; o: its "
                        "canonical form, or ERROR"
                    ),
                ],
            ),
            ["function", "input", "o", "route"],
            [(*r, "M") for r in rows],
        )
    )
    rows = gate_rows(rng, valid)
    written.append(
        write(
            "gates.tsv",
            header(
                date,
                f"one gate after a tableau; {len(rows)} rows",
                [*rules, "o: the tableau of G C for the gate G and the tableau C"],
            ),
            ["gate", "tableau", "o", "route"],
            rows,
        )
    )
    rows = op_rows(rng, valid)
    written.append(
        write(
            "ops.tsv",
            header(
                date,
                f"conjugation, composition, inverse; {len(rows)} rows",
                [
                    *rules,
                    (
                        "compose: a runs first, then b (o is the tableau of b a); "
                        "conjugate: a is the tableau of C, "
                        "b the Pauli string P, o = C P C^dagger; inverse: o is the "
                        "tableau of the inverse of a"
                    ),
                ],
            ),
            ["function", "a", "b", "o", "route"],
            rows,
        )
    )
    rows = python_rows(rng)
    written.append(
        write(
            "python.tsv",
            header(
                date,
                f"Pauli propagation for the Python binding tests; {len(rows)} rows",
                [
                    *rules,
                    (
                        "propagate_pauli: o = C P C^dagger; propagate_pauli_back: o = "
                        "C^dagger P C; circuit: gates in time order, '-' when empty; "
                        "the circuit is on n qubits; the input P is Hermitian"
                    ),
                ],
            ),
            ["function", "n", "circuit", "pauli", "o", "route"],
            rows,
        )
    )
    rows = smoke_rows()
    written.append(
        write(
            "python_smoke.tsv",
            header(
                date,
                f"binding encoding smoke cases for python/tests; {len(rows)} rows",
                [
                    (
                        "args and o use the hex word form of the binding tests, fields joined by "
                        "';': P<n>:<phase>:<x words>:<z words>, T<n>:<bit words>:<sign words> "
                        "(each row: x words, then z words), L<hex words>, B0/B1, "
                        "G[(kind, a, b), ...], S<stream words>, a number or a text"
                    ),
                    "route M: tools/oracle/model.py; the square-root gates are checked by route O",
                ],
            ),
            ["function", "args", "o", "route"],
            rows,
        )
    )
    lines = [
        (
            "# sha256 of each fixture file and of the generator sources; "
            "rows = data rows (0 for a source file). "
            "Written by tools/oracle/gen_fixtures.py; checked by tools/check_fixtures.py."
        )
    ]
    for name, count in written:
        digest = hashlib.sha256((FIX / name).read_bytes()).hexdigest()
        lines.append(f"{digest}  {count}  tests/fixtures/{name}")
    for rel in SOURCES:
        digest = hashlib.sha256((ROOT / rel).read_bytes()).hexdigest()
        lines.append(f"{digest}  0  {rel}")
    if CHECK["on"]:
        # A file that would change also has a new sha256 in the MANIFEST; report the files only.
        for rel in CHANGED:
            print(f"gen_fixtures --check: {rel} would change", file=sys.stderr)
        if CHANGED:
            sys.exit(1)
        print(f"gen_fixtures --check: {len(written)} fixture files unchanged")
        return
    (FIX / "MANIFEST").write_text("\n".join(lines) + "\n", encoding="utf-8")
    for name, count in written:
        print(f"{name}: {count} rows")
    print("synthesis worst:", worst)


if __name__ == "__main__":
    main()
