"""The public functions, made from one table through one factory."""

from __future__ import annotations

import ctypes
import enum
import inspect
from collections.abc import Callable, Sequence
from dataclasses import dataclass
from typing import Any

from ._errors import check
from ._native import LIB, PROTOTYPES, RNG, Detail, PauliStruct, TableauStruct

U64 = ctypes.c_uint64


class Letter(enum.IntEnum):
    """Single-qubit Pauli letter codes."""

    I = 0  # noqa: E741
    X = 1
    Y = 2
    Z = 3


class Gate(enum.IntEnum):
    """Gate codes of the header."""

    H = 0
    S = 1
    S_DAG = 2
    X = 3
    Y = 4
    Z = 5
    CX = 6
    CZ = 7
    SWAP = 8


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


def _words(values: Sequence[int]) -> Any:  # noqa: ANN401
    return (U64 * len(values))(*values)


def _size(name: str, n: int) -> int:
    out = ctypes.c_size_t()
    detail = Detail()
    check(getattr(LIB, f"rm_pauli_{name}")(n, ctypes.byref(out), ctypes.byref(detail)), detail)
    return out.value


class _Call:
    """Arguments of one C call and the getters of its results."""

    def __init__(self) -> None:
        self.args: list[Any] = []
        self.results: list[Callable[[], Any]] = []
        self.n = 0
        self.saved: list[BaseException] = []
        self.keep: list[Any] = []

    def pauli(self, p: PauliString) -> Any:  # noqa: ANN401
        """Put a string struct on the arguments."""
        x, z = _words(p.x), _words(p.z)
        s = PauliStruct(p.n, x, z, p.phase)
        self.keep += [x, z, s]
        self.n = p.n
        return s

    def tableau(self, t: Tableau) -> Any:  # noqa: ANN401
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
        self, n: int, bits_len: int | None = None, signs_len: int | None = None
    ) -> None:
        """Add output storage for a tableau."""
        b = _size("tableau_bits_len", n) if bits_len is None else bits_len
        g = _size("tableau_signs_len", n) if signs_len is None else signs_len
        bits, signs = _words([0] * b), _words([0] * g)
        s = TableauStruct(n, bits, signs)
        self.args.append(ctypes.byref(s))
        self.results.append(lambda: Tableau(s.n, tuple(bits), tuple(signs)))

    def callback(self, source: Callable[[], int]) -> None:
        """Wrap a Python callable; keep the first exception and return 0 for it."""

        def wrapper(_ctx: object) -> int:
            try:
                return int(source()) & 0xFFFFFFFFFFFFFFFF
            except BaseException as exc:  # noqa: BLE001
                self.saved.append(exc)
                return 0

        cb = RNG(wrapper)
        self.keep.append(cb)
        self.args += [cb, None]

    def scalar(self, ctype: Any, convert: Callable[[Any], Any]) -> None:  # noqa: ANN401
        """Add a scalar output."""
        out = ctype()
        self.args.append(ctypes.byref(out))
        self.results.append(lambda: convert(out.value))

    def add(self, kind: str, values: list[Any]) -> None:  # noqa: C901, PLR0912
        """Handle one argument kind."""
        v = values[0] if values else None
        if kind in ("n", "q"):
            self.args.append(v)
            self.n = v
        elif kind == "P":
            self.args.append(ctypes.byref(self.pauli(v)))
        elif kind == "T":
            self.args.append(ctypes.byref(self.tableau(v)))
        elif kind == "Tm":
            s = self.tableau(v)
            self.args.append(ctypes.byref(s))
            self.results.append(
                lambda: Tableau(s.n, tuple(s.bits[: len(v.bits)]), tuple(s.signs[: len(v.signs)]))
            )
        elif kind == "Po":
            self.pauli_out(v)
        elif kind == "To":
            self.tableau_out(v)
        elif kind == "Tp":
            self.tableau_out(0, values[0], values[1])
        elif kind == "W":
            self.args += [_words(v), len(v)]
        elif kind == "Wk":
            self.args += [_words([0] * v), v]
        elif kind == "s":
            data = v.encode()
            self.keep.append(data)
            self.args += [data, len(data)]
        elif kind == "buf":
            buf, length = ctypes.create_string_buffer(v), ctypes.c_size_t()
            self.args += [buf, v, ctypes.byref(length)]
            self.results.append(lambda: buf.raw[: length.value].decode())
        elif kind == "rng":
            self.callback(v)
        elif kind == "supp":
            out, count = _words([0] * self.n), ctypes.c_size_t()
            self.args += [out, self.n, ctypes.byref(count)]
            self.results.append(lambda: tuple(out[: count.value]))
        elif kind == "sz":
            self.scalar(ctypes.c_size_t, int)
        elif kind == "u8":
            self.scalar(ctypes.c_uint8, int)
        else:
            self.scalar(ctypes.c_int32, bool)


# kind: (Python parameters consumed, annotation of each)
CONSUMES = {
    "n": ("int",),
    "q": ("int",),
    "P": ("PauliString",),
    "T": ("Tableau",),
    "Tm": ("Tableau",),
    "Po": ("int",),
    "To": ("int",),
    "Tp": ("int", "int"),
    "W": ("Sequence[int]",),
    "Wk": ("int",),
    "s": ("str",),
    "buf": ("int",),
    "rng": ("Callable[[], int]",),
    "supp": (),
    "sz": (),
    "u8": (),
    "bool": (),
}
RETURNS = {
    "sz": "int",
    "u8": "int",
    "bool": "bool",
    "supp": "tuple[int, ...]",
    "Po": "PauliString",
    "To": "Tableau",
    "Tp": "Tableau",
    "Tm": "Tableau",
    "buf": "str",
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
)


def _make(name: str, params: tuple[str, ...]) -> Callable[..., Any]:
    kinds = PROTOTYPES[name]
    notes = [a for k in kinds for a in CONSUMES[k]]
    cfunc = getattr(LIB, f"rm_pauli_{name}")

    def function(*args: Any) -> Any:  # noqa: ANN401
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


PUBLIC = {name: _make(name, params) for name, params in FUNCTIONS}


def version() -> str:
    """Return the library version."""
    return (LIB.rm_pauli_version() or b"").decode()
