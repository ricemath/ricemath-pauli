# Copyright (c) 2026 Kevin J. Rice
"""The public functions, made from one table through one factory."""

from __future__ import annotations

import ctypes
import enum
import inspect
from dataclasses import dataclass
from typing import TYPE_CHECKING, Any

from ._errors import check
from ._native import LIB, PROTOTYPES, RNG, Detail, PauliStruct, TableauStruct

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence

U64 = ctypes.c_uint64
Value = Any
CAUGHT = BaseException


Letter = enum.IntEnum("Letter", {"I": 0, "X": 1, "Y": 2, "Z": 3})
Gate = enum.IntEnum(
    "Gate",
    {"H": 0, "S": 1, "S_DAG": 2, "X": 3, "Y": 4, "Z": 5, "CX": 6, "CZ": 7, "SWAP": 8},
)


@dataclass(frozen=True)
class PauliString:
    """`n` qubits, x and z words, phase as the exponent of i."""

    n: int
    x: tuple[int, ...]
    z: tuple[int, ...]
    phase: int


@dataclass(frozen=True)
class Tableau:
    """`n` qubits, row bits and sign words."""

    n: int
    bits: tuple[int, ...]
    signs: tuple[int, ...]


class _GateStruct(ctypes.Structure):
    """C gate descriptor: kind and two qubit indices."""

    _fields_ = (("kind", ctypes.c_int32), ("a", ctypes.c_size_t), ("b", ctypes.c_size_t))


PART2 = {
    "parse_pauli_sparse": (("s", "n", "pparse"), ("s", "n", "x", "z")),
    "write_pauli_sparse": (("pin", "buf"), ("p", "w")),
    "parse_pauli_reversed": (("s", "pparse"), ("s", "x", "z")),
    "write_pauli_reversed": (("pin", "buf"), ("p", "w")),
    "invert_circuit": (("n", "gin", "gout"), ("n", "gates", "out")),
    "cancel_inverse_pairs": (("n", "gmut"), ("n", "gates")),
    "propagate_pauli": (("gin", "pmut"), ("gates", "p")),
    "propagate_pauli_back": (("gin", "pmut"), ("gates", "p")),
    "pauli_to_z_circuit": (("pin", "gcount", "sz"), ("p", "gates")),
}
PROTOTYPES.update({name: entry[0] for name, entry in PART2.items()})


def _words(values: Sequence[int]) -> Value:
    return (U64 * len(values))(*values)


def _size(name: str, n: int) -> int:
    out = ctypes.c_size_t()
    detail = Detail()
    check(getattr(LIB, f"rm_pauli_{name}")(n, ctypes.byref(out), ctypes.byref(detail)), detail)
    return out.value


