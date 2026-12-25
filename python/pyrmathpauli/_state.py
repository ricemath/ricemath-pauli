# Copyright (c) 2026 Kevin J. Rice
"""Stabilizer states and measurement over the C library (ctypes only)."""

from __future__ import annotations

import ctypes
from typing import TYPE_CHECKING, NamedTuple

from ._errors import check
from ._functions import PauliString, Tableau, _GateStruct, _size, _words
from ._native import LIB, Detail, PauliStruct, TableauStruct

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence


class Measurement(NamedTuple):
    """Result of a measurement: `outcome` is True for the eigenvalue -1."""

    outcome: bool
    random: bool


def _call(name: str, *args: object) -> None:
    detail = Detail()
    check(getattr(LIB, f"rm_pauli_{name}")(*args, ctypes.byref(detail)), detail)


def _tableau(t: Tableau) -> tuple[TableauStruct, Callable[[], Tableau]]:
    bits, signs = _words(t.bits), _words(t.signs)
    s = TableauStruct(t.n, bits, signs)
    return s, lambda: Tableau(t.n, tuple(bits), tuple(signs))


def _pauli(p: PauliString) -> tuple[PauliStruct, tuple[object, ...]]:
    x, z = _words(p.x), _words(p.z)
    return PauliStruct(p.n, x, z, p.phase), (x, z)


def state_work_len(n: int) -> int:
    """Return the number of work words that a measurement of `n` qubits needs."""
    return _size("state_work_len", n)


def canonical_rows_len(n: int) -> int:
    """Return the number of row words of the canonical form of `n` qubits."""
    return _size("canonical_rows_len", n)


def zero_state(n: int) -> Tableau:
    """Return the state |0...0> of `n` qubits."""
    t = Tableau(n, (0,) * _size("tableau_bits_len", n), (0,) * _size("tableau_signs_len", n))
    s, get = _tableau(t)
    _call("zero_state", ctypes.byref(s))
    return get()


def state_apply_circuit(state: Tableau, gates: Sequence[tuple[int, int, int]]) -> Tableau:
    """Apply gates (kind, a, b) in time order; return the new state."""
    s, get = _tableau(state)
    arr = (_GateStruct * len(gates))(*(_GateStruct(*g) for g in gates))
    _call("state_apply_circuit", ctypes.byref(s), arr, len(gates))
    return get()


def state_apply_gate(state: Tableau, gate: tuple[int, int, int]) -> Tableau:
    """Apply one gate (kind, a, b); return the new state."""
    s, get = _tableau(state)
    _call("state_apply_gate", ctypes.byref(s), ctypes.byref(_GateStruct(*gate)))
    return get()


def _measure(
    name: str, state: Tableau, arg: object, random_bit: bool  # noqa: FBT001
) -> tuple[Tableau, Measurement]:
    s, get = _tableau(state)
    work = _words([0] * state_work_len(state.n))
    outcome, random = ctypes.c_int32(), ctypes.c_int32()
    _call(name, ctypes.byref(s), arg, int(random_bit), work, len(work), ctypes.byref(outcome),
          ctypes.byref(random))
    return get(), Measurement(bool(outcome.value), bool(random.value))


def measure_z(
    state: Tableau, qubit: int, random_bit: bool = False  # noqa: FBT001, FBT002 (public positional API)
) -> tuple[Tableau, Measurement]:
    """Measure `qubit` in the Z basis; `random_bit` is the outcome when it is random."""
    return _measure("measure_z", state, qubit, random_bit)


def reset_z(
    state: Tableau, qubit: int, random_bit: bool = False  # noqa: FBT001, FBT002 (public positional API)
) -> tuple[Tableau, Measurement]:
    """Measure `qubit`, then flip it to |0> when the outcome was -1."""
    return _measure("reset_z", state, qubit, random_bit)


def measure_pauli(
    state: Tableau, pauli: PauliString, random_bit: bool = False  # noqa: FBT001, FBT002 (public positional API)
) -> tuple[Tableau, Measurement]:
    """Measure a Pauli string with phase 0 or 2."""
    s, get = _tableau(state)
    p, keep = _pauli(pauli)
    work = _words([0] * state_work_len(state.n))
    outcome, random = ctypes.c_int32(), ctypes.c_int32()
    _call("measure_pauli", ctypes.byref(s), ctypes.byref(p), int(random_bit), work, len(work),
          ctypes.byref(outcome), ctypes.byref(random))
    del keep
    return get(), Measurement(bool(outcome.value), bool(random.value))


def expectation(state: Tableau, pauli: PauliString) -> int:
    """Return the expectation of a Pauli string: 1, -1, or 0 when the outcome is random."""
    s, _ = _tableau(state)
    p, keep = _pauli(pauli)
    work = _words([0] * state_work_len(state.n))
    out = ctypes.c_int32()
    _call("expectation", ctypes.byref(s), ctypes.byref(p), work, len(work), ctypes.byref(out))
    del keep
    return out.value


def stabilizer_canonical_form(state: Tableau) -> tuple[tuple[int, ...], tuple[int, ...]]:
    """Return the canonical stabilizer rows and sign words of a state."""
    s, _ = _tableau(state)
    rows = _words([0] * canonical_rows_len(state.n))
    signs = _words([0] * _size("words", state.n))
    _call("stabilizer_canonical_form", ctypes.byref(s), rows, len(rows), signs, len(signs))
    return tuple(rows), tuple(signs)


def states_equal(a: Tableau, b: Tableau) -> bool:
    """Return True when the two states are the same state."""
    sa, _ = _tableau(a)
    sb, _ = _tableau(b)
    work = _words([0] * state_work_len(a.n))
    out = ctypes.c_int32()
    _call("states_equal", ctypes.byref(sa), ctypes.byref(sb), work, len(work), ctypes.byref(out))
    return bool(out.value)


STATE = {
    f.__name__: f
    for f in (
        state_work_len, canonical_rows_len, zero_state, state_apply_gate, state_apply_circuit,
        measure_z, measure_pauli, expectation, reset_z, stabilizer_canonical_form, states_equal,
    )
}


def _prototypes() -> None:
    sz, p64 = ctypes.c_size_t, ctypes.POINTER(ctypes.c_uint64)
    for name in STATE:
        getattr(LIB, f"rm_pauli_{name}").restype = ctypes.c_int32
    del sz, p64


_prototypes()
