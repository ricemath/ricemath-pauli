# Copyright (c) 2026 Kevin J. Rice
"""Part 1 tests: ctypes package over the C library."""

from __future__ import annotations

import ast
import inspect
import os
import re
import subprocess
import sys
from pathlib import Path

import pytest
import ricemath_pauli as rp

ROOT = Path(__file__).resolve().parents[2]
STUB = Path(rp.__file__).with_suffix(".pyi")
FIXTURES = ROOT / "tests" / "fixtures"
SIGN_POWER = {"+": 0, "+i": 1, "-": 2, "-i": 3}


def fixture_rows(name: str) -> list[dict[str, str]]:
    """Read a generated fixture table (made by tools/oracle; never edited by hand)."""
    lines = [
        line
        for line in (FIXTURES / name).read_text(encoding="utf-8").splitlines()
        if not line.startswith("#")
    ]
    head = lines[0].split("\t")
    return [dict(zip(head, line.split("\t"), strict=True)) for line in lines[1:]]


# Encoding smoke cases: inputs and expected hex words both come from
# tests/fixtures/python_smoke.tsv, made by tools/oracle/gen_fixtures.py from the GF(2) model (route M). Each case is
# "<function>;<args>;=<expected>". Fields are separated by ";": P<n>:<phase>:<x words>:<z words>,
# T<n>:<bits>:<signs>, L<hex words>, B0/B1, S<stream words>, a decimal number or text.
PART2 = frozenset(
    {
        "parse_pauli_sparse",
        "write_pauli_sparse",
        "parse_pauli_reversed",
        "write_pauli_reversed",
        "invert_circuit",
        "propagate_pauli",
        "propagate_pauli_back",
    }
)
SMOKE = [
    (r["function"], f"{r['function']};{r['args']};={r['o']}")
    for r in fixture_rows("python_smoke.tsv")
]
CASES = [line for name, line in SMOKE if name not in PART2 and not name.startswith("random_")]
RANDOM = [line for name, line in SMOKE if name.startswith("random_")]


def pauli_of_text(text: str) -> rp.PauliString:
    """Build a Pauli string from the fixture text form: a sign, then one letter per qubit."""
    sign = "".join(c for c in text if c in "+-i")
    letters = text[len(sign) :]
    n = len(letters)
    x_bits = sum(1 << q for q, c in enumerate(letters) if c in "XY")
    z_bits = sum(1 << q for q, c in enumerate(letters) if c in "ZY")
    count = (n + 63) // 64
    mask = (1 << 64) - 1
    return rp.PauliString(
        n,
        tuple((x_bits >> (64 * w)) & mask for w in range(count)),
        tuple((z_bits >> (64 * w)) & mask for w in range(count)),
        SIGN_POWER[sign],
    )


def text_of_pauli(p: rp.PauliString) -> str:
    """Write a Pauli string in the fixture text form."""
    x_bits = sum(w << (64 * i) for i, w in enumerate(p.x))
    z_bits = sum(w << (64 * i) for i, w in enumerate(p.z))
    sign = ("+", "+i", "-", "-i")[p.phase]
    return sign + "".join("IXZY"[(x_bits >> q & 1) + 2 * (z_bits >> q & 1)] for q in range(p.n))


PAULI_ROWS = [
    r
    for r in fixture_rows("paulis.tsv")
    if r["function"] in {"product", "commutes", "symplectic_inner_product", "weight"}
    and r["o"] != "ERROR"
    and r["a"][-1:] in "IXYZ"
]


@pytest.mark.parametrize("row", PAULI_ROWS[::7], ids=lambda r: f"{r['function']}-{r['n']}")
def test_pauli_functions_match_generated_oracle(row: dict[str, str]) -> None:
    """Given oracle rows with all phases and long strings, when run, then each output matches."""
    a = pauli_of_text(row["a"])
    name = row["function"]
    if name == "weight":
        expect(ok=rp.weight(a) == int(row["o"]), what=row)
    elif name == "product":
        expect(ok=text_of_pauli(rp.product(a, pauli_of_text(row["b"]), a.n)) == row["o"], what=row)
    elif name == "commutes":
        expect(ok=rp.commutes(a, pauli_of_text(row["b"])) == (row["o"] == "true"), what=row)
    else:
        got = rp.symplectic_inner_product(a, pauli_of_text(row["b"]))
        expect(ok=got == int(row["o"]), what=row)


def expect(*, ok: bool, what: object = "") -> None:
    """Fail the test with `what` unless `ok`."""
    if not ok:
        pytest.fail(str(what))


def words(text: str) -> tuple[int, ...]:
    """Read comma separated hex words."""
    return tuple(int(w, 16) for w in text.split(",") if w)


def value(field: str) -> object:
    """Read one field of a case."""
    if field[0] == "P":
        n, phase, x, z = field[1:].split(":")
        return rp.PauliString(int(n), words(x), words(z), int(phase))
    if field[0] == "T":
        n, bits, signs = field[1:].split(":")
        return rp.Tableau(int(n), words(bits), words(signs))
    if field[0] == "L":
        return words(field[1:])
    if field[0] == "B":
        return field[1] == "1"
    return int(field) if field.isdigit() else field


def stream(field: str) -> object:
    """Return a random word source over the S<hex words> field; it ends with 0 words."""
    items = iter(words(field[1:]))
    return lambda: next(items, 0)


def test_smoke_table_covers_both_parts() -> None:
    """Given the generated smoke table, when it is split, then each part has cases."""
    expect(ok=len(CASES) >= 40 and len(RANDOM) >= 4 and len(SMOKE) > len(CASES) + len(RANDOM))