class _Call:
    """Arguments of one C call and the getters of its results."""

    def __init__(self) -> None:
        self.args: list[Value] = []
        self.results: list[Callable[[], Value]] = []
        self.n = 0
        self.saved: list[BaseException] = []
        self.keep: list[Value] = []

    def pauli(self, p: PauliString) -> Value:
        """Put a string struct on the arguments."""
        x, z = _words(p.x), _words(p.z)
        s = PauliStruct(p.n, x, z, p.phase)
        self.keep += [x, z, s]
        self.n = p.n
        return s

    def tableau(self, t: Tableau) -> Value:
        """Put a tableau struct on the arguments."""
        bits, signs = _words(t.bits), _words(t.signs)
        s = TableauStruct(t.n, bits, signs)
        self.keep += [bits, signs, s]
        self.n = t.n
        return s

    def pauli_out(self, n: int) -> None:
        """Add output storage for a string of `n` qubits."""
        w = _size("words", n)
        x, z = _words([0] * w), _words([0] * w)
        s = PauliStruct(n, x, z, 0)
        self.args.append(ctypes.byref(s))
        self.results.append(lambda: PauliString(n, tuple(x), tuple(z), s.phase))

    def tableau_out(
        self,
        n: int,
        bits_len: int | None = None,
        signs_len: int | None = None,
    ) -> None:
        """Add output storage for a tableau."""
        b = _size("tableau_bits_len", n) if bits_len is None else bits_len
        g = _size("tableau_signs_len", n) if signs_len is None else signs_len
        bits, signs = _words([0] * b), _words([0] * g)
        s = TableauStruct(n, bits, signs)
        self.args.append(ctypes.byref(s))

        def result() -> Tableau:
            b, g = _size("tableau_bits_len", s.n), _size("tableau_signs_len", s.n)
            return Tableau(s.n, tuple(bits[:b]), tuple(signs[:g]))

        self.results.append(result)

    def k_pparse(self, x: int, z: int) -> None:
        """Parse into word capacities, returning only the used words."""
        capacity = min(x, z)
        xbuf, zbuf = _words([0] * capacity), _words([0] * capacity)
        out = PauliStruct(self.n, xbuf, zbuf, 0)
        self.args += [ctypes.byref(out), capacity]

        def result() -> PauliString:
            words = (out.n + 63) // 64
            return PauliString(out.n, tuple(xbuf[:words]), tuple(zbuf[:words]), out.phase)

        self.results.append(result)

    def k_pmut(self, p: PauliString) -> None:
        """Return a changed copy of the input Pauli."""
        out = self.pauli(p)
        self.args.append(ctypes.byref(out))
        self.results.append(
            lambda: PauliString(p.n, tuple(out.x[: len(p.x)]), tuple(out.z[: len(p.z)]), out.phase),
        )

    def k_gin(self, gates: Sequence[tuple[int, int, int]]) -> None:
        """Input gate descriptors."""
        self.args += [(_GateStruct * len(gates))(*(_GateStruct(*g) for g in gates)), len(gates)]

    def k_gate(self, gate: tuple[int, int, int]) -> None:
        """One input gate descriptor."""
        self.args.append(ctypes.byref(_GateStruct(*gate)))

    def k_swork(self) -> None:
        """Scratch tableau for the input tableau; not returned."""
        n = self.n
        bits = _words([0] * _size("tableau_bits_len", n))
        signs = _words([0] * _size("tableau_signs_len", n))
        s = TableauStruct(n, bits, signs)
        self.keep += [bits, signs, s]
        self.args.append(ctypes.byref(s))

    def k_gout(self, capacity: int) -> None:
        """Output gate descriptors."""
        out = (_GateStruct * capacity)()
        self.args += [out, capacity]
        self.results.append(lambda: tuple((g.kind, g.a, g.b) for g in out))

    def k_gcount(self, capacity: int) -> None:
        """Output gates with a returned prefix length."""
        self.k_gout(capacity)
        out = self.args[-2]
        count = ctypes.c_size_t()
        self.args.append(ctypes.byref(count))
        self.results[-1] = lambda: tuple((g.kind, g.a, g.b) for g in out[: count.value])

    def k_gmut(self, gates: Sequence[tuple[int, int, int]]) -> None:
        """Copy gates and return the retained prefix."""
        self.k_gin(gates)
        out, count = self.args[-2], ctypes.c_size_t()
        self.args.append(ctypes.byref(count))
        self.results.append(lambda: tuple((g.kind, g.a, g.b) for g in out[: count.value]))

    def callback(self, source: Callable[[], int]) -> None:
        """Wrap a Python callable; keep the first exception and return 0 for it."""

        def wrapper(_ctx: object) -> int:
            try:
                return source() & 0xFFFFFFFFFFFFFFFF
            except CAUGHT as exc:
                self.saved.append(exc)
                return 0

        cb = RNG(wrapper)
        self.keep.append(cb)
        self.args += [cb, None]

    def scalar(self, ctype: Value, convert: Callable[[Value], Value]) -> None:
        """Add a scalar output."""
        out = ctype()
        self.args.append(ctypes.byref(out))
        self.results.append(lambda: convert(out.value))

    def add(self, kind: str, values: list[Value]) -> None:
        """Handle one argument kind."""
        handlers = {
            "pparse": self.k_pparse,
            "pmut": self.k_pmut,
            "gin": self.k_gin,
            "gout": self.k_gout,
            "gcount": self.k_gcount,
            "gmut": self.k_gmut,
            "gate": self.k_gate,
            "swork": self.k_swork,
        }
        handlers.get(kind, getattr(self, f"k_{kind}"))(*values)

    def k_n(self, v: int) -> None:
        """Size argument."""
        self.args.append(v)
        self.n = v

    k_q = k_n

    def k_pin(self, v: PauliString) -> None:
        """Input string."""
        self.args.append(ctypes.byref(self.pauli(v)))

    def k_tin(self, v: Tableau) -> None:
        """Input tableau."""
        self.args.append(ctypes.byref(self.tableau(v)))

    def k_tmut(self, v: Tableau) -> None:
        """Tableau changed in place."""
        s = self.tableau(v)
        self.args.append(ctypes.byref(s))
        self.results.append(
            lambda: Tableau(s.n, tuple(s.bits[: len(v.bits)]), tuple(s.signs[: len(v.signs)])),
        )

    def k_pout(self, v: int) -> None:
        """Add a string output."""
        self.pauli_out(v)

    def k_tout(self, v: int) -> None:
        """Tableau output."""
        self.tableau_out(v)

    def k_tparse(self, bits_len: int, signs_len: int) -> None:
        """Parse output."""
        self.tableau_out(0, bits_len, signs_len)
        self.args += [bits_len, signs_len]

    def k_win(self, v: Sequence[int]) -> None:
        """Input words."""
        self.args += [_words(v), len(v)]

    def k_work(self, v: int) -> None:
        """Scratch words."""
        self.args += [_words([0] * v), v]

    def k_s(self, v: str) -> None:
        """Text input."""
        data = v.encode()
        self.keep.append(data)
        self.args += [data, len(data)]

    def k_buf(self, v: int) -> None:
        """Text output."""
        buf, length = ctypes.create_string_buffer(v), ctypes.c_size_t()
        self.args += [buf, v, ctypes.byref(length)]

        def text() -> str:
            return buf.raw[: length.value].decode()

        self.results.append(text)

    def k_rng(self, v: Callable[[], int]) -> None:
        """Add the callback."""
        self.callback(v)

    def k_supp(self) -> None:
        """Support output."""
        out, count = _words([0] * self.n), ctypes.c_size_t()
        self.args += [out, self.n, ctypes.byref(count)]
        self.results.append(lambda: tuple(out[: count.value]))

    def k_sz(self) -> None:
        """Size output."""
        self.scalar(ctypes.c_size_t, int)

    def k_u8(self) -> None:
        """Byte output."""
        self.scalar(ctypes.c_uint8, int)

    def k_bool(self) -> None:
        """Flag output."""
        self.scalar(ctypes.c_int32, bool)


