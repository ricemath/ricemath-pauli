# Copyright (c) 2026 Kevin J. Rice
"""Replay Rust fixture result words through the public Python package."""

from __future__ import annotations

import importlib
import os
import struct
from dataclasses import dataclass
from pathlib import Path
from typing import cast
from unittest.mock import patch

import pyrmathpauli as rp
from test_part1 import words as decode_bits

# In ABI number order: public function, input layout, integer argument positions.
# p/t are storage objects, g/G a gate/list, s UTF-8, w the remaining raw words.
FUNCTIONS = {
    "words": ("n", (0,)),
    "tableau_bits_len": ("n", (0,)),
    "tableau_signs_len": ("n", (0,)),
    "synthesis_bound": ("n", (0,)),
    "identity": ("!", ()),
    "letter": ("!", ()),
    "set_letter": ("!", ()),
    "weight": ("p", ()),
    "support": ("p", ()),
    "product": ("pp", (2,)),
    "symplectic_inner_product": ("pp", ()),
    "commutes": ("pp", ()),
    "apply_h": ("tn", (1,)),
    "apply_s": ("tn", (1,)),
    "apply_s_dag": ("tn", (1,)),
    "apply_x": ("tn", (1,)),
    "apply_y": ("tn", (1,)),
    "apply_z": ("tn", (1,)),
    "apply_cx": ("tnn", (1, 2)),
    "apply_cz": ("tnn", (1, 2)),
    "apply_swap": ("tnn", (1, 2)),
    "tableau_identity": ("!", ()),
    "is_symplectic": ("nw", (0,)),
    "tableau_row": ("!", ()),
    "apply_gate": ("tg", ()),
    "apply_circuit": ("tG", ()),
    "conjugate": ("tp", (2,)),
    "compose": ("tt", (2,)),
    "inverse": ("t", (1,)),
    "random_clifford": ("nn", (0,)),
    "synthesize": ("t", (1,)),
    "parse_pauli": ("sn", (1, 2)),
    "write_pauli": ("p", (1,)),
    "parse_tableau": ("snn", (1, 2)),
    "write_tableau": ("t", (1,)),
    "apply_sqrt_x": ("tn", (1,)),
    "apply_sqrt_x_dag": ("tn", (1,)),
    "apply_sqrt_y": ("tn", (1,)),
    "apply_sqrt_y_dag": ("tn", (1,)),
    "conjugate_inverse": ("tp", (2, 3)),
    "random_pauli": ("nn", (0,)),
    "random_pauli_nonidentity": ("nn", (0,)),
    "apply_cy": ("tnn", (1, 2)),
    "apply_iswap": ("tnn", (1, 2)),
    "apply_iswap_dag": ("tnn", (1, 2)),
    "apply_sqrt_xx": ("tnn", (1, 2)),
    "invert_circuit": ("nG", (0, 2)),
    "cancel_inverse_pairs": ("nG", (0,)),
    "propagate_pauli": ("Gp", ()),
    "propagate_pauli_back": ("Gp", ()),
    "pauli_to_z_bound": ("n", (0,)),
    "pauli_to_z_circuit": ("p", (1,)),
    "parse_pauli_sparse": ("snn", (1, 2, 3)),
    "write_pauli_sparse": ("p", (1,)),
    "parse_pauli_reversed": ("sn", (1, 2)),
    "write_pauli_reversed": ("p", (1,)),
    "apply_sqrt_xx_dag": ("tnn", (1, 2)),
    "apply_sqrt_yy": ("tnn", (1, 2)),
    "apply_sqrt_yy_dag": ("tnn", (1, 2)),
    "apply_sqrt_zz": ("tnn", (1, 2)),
    "apply_sqrt_zz_dag": ("tnn", (1, 2)),
}
NAMES = tuple(FUNCTIONS)
# The extension gaps that docs/python.md declares: the C ABI has them, the package does not.
GAPS = frozenset(
    {
        "apply_cy",
        "apply_iswap",
        "apply_iswap_dag",
        "apply_sqrt_xx",
        "apply_sqrt_xx_dag",
        "apply_sqrt_yy",
        "apply_sqrt_yy_dag",
        "apply_sqrt_zz",
        "apply_sqrt_zz_dag",
        "pauli_to_z_bound",
    }
)
ROOT = Path(__file__).resolve().parents[2]
LIMIT = 16_777_216
MASK = (1 << 64) - 1


class BadCallError(ValueError):
    """The numbered ABI rejects a row before calling the core."""


@dataclass(frozen=True)
class Row:
    """One R record, retaining raw words without a float round trip."""

    kind: str
    function: str
    case: str
    args: tuple[int, ...]
    expected: str
    status: int
    field: str


