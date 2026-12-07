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

# Encoding smoke cases (not the oracle): one run of the Rust core, written as hex words. The
# independent expectations are the tests below that read tests/fixtures (made by tools/oracle).
# Fields are separated by ";": P<n>:<phase>:<x words>:<z words>, T<n>:<bits>:<signs>,
# L<hex words or numbers>, B0/B1, a decimal number or text. Inputs are in front of "=".
# A line that starts with a blank continues the line before it. This run has no floating point,
# so no f32 value is needed.
RUST = """
words;3;=1
tableau_bits_len;3;=12
tableau_signs_len;3;=1
words;70;=2
tableau_bits_len;70;=560
tableau_signs_len;70;=3
weight;P3:1:5:3;=3
support;P3:1:5:3;=L0,1,2
weight;P70:3:5,1:2,3;=5
support;P70:3:5,1:2,3;=L0,1,2,64,65
product;P3:1:5:3;P3:2:2:6;3;=P3:1:7:5
symplectic_inner_product;P3:1:5:3;P3:2:2:6;=0
commutes;P3:1:5:3;P3:2:2:6;=B1
product;P70:3:5,1:2,3;P70:1:7,2:1,1;70;=P70:0:2,3:3,2
symplectic_inner_product;P70:3:5,1:2,3;P70:1:7,2:1,1;=0
commutes;P70:3:5,1:2,3;P70:1:7,2:1,1;=B1
is_symplectic;3;L0,1,2,2,0,4,1,0,2,0,4,0;=B1
is_symplectic;3;L1,1,2,2,0,4,1,0,2,0,4,0;=B1
conjugate;T3:0,1,2,2,0,4,1,0,2,0,4,0:f;P3:1:5:3;3;=P3:1:3:5
conjugate_inverse;T3:0,1,2,2,0,4,1,0,2,0,4,0:f;P3:1:5:3;3;2;=P3:1:3:7
inverse;T3:0,1,2,2,0,4,1,0,2,0,4,0:f;3;=T3:0,1,0,2,0,4,1,0,2,2,4,0:39
conjugate;T3:1,0,0,2,0,4,1,1,2,0,4,4:18;P3:2:2:6;3;=P3:2:6:6
conjugate_inverse;T3:1,0,0,2,0,4,1,1,2,0,4,4:18;P3:2:2:6;3;2;=P3:2:6:2
inverse;T3:1,0,0,2,0,4,1,1,2,0,4,4:18;3;=T3:1,0,0,2,4,4,1,1,2,0,4,0:2
compose;T3:0,1,2,2,0,4,1,0,2,0,4,0:f;T3:1,0,0,2,0,4,1,1,2,0,4,4:18;3;=T3:1,1,2,2,4,4,1,0
 ,0,2,0,4:e
compose;T3:1,0,0,2,0,4,1,1,2,0,4,4:18;T3:0,1,2,2,0,4,1,0,2,0,4,0:f;3;=T3:0,1,2,0,4,0,1,1
 ,2,2,4,4:1
apply_h;T3:0,1,2,2,0,4,1,0,2,0,4,0:f;0;=T3:1,0,2,2,0,4,0,1,2,0,4,0:f
apply_h;T3:1,0,0,2,0,4,1,1,2,0,4,4:18;2;=T3:1,0,0,2,4,0,1,1,2,0,4,4:38
apply_s;T3:0,1,2,2,0,4,1,0,2,0,4,0:f;0;=T3:0,1,2,2,0,4,1,1,2,0,4,0:f
apply_s;T3:1,0,0,2,0,4,1,1,2,0,4,4:18;2;=T3:1,0,0,2,0,4,1,1,2,0,4,0:38
apply_s_dag;T3:0,1,2,2,0,4,1,0,2,0,4,0:f;0;=T3:0,1,2,2,0,4,1,1,2,0,4,0:7
apply_s_dag;T3:1,0,0,2,0,4,1,1,2,0,4,4:18;2;=T3:1,0,0,2,0,4,1,1,2,0,4,0:18
apply_x;T3:0,1,2,2,0,4,1,0,2,0,4,0:f;0;=T3:0,1,2,2,0,4,1,0,2,0,4,0:e
apply_x;T3:1,0,0,2,0,4,1,1,2,0,4,4:18;2;=T3:1,0,0,2,0,4,1,1,2,0,4,4:3c
apply_y;T3:0,1,2,2,0,4,1,0,2,0,4,0:f;0;=T3:0,1,2,2,0,4,1,0,2,0,4,0:6
apply_y;T3:1,0,0,2,0,4,1,1,2,0,4,4:18;2;=T3:1,0,0,2,0,4,1,1,2,0,4,4:1c
apply_z;T3:0,1,2,2,0,4,1,0,2,0,4,0:f;0;=T3:0,1,2,2,0,4,1,0,2,0,4,0:7
apply_z;T3:1,0,0,2,0,4,1,1,2,0,4,4:18;2;=T3:1,0,0,2,0,4,1,1,2,0,4,4:38
apply_sqrt_x;T3:0,1,2,2,0,4,1,0,2,0,4,0:f;0;=T3:1,1,2,2,0,4,1,0,2,0,4,0:e
apply_sqrt_x;T3:1,0,0,2,0,4,1,1,2,0,4,4:18;2;=T3:1,0,0,2,4,4,1,1,2,0,0,4:1c
apply_sqrt_x_dag;T3:0,1,2,2,0,4,1,0,2,0,4,0:f;0;=T3:1,1,2,2,0,4,1,0,2,0,4,0:f
apply_sqrt_x_dag;T3:1,0,0,2,0,4,1,1,2,0,4,4:18;2;=T3:1,0,0,2,4,4,1,1,2,0,0,4:38
apply_sqrt_y;T3:0,1,2,2,0,4,1,0,2,0,4,0:f;0;=T3:1,0,2,2,0,4,0,1,2,0,4,0:7
apply_sqrt_y;T3:1,0,0,2,0,4,1,1,2,0,4,4:18;2;=T3:1,0,0,2,4,0,1,1,2,0,4,4:18
apply_sqrt_y_dag;T3:0,1,2,2,0,4,1,0,2,0,4,0:f;0;=T3:1,0,2,2,0,4,0,1,2,0,4,0:e
apply_sqrt_y_dag;T3:1,0,0,2,0,4,1,1,2,0,4,4:18;2;=T3:1,0,0,2,4,0,1,1,2,0,4,4:1c
parse_tableau;-ZII,-IYI,-IIZ,-XII,+IXI,+IIX;256;4;=T3:0,1,2,2,0,4,1,0,2,0,4,0:f
write_tableau;T3:0,1,2,2,0,4,1,0,2,0,4,0:f;64;=-ZII,-IYI,-IIZ,-XII,+IXI,+IIX
parse_tableau;+XII,+IZI,+IIZ,-YII,-IXI,+IIY;256;4;=T3:1,0,0,2,0,4,1,1,2,0,4,4:18
write_tableau;T3:1,0,0,2,0,4,1,1,2,0,4,4:18;64;=+XII,+IZI,+IIZ,-YII,-IXI,+IIY
STREAM;6e789e6aa1b965f4,6c45d188009454f,f88bb8a8724c81ec,1b39896a51a8749b,53cb9f0c747ea2
 ea,2c829abe1f4532e1,c584133ac916ab3c,3ee5789041c98ac3,f3b8488c368cb0a6,657eecdd3cb13d09
 ,c2d326e0055bdef6,8621a03fe0bbdb7b,8e1f7555983aa92f,b54e0f1600cc4d19,84bb3f97971d80ab,7
 d29825c75521255,c3cf17102b7f7f86,3466e9a083914f64,d81a8d2b5a4485ac,db01602b100b9ed7,a90
 38a921825f10d,edf5f1d90dca2f6a,54496ad67bd2634c,dd7c01d4f5407269,935e82f1db4c4f7b,69b82
 ebc92233300,40d29eb57de1d510,a2f09dabb45c6316,ee521d7a0f4d3872,f16952ee72f3454f,377d35d
 ea8e40225,c7de8064963bab0,5582d37111ac529,d254741f599dc6f7,69630f7593d108c3,417ef96181d
 aa383,3c3c41a3b43343a1,6e19905dcbe531df,4fa9fa7324851729,84eb4454a792922a
random_pauli;3;=P3:0:4:7
random_pauli_nonidentity;3;=P3:0:4:7
random_pauli;70;=P70:0:6e789e6aa1b965f4,f:f88bb8a8724c81ec,1b
random_pauli_nonidentity;70;=P70:0:6e789e6aa1b965f4,f:f88bb8a8724c81ec,1b
random_clifford;3;=T3:4,7,2,5,0,1,4,3,2,6,3,2:2b
random_clifford;2;=T2:0,3,0,1,2,1,3,2:b
"""
LINES = re.sub(r"\n +", "", RUST.strip()).splitlines()
STREAM = [int(w, 16) for line in LINES if line.startswith("STREAM;") for w in line[7:].split(",")]
CASES = [line for line in LINES if not line.startswith(("STREAM;", "random_"))]
RANDOM = [line for line in LINES if line.startswith("random_")]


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
        return (
            tuple(int(w, 16) for w in field[1:].split(",") if w)
            if "x" in field
            else words(field[1:])
        )
    if field[0] == "B":
        return field[1] == "1"
    return int(field) if field.isdigit() else field


def stream() -> object:
    """Return the random word source of the Rust run; it ends with 0 words."""
    items = iter(STREAM)
    return lambda: next(items, 0)


@pytest.mark.parametrize("line", CASES)
def test_function_returns_rust_bits(line: str) -> None:
    """Each function returns the bits of the Rust core for two valid inputs."""
    head, want = line.split(";=")
    name, *args = head.split(";")
    fields = [value(a) for a in args]
    if name == "support":
        want = "L" + ",".join(f"{int(q):x}" for q in want[1:].split(",") if q)
    expected = value(want) if want[0] in "PTLB" else want
    if isinstance(expected, str) and expected.isdigit():
        expected = int(expected)
    expect(ok=getattr(rp, name)(*fields) == expected, what=line)


@pytest.mark.parametrize("line", RANDOM)
def test_random_functions_return_rust_bits(line: str) -> None:
    """The callback gives the Rust stream; the result has the Rust bits."""
    name, n, want = line.split(";")
    expect(ok=getattr(rp, name)(int(n), stream()) == value(want[1:]), what=line)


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