# kind: (Python parameters consumed, annotation of each)
CONSUMES = {
    "n": ("int",),
    "q": ("int",),
    "pin": ("PauliString",),
    "tin": ("Tableau",),
    "tmut": ("Tableau",),
    "pout": ("int",),
    "tout": ("int",),
    "tparse": ("int", "int"),
    "win": ("Sequence[int]",),
    "work": ("int",),
    "s": ("str",),
    "buf": ("int",),
    "rng": ("Callable[[], int]",),
    "supp": (),
    "sz": (),
    "u8": (),
    "bool": (),
    "pparse": ("int", "int"),
    "pmut": ("PauliString",),
    "gin": ("Sequence[tuple[int, int, int]]",),
    "gout": ("int",),
    "gcount": ("int",),
    "gmut": ("Sequence[tuple[int, int, int]]",),
    "gate": ("tuple[int, int, int]",),
    "swork": (),
}

RETURNS = {
    "sz": "int",
    "u8": "int",
    "bool": "bool",
    "supp": "tuple[int, ...]",
    "pout": "PauliString",
    "tout": "Tableau",
    "tparse": "Tableau",
    "tmut": "Tableau",
    "buf": "str",
    "pparse": "PauliString",
    "pmut": "PauliString",
    "gout": "tuple[tuple[int, int, int], ...]",
    "gcount": "tuple[tuple[int, int, int], ...]",
    "gmut": "tuple[tuple[int, int, int], ...]",
}