@pytest.mark.parametrize("line", CASES)
def test_function_returns_rust_bits(line: str) -> None:
    """Each function returns the bits of the generated table for two valid inputs."""
    head, want = line.split(";=")
    name, *args = head.split(";")
    fields = [value(a) for a in args]
    expected = value(want) if want[0] in "PTLB" else want
    if isinstance(expected, str) and expected.isdigit():
        expected = int(expected)
    expect(ok=getattr(rp, name)(*fields) == expected, what=line)


@pytest.mark.parametrize("line", RANDOM)
def test_random_functions_return_rust_bits(line: str) -> None:
    """The callback gives the stream of the table; the result has the generated bits."""
    head, want = line.split(";=")
    name, n, words_field = head.split(";")
    expect(ok=getattr(rp, name)(int(n), stream(words_field)) == value(want), what=line)


@pytest.mark.parametrize("n", [1, 2, 3])
def test_random_clifford_is_symplectic_and_repeatable(n: int) -> None:
    """Given one stream twice, when random_clifford runs, then both tableaux agree and are valid."""
    words_field = RANDOM[0].split(";=")[0].split(";")[2]
    first = rp.random_clifford(n, stream(words_field))
    second = rp.random_clifford(n, stream(words_field))
    expect(ok=first == second and first.n == n, what=first)
    expect(ok=rp.is_symplectic(n, first.bits), what=first)
    expect(ok=len(first.bits) == rp.tableau_bits_len(n), what=first)


def zero_division() -> int:
    """Raise a known error."""
    return 1 // 0


def test_callback_exception_is_raised_again_unchanged() -> None:
    """An exception in the callable comes out of the C call unchanged."""
    with pytest.raises(ZeroDivisionError):
        rp.random_pauli(3, zero_division)


T3 = rp.parse_tableau("+XII,+IXI,+IIX,+ZII,+IZI,+IIZ", 16, 1)
P3 = rp.PauliString(3, (5,), (3,), 1)
P2 = rp.PauliString(2, (1,), (2,), 0)
ERRORS = [
    (lambda: rp.product(P3, P2, 3), rp.SizeMismatchError, 514, "b", 1),
    (lambda: rp.is_symplectic(3, (1,)), rp.SizeMismatchError, 514, "bits", 1),
    (lambda: rp.conjugate(T3, P2, 3), rp.SizeMismatchError, 514, "p", 1),
    (lambda: rp.inverse(T3, 2), rp.SizeMismatchError, 514, "out", 1),
    (lambda: rp.random_pauli_nonidentity(3, lambda: 0), rp.InvalidInputError, 513, "rng", 1),
    (lambda: rp.apply_h(T3, 9), rp.InvalidInputError, 513, "q", 1),
    (lambda: rp.parse_tableau("+Q", 8, 1), rp.ParseError, 4, "", None),
]


@pytest.mark.parametrize(("call", "cls", "status", "name", "position"), ERRORS)
def test_error_has_status_name_and_position(
    call: object,
    cls: type[rp.PauliError],
    status: int,
    name: str,
    position: int | None,
) -> None:
    """One error case for each module raises the class with the C status, name and position."""
    with pytest.raises(cls) as caught:
        call()
    error = caught.value
    expect(ok=(error.status, error.name, error.position) == (status, name, position))
    expect(ok=error.kind == status & 255)


def test_parse_error_has_the_byte_index() -> None:
    """The set mask marks the index field only."""
    with pytest.raises(rp.ParseError) as caught:
        rp.parse_tableau("+Q", 8, 1)
    expect(ok=caught.value.index == 1)
    expect(ok=caught.value.expected is None)


def stub_signatures() -> dict[str, list[str]]:
    """Return the parameter names of each name of the stub."""
    tree = ast.parse(STUB.read_text())
    found: dict[str, list[str]] = {}
    for node in tree.body:
        if isinstance(node, ast.FunctionDef):
            found[node.name] = [a.arg for a in node.args.args]
        elif isinstance(node, ast.ClassDef):
            found[node.name] = []
        elif isinstance(node, ast.AnnAssign) and isinstance(node.target, ast.Name):
            found[node.target.id] = []
    return found


@pytest.mark.parametrize("name", rp.__all__)
def test_stub_has_every_name_with_the_same_parameters(name: str) -> None:
    """Each name of `__all__` is in the stub; functions have the same parameter names."""
    stub = stub_signatures()
    expect(ok=name in stub)
    member = getattr(rp, name)
    if inspect.isfunction(member):
        expect(ok=stub[name] == list(inspect.signature(member).parameters))


def test_version_is_the_cargo_version() -> None:
    """`__version__` comes from the C library and equals Cargo.toml."""
    match = re.search(r'^version = "([^"]+)"', (ROOT / "Cargo.toml").read_text(), re.MULTILINE)
    expect(ok=match)
    expect(ok=rp.__version__ == match.group(1))


def test_missing_library_makes_the_import_fail() -> None:
    """A path that is no file gives `LibraryNotFoundError` at import."""
    env = {**os.environ, "RICEMATH_PAULI_LIB": str(ROOT / "target" / "no-such-library.so")}
    # The fixed argv[0] is a label; executable selects the current Python interpreter.
    run = subprocess.run(
        ["/python", "-c", "import ricemath_pauli"],
        executable=sys.executable,
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )
    expect(ok=run.returncode != 0)
    expect(ok="LibraryNotFoundError" in run.stderr)
