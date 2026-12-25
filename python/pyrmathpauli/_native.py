# Copyright (c) 2026 Kevin J. Rice
"""Load the C library and mirror its structs and prototypes with ctypes."""

from __future__ import annotations

import ctypes
import importlib.util
import os
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SUFFIX = {"darwin": ".dylib", "win32": ".dll"}.get(sys.platform, ".so")
PREFIX = "" if sys.platform == "win32" else "lib"
NAME = f"{PREFIX}ricemath_pauli_capi{SUFFIX}"
BUNDLED = Path(__file__).resolve().parent / "_lib" / NAME
DEFAULT = ROOT / "target" / "release" / NAME
ENV = "RICEMATH_PAULI_LIB"

# Argument kinds in C order. Outputs and `detail` come last; `detail` is added by the caller.
# n: size_t; q: size_t; P/T: const string/tableau; Pm/Tm: string/tableau updated in place;
# Po/To: output storage for n qubits; W: input words with length; Wk: scratch words;
# s: text with length; buf: text output; rng: callback with ctx; supp: support output;
# sz/bool/u8: scalar outputs; Tp: parse output with bits_len and signs_len.
PROTOTYPES: dict[str, tuple[str, ...]] = {
    "words": ("n", "sz"),
    "tableau_bits_len": ("n", "sz"),
    "tableau_signs_len": ("n", "sz"),
    "weight": ("pin", "sz"),
    "support": ("pin", "supp"),
    "product": ("pin", "pin", "pout"),
    "symplectic_inner_product": ("pin", "pin", "u8"),
    "commutes": ("pin", "pin", "bool"),
    "apply_h": ("tmut", "q"),
    "apply_s": ("tmut", "q"),
    "apply_s_dag": ("tmut", "q"),
    "apply_x": ("tmut", "q"),
    "apply_y": ("tmut", "q"),
    "apply_z": ("tmut", "q"),
    "is_symplectic": ("n", "win", "bool"),
    "conjugate": ("tin", "pin", "pout"),
    "compose": ("tin", "tin", "tout"),
    "inverse": ("tin", "tout"),
    "random_clifford": ("tout", "rng"),
    "parse_tableau": ("s", "tparse"),
    "write_tableau": ("tin", "buf"),
    "apply_sqrt_x": ("tmut", "q"),
    "apply_sqrt_x_dag": ("tmut", "q"),
    "apply_sqrt_y": ("tmut", "q"),
    "apply_sqrt_y_dag": ("tmut", "q"),
    "conjugate_inverse": ("tin", "pin", "pout", "work"),
    "random_pauli": ("pout", "rng"),
    "random_pauli_nonidentity": ("pout", "rng"),
    "apply_cx": ("tmut", "q", "q"),
    "apply_cz": ("tmut", "q", "q"),
    "apply_swap": ("tmut", "q", "q"),
    "apply_gate": ("tmut", "gate"),
    "apply_circuit": ("tmut", "gin"),
    "synthesis_bound": ("n", "sz"),
    "synthesize": ("tin", "swork", "gcount"),
    "parse_pauli": ("s", "pparse"),
    "write_pauli": ("pin", "buf"),
}
FIXED = ("error_kind", "error_kind_name", "version")


class LibraryNotFoundError(OSError):
    """The C library is in none of the four places."""


class Detail(ctypes.Structure):
    """Mirror of `rm_pauli_error_detail` (208 bytes)."""

    _fields_ = (
        ("code", ctypes.c_int32),
        ("set", ctypes.c_uint32),
        ("expected", ctypes.c_uint64),
        ("found", ctypes.c_uint64),
        ("index", ctypes.c_uint64),
        ("expected_value", ctypes.c_double),
        ("found_value", ctypes.c_double),
        ("field", ctypes.c_char * 32),
        ("reason", ctypes.c_char * 128),
    )


class PauliStruct(ctypes.Structure):
    """Mirror of `rm_pauli_string`."""

    _fields_ = (
        ("n", ctypes.c_size_t),
        ("x", ctypes.POINTER(ctypes.c_uint64)),
        ("z", ctypes.POINTER(ctypes.c_uint64)),
        ("phase", ctypes.c_uint32),
    )


class TableauStruct(ctypes.Structure):
    """Mirror of `rm_pauli_tableau`."""

    _fields_ = (
        ("n", ctypes.c_size_t),
        ("bits", ctypes.POINTER(ctypes.c_uint64)),
        ("signs", ctypes.POINTER(ctypes.c_uint64)),
    )


RNG = ctypes.CFUNCTYPE(ctypes.c_uint64, ctypes.c_void_p)


def module_file() -> Path | None:
    """Return the file of the pyo3 module (found without an import), or None."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    if spec is None or not spec.origin:
        return None
    return Path(spec.origin)


def load() -> ctypes.CDLL:
    """Return the C library: `RICEMATH_PAULI_LIB`, `_lib/`, the release build, or the module file."""
    given = os.environ.get(ENV)
    module = module_file()
    if given:
        path = Path(given)
    elif BUNDLED.is_file():
        path = BUNDLED
    elif DEFAULT.is_file():
        path = DEFAULT
    elif module is not None and module.is_file():
        path = module
    else:
        path = DEFAULT
    if not path.is_file():
        msg = (
            f"C library not found: {ENV}={given!r}; installed path {BUNDLED}; "
            f"release build {DEFAULT}; pyo3 module file {module}"
        )
        raise LibraryNotFoundError(msg)
    lib = ctypes.CDLL(str(path))
    lib.rm_pauli_error_kind.argtypes = (ctypes.c_int32,)
    lib.rm_pauli_error_kind.restype = ctypes.c_int32
    lib.rm_pauli_error_kind_name.argtypes = (ctypes.c_int32,)
    lib.rm_pauli_error_kind_name.restype = ctypes.c_char_p
    lib.rm_pauli_version.argtypes = ()
    lib.rm_pauli_version.restype = ctypes.c_char_p
    for name in PROTOTYPES:
        getattr(lib, f"rm_pauli_{name}").restype = ctypes.c_int32
    return lib


LIB = load()