def decode_line(line: str) -> Row:
    """Decode a result line for replay and the thread tests."""
    tag, kind, number, case, args, expected, status, field = line.rstrip("\n").split("\t")
    assert tag == "R", tag
    assert kind in {"fixture", "native-random", "oversized-index", "probe"}, kind
    assert field, "missing detail field"
    assert number.isdecimal(), "invalid function number"
    assert int(number) < len(NAMES), "unknown function number"
    for text in (args, expected):
        assert all(
            len(w) == 16 and all(c in "0123456789abcdef" for c in w)
            for w in text.split(",")
            if text
        ), "invalid hex slot"
    return Row(kind, NAMES[int(number)], case, decode_bits(args), expected, int(status), field)


def number_bits(value: int) -> int:
    """Encode a numeric ABI slot rather than a raw u64 word."""
    return struct.unpack("<Q", struct.pack("<d", value))[0]


@dataclass
class Reader:
    """Decode the argument layout specified by the numbered ABI."""

    words: tuple[int, ...]
    at: int = 0

    def read(self, kind: str, count: int | None = None) -> object:
        """Read a descriptor, integer, or exact slice of raw storage words."""
        if kind == "w":
            end = len(self.words) if count is None else self.at + count
            if end > len(self.words):
                raise BadCallError
            result = self.words[self.at : end]
            self.at = end
            return result
        if kind == "n":
            raw = cast("tuple[int, ...]", self.read("w", 1))[0]
            number = struct.unpack("<d", struct.pack("<Q", raw))[0]
            if not 0 <= number <= LIMIT or not number.is_integer():
                raise BadCallError
            return int(number)
        if kind == "g":
            return tuple(self.read("n") for _ in range(3))
        if kind == "G":
            return tuple(self.read("g") for _ in range(cast("int", self.read("n"))))
        if kind == "s":
            return bytes(
                cast("int", self.read("n")) for _ in range(cast("int", self.read("n")))
            ).decode("utf-8")
        n = cast("int", self.read("n"))
        w = (n + 63) // 64
        if kind == "p":
            phase = cast("int", self.read("n"))
            assert phase < 4, "phase above 3"
            x = cast("tuple[int, ...]", self.read("w", w))
            z = cast("tuple[int, ...]", self.read("w", w))
            storage = rp.PauliString(n, x, z, phase)
        else:
            assert kind == "t", kind
            bits = cast("tuple[int, ...]", self.read("w", 4 * n * w))
            signs = cast("tuple[int, ...]", self.read("w", (2 * n + 63) // 64))
            storage = rp.Tableau(n, bits, signs)
        return storage


def random_source(slot: int, row: Row) -> object:
    """Reproduce the native ABI host stream, independently for each call."""
    if row.kind == "native-random":
        lines = (ROOT / "tests/data/random_pauli.tsv").read_text(encoding="utf-8").splitlines()
        data = [line for line in lines if line and not line.startswith("#")]
        cells = dict(
            zip(
                data[0].split("\t"),
                data[int(row.case.split(":")[1])].split("\t"),
                strict=True,
            )
        )
        source = iter(decode_bits(cells["words_hex"]) if cells["words_hex"] != "-" else ())
        return lambda: next(source, 0)
    draw = 0

    def word() -> int:
        nonlocal draw
        draw += 1
        z = (slot << 40) ^ number_bits(draw)
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & MASK
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & MASK
        return z ^ (z >> 31)

    return word


def arguments(row: Row) -> list[object]:
    """Convert wire arguments and supply the package's explicit capacities."""
    layout, integers = FUNCTIONS[row.function]
    if layout == "!":
        # These five reserved ABI numbers have no callable implementation in Rust.
        raise BadCallError
    reader = Reader(row.args)
    args: list[object] = [reader.read(k) for k in layout]
    assert reader.at == len(row.args), "unused arguments"
    name = row.function
    first = args[0]
    n = first.n if isinstance(first, (rp.PauliString, rp.Tableau)) else 0
    if name in {"product", "compose", "inverse", "conjugate", "conjugate_inverse"}:
        args.append(cast("rp.PauliString", args[1]).n if name.startswith("conjugate") else n)
    if name == "conjugate_inverse":
        args.append(2 * ((n + 63) // 64))
    if name.startswith("parse_pauli"):
        args.append(args[-1])
    if name.startswith("write_"):
        args.append(32 * n + 16 if isinstance(first, rp.PauliString) else 8 * n * n + 8 * n)
    if name.startswith("random_"):
        slot = args[1]
        assert isinstance(slot, int)
        args[1] = random_source(slot, row)
    if name == "invert_circuit":
        gates = args[1]
        assert isinstance(gates, tuple)
        args.append(len(gates))
    if name == "pauli_to_z_circuit":
        args.append(3 * n)
    if name == "synthesize":
        args.append((5 * n * n + 7 * n) // 2)
    assert all(isinstance(args[i], int) for i in integers), name
    return args


def result_bits(result: object) -> tuple[int, ...]:
    """Encode public results without interpreting raw storage as floats."""
    if isinstance(result, rp.PauliString):
        return (number_bits(result.n), number_bits(result.phase), *result.x, *result.z)
    if isinstance(result, rp.Tableau):
        return (number_bits(result.n), *result.bits, *result.signs)
    if isinstance(result, str):
        return tuple(number_bits(b) for b in result.encode("utf-8"))
    if isinstance(result, (tuple, list)):
        return tuple(word for item in result for word in result_bits(item))
    assert isinstance(result, int), type(result)
    return (number_bits(result),)


# Reference codes name logical arguments. C codes count length parameters and omit core
# storage names inside descriptors (x, z, bits, signs, w). Index: reference slot - 1.
C_POSITIONS = {
    "parse_pauli": (1, 0, 0),
    "parse_pauli_reversed": (1, 0, 0),
    "parse_pauli_sparse": (1, 3, 0, 0),
    "parse_tableau": (1, 0, 0),
    "write_pauli": (1, 0),
    "write_pauli_sparse": (1, 0),
    "write_pauli_reversed": (1, 0),
    "write_tableau": (1, 0),
    "invert_circuit": (1, 2, 4),
    "propagate_pauli": (1, 3),
    "propagate_pauli_back": (1, 3),
}


def c_status(row: Row) -> int:
    """Map a reference status to the C status that PauliError.status holds."""
    slot = row.status >> 8
    positions = C_POSITIONS.get(row.function)
    if not slot or positions is None:
        return row.status
    assert slot <= len(positions), "unknown reference argument position"
    return (row.status & 255) + 256 * positions[slot - 1]


def compare_call(row: Row) -> str | None:
    """Call the package once; return a diagnostic only when a field differs."""
    status, field, bits = 0, "-", ()
    if row.function in GAPS:
        if hasattr(rp, row.function):
            return f"{row.case} {row.function}: wrapped now; remove it from GAPS and docs"
        return None
    try:
        args = arguments(row)
        result = getattr(rp, row.function)(*args)
        if row.function in {"cancel_inverse_pairs", "synthesize"}:
            assert isinstance(result, tuple)
            result = (len(result), result)
        if row.function == "pauli_to_z_circuit":
            assert isinstance(result, tuple)
            gates, target = result
            assert isinstance(gates, tuple)
            result = (len(gates), target, gates)
        bits = result_bits(result)
    except BadCallError:
        status = 100
    except rp.PauliError as error:
        status, field = error.status, error.name or "-"
    except (AttributeError, TypeError, ValueError) as error:
        return f"{row.case} {row.function}: {type(error).__name__}: {error}"
    expected = c_status(row)
    if (status, field, bits) != (expected, row.field, decode_bits(row.expected)):
        return (
            f"{row.case} {row.function}: status {status}/{expected}, "
            f"field {field}/{row.field}, equal bits {bits == decode_bits(row.expected)}"
        )
    return None


def read_rows() -> tuple[list[Row], int]:
    """Require the generated replay file, including one terminal END count."""
    path = os.environ.get("RICEMATH_PAULI_RESULTS")
    assert path, "RICEMATH_PAULI_RESULTS must name the generated fixture_results.tsv"
    rows, end = [], None
    for line in Path(path).read_text(encoding="utf-8").splitlines():
        assert end is None, "data after END"
        if line.startswith("END "):
            end = int(line[4:])
        else:
            rows.append(decode_line(line))
    assert end is not None, "missing END count"
    return rows, end


def test_fixture_rows_replay() -> None:
    """Given Rust records, when replayed, then status, result bits and field agree."""
    rows, _ = read_rows()
    differences = [message for row in rows if (message := compare_call(row))]
    assert not differences, f"{len(differences)} replay differences; first ten:\n" + "\n".join(
        differences[:10],
    )


def test_replay_backend() -> None:
    """With `RICEMATH_PAULI_EXPECT_PYO3=1` (installed wheel), the replay uses the pyo3 module."""
    if os.environ.get("RICEMATH_PAULI_EXPECT_PYO3") == "1":
        assert rp.BACKEND == "pyo3"
        assert rp.weight.native is importlib.import_module("pyrmathpauli._native_pyo3").weight
    else:
        assert rp.BACKEND in {"pyo3", "ctypes"}


def test_every_function_covered() -> None:
    """Given the file, when counted, then every function has an entry and END agrees."""
    rows, end = read_rows()
    assert len(rows) == end, f"R count {len(rows)} differs from END {end}"
    assert {row.function for row in rows} == set(FUNCTIONS)
    cases = {(row.kind, row.case, row.function) for row in rows}
    assert len(cases) == len(rows), "duplicate row"


def test_results_environment_is_required() -> None:
    """Given no results variable, when reading, then fail and name the variable."""
    with patch.dict(os.environ):
        os.environ.pop("RICEMATH_PAULI_RESULTS", None)
        message = ""
        try:
            read_rows()
        except AssertionError as error:
            message = str(error)
        assert "RICEMATH_PAULI_RESULTS" in message
