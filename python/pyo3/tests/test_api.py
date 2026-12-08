# Copyright (c) 2026 Kevin J. Rice
"""The public functions of the pyo3 module equal those of the ctypes layer.

Names, signatures (parameter names, kinds and defaults), results and error classes are compared.
The source modules that the pyo3 module does not have yet are listed in `PENDING`.
"""

from __future__ import annotations

import array
import importlib
import inspect
from typing import TYPE_CHECKING, Any

import pyrmathpauli
import pytest
from pyrmathpauli import PauliString, Tableau
from pyrmathpauli._functions import PUBLIC

if TYPE_CHECKING:
    from collections.abc import Callable

native = importlib.import_module("pyrmathpauli._native_pyo3")

# Public functions of the ctypes layer that are not in the pyo3 module yet, by source module.
PENDING = {
    "circuit": (
        "apply_gate",
        "apply_circuit",
        "invert_circuit",
        "cancel_inverse_pairs",
    ),
    "circuit (propagate)": ("propagate_pauli", "propagate_pauli_back"),
    "inverse": ("inverse", "conjugate_inverse"),
    "random": ("random_clifford", "random_pauli", "random_pauli_nonidentity"),
    "synthesis": ("synthesis_bound", "synthesize", "pauli_to_z_circuit"),
    "text": (
        "parse_pauli",
        "write_pauli",
        "parse_pauli_sparse",
        "write_pauli_sparse",
        "parse_pauli_reversed",
        "write_pauli_reversed",
    ),
    "tableau_text": ("parse_tableau", "write_tableau"),
}
PENDING_NAMES = {name for names in PENDING.values() for name in names}
NAMES = sorted(
    n
    for n in vars(native)
    if not n.startswith("_") and inspect.isbuiltin(vars(native)[n])
)
SINGLE = (
    "h",
    "s",
    "s_dag",
    "x",
    "y",
    "z",
    "sqrt_x",
    "sqrt_x_dag",
    "sqrt_y",
    "sqrt_y_dag",
)

I2 = pyrmathpauli.parse_tableau("+XI,+IX,+ZI,+IZ", 16, 1)
T2 = PUBLIC["apply_cx"](PUBLIC["apply_h"](I2, 0), 0, 1)
T2B = PUBLIC["apply_x"](PUBLIC["apply_s"](PUBLIC["apply_h"](I2, 1), 0), 1)
T3 = PUBLIC["apply_s"](
    pyrmathpauli.parse_tableau("+XII,+IXI,+IIX,+ZII,+IZI,+IIZ", 16, 1), 2
)
P2 = pyrmathpauli.parse_pauli("-iXY", 1, 1)
Q2 = pyrmathpauli.parse_pauli("+ZY", 1, 1)
P3 = pyrmathpauli.parse_pauli("+XYZ", 1, 1)
P70 = PauliString(70, (1 << 63 | 5, 3), (6, 1 << 5), 2)
ZERO = PauliString(0, (), (), 0)
BAD_PHASE = PauliString(2, (1,), (0,), 4)
SHORT = PauliString(70, (1,), (1,), 0)
BAD_T = Tableau(0, (), ())


def outcome(f: Callable[..., Any], *args: object) -> tuple[str, object]:
    """Return ("ok", result) or ("raises", class name) for `f(*args)`."""
    try:
        return ("ok", f(*args))
    except (
        pyrmathpauli.PauliError,
        native.PauliError,
        TypeError,
        ValueError,
        OverflowError,
    ) as exc:
        return ("raises", type(exc).__name__)


# name, argument tuples: valid inputs first, then inputs that make the ctypes layer raise.
CASES: list[tuple[str, tuple[object, ...]]] = [
    *(("words", (n,)) for n in (1, 64, 65, 200)),
    *(("tableau_bits_len", (n,)) for n in (1, 2, 70, 0)),
    *(("tableau_signs_len", (n,)) for n in (1, 2, 70, 0)),
    *(("weight", (p,)) for p in (P2, P3, P70, ZERO, BAD_PHASE)),
    *(("support", (p,)) for p in (P2, P3, P70, ZERO, BAD_PHASE)),
    *(
        ("product", a)
        for a in ((P2, Q2, 2), (P70, P70, 70), (P2, P3, 2), (P2, Q2, 3), (P2, Q2, 0))
    ),
    *(("product", a) for a in ((ZERO, Q2, 2), (P2, BAD_PHASE, 2))),
    *(
        ("symplectic_inner_product", a)
        for a in ((P2, Q2), (P2, P2), (P2, P3), (ZERO, P2))
    ),
    *(("commutes", a) for a in ((P2, Q2), (P70, P70), (P2, P3), (P2, BAD_PHASE))),
    *(
        ("is_symplectic", a)
        for a in ((2, T2.bits), (3, T3.bits), (2, (0,) * len(T2.bits)), (2, (1,)))
    ),
    *(("is_symplectic", a) for a in ((0, ()), (2, T3.bits))),
    *(
        (f"apply_{g}", (t, q))
        for g in SINGLE
        for t, q in ((T2, 0), (T2, 1), (T3, 2), (T2, 2), (BAD_T, 0))
    ),
    *(
        (f"apply_{g}", a)
        for g in ("cx", "cz", "swap")
        for a in ((T2, 0, 1), (T3, 2, 0))
    ),
    *(
        (f"apply_{g}", a)
        for g in ("cx", "cz", "swap")
        for a in ((T2, 0, 0), (T2, 0, 2), (BAD_T, 0, 1))
    ),
    *(
        ("conjugate", a)
        for a in (
            (T2, P2, 2),
            (T3, P3, 3),
            (T2, P3, 3),
            (T2, P2, 3),
            (T2, P2, 0),
            (BAD_T, P2, 2),
        )
    ),
    *(
        ("compose", a)
        for a in ((T2, T2B, 2), (T3, T3, 3), (T2, T3, 2), (T2, T2B, 3), (T2, T2B, 0))
    ),
]