# name, parameter names in C order (the Rust parameter names)
FUNCTIONS = (
    ("words", ("n",)),
    ("tableau_bits_len", ("n",)),
    ("tableau_signs_len", ("n",)),
    ("weight", ("p",)),
    ("support", ("p",)),
    ("product", ("a", "b", "out")),
    ("symplectic_inner_product", ("a", "b")),
    ("commutes", ("a", "b")),
    ("apply_h", ("t", "q")),
    ("apply_s", ("t", "q")),
    ("apply_s_dag", ("t", "q")),
    ("apply_x", ("t", "q")),
    ("apply_y", ("t", "q")),
    ("apply_z", ("t", "q")),
    ("is_symplectic", ("n", "bits")),
    ("conjugate", ("t", "p", "out")),
    ("compose", ("first", "second", "out")),
    ("inverse", ("t", "out")),
    ("random_clifford", ("out", "rng")),
    ("parse_tableau", ("s", "bits", "signs")),
    ("write_tableau", ("t", "w")),
    ("apply_sqrt_x", ("t", "q")),
    ("apply_sqrt_x_dag", ("t", "q")),
    ("apply_sqrt_y", ("t", "q")),
    ("apply_sqrt_y_dag", ("t", "q")),
    ("conjugate_inverse", ("t", "p", "out", "work")),
    ("random_pauli", ("out", "rng")),
    ("random_pauli_nonidentity", ("out", "rng")),
    ("apply_cx", ("t", "control", "target")),
    ("apply_cz", ("t", "a", "b")),
    ("apply_swap", ("t", "a", "b")),
    ("apply_gate", ("t", "gate")),
    ("apply_circuit", ("t", "gates")),
    ("synthesis_bound", ("n",)),
    ("synthesize", ("t", "gates")),
    ("parse_pauli", ("s", "x", "z")),
    ("write_pauli", ("p", "w")),
)


def _make(name: str, params: tuple[str, ...]) -> Callable[..., Value]:
    kinds = PROTOTYPES[name]
    notes = [a for k in kinds for a in CONSUMES[k]]
    cfunc = getattr(LIB, f"rm_pauli_{name}")

    def function(*args: Value) -> Value:
        call, rest = _Call(), list(args)
        for kind in kinds:
            take = len(CONSUMES[kind])
            call.add(kind, rest[:take])
            rest = rest[take:]
        detail = Detail()
        code = cfunc(*call.args, ctypes.byref(detail))
        if call.saved:
            raise call.saved[0]
        check(code, detail)
        found = [g() for g in call.results]
        return found[0] if len(found) == 1 else (tuple(found) if found else None)

    returned = next((RETURNS[k] for k in reversed(kinds) if k in RETURNS), "None")
    function.__name__ = function.__qualname__ = name
    function.__doc__ = f"Call `rm_pauli_{name}({', '.join(params)}, detail)`; returns {returned}."
    function.__signature__ = inspect.Signature(  # type: ignore[attr-defined]
        [
            inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD, annotation=a)
            for p, a in zip(params, notes, strict=True)
        ],
        return_annotation=returned,
    )
    return function


PUBLIC = {
    name: _make(name, params)
    for name, params in (*FUNCTIONS, *((n, e[1]) for n, e in PART2.items()))
}


def version() -> str:
    """Return the library version."""
    return (LIB.rm_pauli_version() or b"").decode()
