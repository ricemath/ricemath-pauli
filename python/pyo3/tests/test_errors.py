# Copyright (c) 2026 Kevin J. Rice
"""The exception classes of the pyo3 module equal those of the ctypes layer (`_errors.py`)."""

from __future__ import annotations

import importlib

import pytest
from pyrmpauli import _errors
from pyrmpauli._native import Detail

# The compiled module: the gate builds it into the venv, so the import is at run time.
native = importlib.import_module("pyrmpauli._native_pyo3")
FIELDS = ("status", "kind", "kind_name", "name", "reason", "position")
FIELDS = (*FIELDS, *(field for _, field in _errors.SET_FIELDS))
# The test hooks of the module (leading underscore: not public API).
CHECK, RAISE_CORE = native.__dict__["_check"], native.__dict__["_raise_core"]
CLASS_NAMES = ["PauliError"] + [cls.__name__ for cls in _errors.KINDS.values()]
# Kinds 1 to 8, each without and with a position, and kind 9, which has no subclass.
STATUSES = [kind + 256 * pos for kind in range(1, 10) for pos in (0, 1, 3)]


def bases(cls: type) -> list[tuple[str, str]]:
    """Return the names of the classes in the MRO, and whether each is local."""
    local = (_errors.__name__, native.__name__)
    return [(c.__name__, "local" if c.__module__ in local else c.__module__) for c in cls.__mro__]


def fields(err: BaseException) -> dict[str, object]:
    """Return the class, message and fields of an exception."""
    head = {"class": type(err).__name__, "message": str(err)}
    return head | {f: getattr(err, f) for f in FIELDS}


def ctypes_error(status: int, field: str, reason: str, numbers: dict[str, int]) -> BaseException:
    """Return the exception that `_errors.check` raises for a detail with `numbers` set."""
    set_bits = sum(bit for bit, name in _errors.SET_FIELDS if name in numbers)
    d = Detail(field=field.encode(), reason=reason.encode(), set=set_bits, **numbers)
    with pytest.raises(_errors.PauliError) as info:
        _errors.check(status, d)
    return info.value


def test_the_pyo3_module_imports() -> None:
    """The cdylib is the abi3 module `pyrmpauli._native_pyo3`."""
    assert native.__name__ == "pyrmpauli._native_pyo3"
    assert str(native.__file__).endswith(".abi3.so")


@pytest.mark.parametrize("name", CLASS_NAMES)
def test_error_classes_match_the_ctypes_layer(name: str) -> None:
    """Name, bases, kind and docstring are equal."""
    ours, theirs = getattr(native, name), getattr(_errors, name)
    assert (ours.__name__, ours.__module__) == (theirs.__name__, "pyrmpauli._native_pyo3")
    assert bases(ours) == bases(theirs)
    assert (ours.kind, ours.__doc__) == (theirs.kind, theirs.__doc__)


def test_kinds_table_matches() -> None:
    """KINDS maps the same kinds to the classes of the same names."""
    ours = {k: c.__name__ for k, c in native.KINDS.items()}
    assert ours == {k: c.__name__ for k, c in _errors.KINDS.items()}
    assert native.MIN_POSITIONED == _errors.MIN_POSITIONED
    assert CHECK(0) is None


@pytest.mark.parametrize("status", STATUSES)
def test_status_maps_to_the_same_class(status: int) -> None:
    """Class, message and fields equal those of the ctypes layer for each status."""
    numbers = {"expected": 7, "found": 3, "index": 12}
    with pytest.raises(native.PauliError) as info:
        CHECK(status, "q", "a reason", **numbers)
    assert fields(info.value) == fields(ctypes_error(status, "q", "a reason", numbers))
    with pytest.raises(native.PauliError) as bare:
        CHECK(status)
    assert fields(bare.value) == fields(ctypes_error(status, "", "", {}))


@pytest.mark.parametrize("kind", range(1, 6))
@pytest.mark.parametrize(
    ("name", "inputs"), [("q", ["n", "q"]), ("x", ["x"]), ("z", ["n"]), ("gate", [])]
)
def test_core_error_maps_to_the_c_status(kind: int, name: str, inputs: list[str]) -> None:
    """A core error gets the C status (kind plus 256 times the input position) and its class."""
    named = kind in (1, 2)
    status = kind + (256 * (inputs.index(name) + 1) if named and name in inputs else 0)
    reason = "the value is out of range" if kind in (1, 4) else ""
    sizes = {"expected": 9, "found": 4}
    numbers = {1: {}, 2: sizes, 3: {}, 4: {"index": 4}, 5: sizes}[kind]
    with pytest.raises(native.PauliError) as info:
        RAISE_CORE(kind, name, 9, 4, inputs)
    expected = ctypes_error(status, name if named else "", reason, numbers)
    assert fields(info.value) == fields(expected)
    assert isinstance(info.value, getattr(native, type(expected).__name__))


def test_raise_core_rejects_unknown_input() -> None:
    """The test hook refuses a name or kind that the crate does not use."""
    with pytest.raises(ValueError, match="unknown input name"):
        RAISE_CORE(1, "nope", 0, 0, [])
    with pytest.raises(ValueError, match="unknown kind"):
        RAISE_CORE(6, "n", 0, 0, [])