def test_every_public_name_exists() -> None:
    """Each pyo3 function is a public function of the ctypes layer; the rest are pending."""
    assert NAMES, "the pyo3 module has no public function"
    assert set(NAMES) <= set(PUBLIC)
    assert set(NAMES) <= set(getattr(pyrmathpauli, "__all__", ()))
    assert set(PUBLIC) - set(NAMES) == PENDING_NAMES


@pytest.mark.parametrize("name", NAMES)
def test_signatures_match(name: str) -> None:
    """Parameter names, kinds and defaults are equal (annotations are not compared)."""

    def shape(f: Callable[..., Any]) -> list[tuple[str, object, object]]:
        return [
            (p.name, p.kind, p.default)
            for p in inspect.signature(f).parameters.values()
        ]

    assert shape(getattr(native, name)) == shape(PUBLIC[name])


@pytest.mark.parametrize(("name", "args"), CASES)
def test_results_and_error_classes_match(name: str, args: tuple[object, ...]) -> None:
    """The same inputs give the same result, or the same exception class."""
    assert outcome(getattr(native, name), *args) == outcome(PUBLIC[name], *args)


@pytest.mark.parametrize("name", NAMES)
def test_each_function_has_a_case(name: str) -> None:
    """Each pyo3 function is compared on at least one input that raises."""
    raising = [
        a for n, a in CASES if n == name and outcome(PUBLIC[n], *a)[0] == "raises"
    ]
    assert raising or name == "words"


def buffers() -> list[object]:
    """The bit words of T2 as an array, a memoryview and bytes of the same items."""
    words = array.array("Q", T2.bits)
    return [
        words,
        memoryview(words),
        bytes(T2.bits),
        memoryview(bytes(T2.bits)),
        list(T2.bits),
    ]


@pytest.mark.parametrize(
    "bits", buffers(), ids=["array", "memoryview", "bytes", "bytes-view", "list"]
)
def test_buffer_protocol_inputs(bits: object) -> None:
    """A buffer slice input gives the same result as in the ctypes layer."""
    assert outcome(native.is_symplectic, 2, bits) == outcome(
        PUBLIC["is_symplectic"], 2, bits
    )
    assert native.is_symplectic(2, array.array("Q", T2.bits)) is True


@pytest.mark.parametrize(
    "bits",
    [
        array.array("d", [1.0] * len(T2.bits)),
        memoryview(array.array("Q", T2.bits * 2))[::2],
        ["a"],
        5,
    ],
    ids=["float-array", "strided", "text-items", "not-iterable"],
)
def test_bad_buffer_is_rejected(bits: object) -> None:
    """A wrong-dtype or non-contiguous buffer behaves as in the ctypes layer."""
    assert outcome(native.is_symplectic, 2, bits) == outcome(
        PUBLIC["is_symplectic"], 2, bits
    )


def test_bad_buffer_raises_type_error() -> None:
    """A float buffer raises TypeError in both layers."""
    floats = array.array("d", [1.0] * len(T2.bits))
    with pytest.raises(TypeError):
        native.is_symplectic(2, floats)
    with pytest.raises(TypeError):
        PUBLIC["is_symplectic"](2, floats)


def test_source_has_no_unsafe_and_no_numpy() -> None:
    """The pyo3 crate has no unsafe block and no numpy dependency."""
    from pathlib import Path

    root = Path(__file__).resolve().parents[1]
    for path in (root / "src").glob("*.rs"):
        assert "unsafe" not in path.read_text().replace("forbid(unsafe_code)", "")
    assert "numpy" not in (root / "Cargo.toml").read_text()


def test_stubs_cover_the_pyo3_functions() -> None:
    """The stub file `_native_pyo3.pyi` has a def with the same parameter names for each function."""
    import ast
    from pathlib import Path

    stub = Path(__file__).resolve().parents[2] / "pyrmathpauli" / "_native_pyo3.pyi"
    defs = {
        node.name: [a.arg for a in node.args.args]
        for node in ast.parse(stub.read_text()).body
        if isinstance(node, ast.FunctionDef)
    }
    for name in NAMES:
        params = list(inspect.signature(getattr(native, name)).parameters)
        assert defs.get(name) == params, name
