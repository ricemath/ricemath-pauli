# Copyright (c) 2026 Kevin J. Rice
"""The package uses the compiled pyo3 module when it is present, else the ctypes layer.

`RICEMATH_PAULI_EXPECT_PYO3=1` (tools/gate.sh wheel step) asserts that the installed wheel
uses `pyrmpauli._native_pyo3`. Without it, the pyo3 tests skip when the module is absent.
"""

from __future__ import annotations

import importlib
import inspect
import os
import subprocess
import sys
import textwrap

import pyrmpauli
import pytest
from pyrmpauli import _errors
from pyrmpauli._functions import PUBLIC

EXPECT = os.environ.get("RICEMATH_PAULI_EXPECT_PYO3") == "1"
ERRORS = (
    "PauliError",
    "InvalidInputError",
    "SizeMismatchError",
    "NotSymplecticError",
    "ParseError",
    "BufferTooSmallError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
)


def native_or_skip() -> object:
    """Return the pyo3 module; skip the test when it is absent and the gate does not expect it."""
    try:
        return importlib.import_module("pyrmpauli._native_pyo3")
    except ImportError:
        if EXPECT:
            raise
        pytest.skip("pyrmpauli._native_pyo3 is not built here")


def test_installed_wheel_uses_pyo3() -> None:
    """Given the installed wheel, when `import pyrmpauli` runs, then `_native_pyo3` is in use."""
    native = native_or_skip()
    assert pyrmpauli.BACKEND == "pyo3"
    assert pyrmpauli._native_pyo3 is native
    assert inspect.getfile(native).endswith((".so", ".pyd"))
    if EXPECT:
        assert "/target/wheel-venv/" in inspect.getfile(native)
    assert pyrmpauli.weight.native is native.weight
    assert pyrmpauli.commutes.native is native.commutes


def test_fallback_to_ctypes() -> None:
    """Given `_native_pyo3` cannot be imported, when `import pyrmpauli` runs, then ctypes is used."""
    code = textwrap.dedent(
        """
        import sys
        sys.modules["pyrmpauli._native_pyo3"] = None
        import pyrmpauli
        from pyrmpauli._functions import PUBLIC
        assert pyrmpauli.BACKEND == "ctypes", pyrmpauli.BACKEND
        assert pyrmpauli._native_pyo3 is None
        for name, function in PUBLIC.items():
            assert getattr(pyrmpauli, name) is function, name
        print(" ".join(sorted(pyrmpauli.__all__)))
        """
    )
    out = subprocess.run(
        [sys.executable, "-c", code], capture_output=True, text=True, check=True, timeout=50
    )
    assert out.stdout.split() == sorted(pyrmpauli.__all__)


def test_public_names_signatures_and_errors_equal() -> None:
    """Given both layers, when their public names are compared, then signatures and errors are equal."""
    native = native_or_skip()
    for name, function in PUBLIC.items():
        public = getattr(pyrmpauli, name)
        assert inspect.signature(public) == inspect.signature(function), name
        if hasattr(native, name):
            assert public.native is getattr(native, name), name
    for name in ERRORS:
        assert getattr(pyrmpauli, name) is getattr(_errors, name)
        assert hasattr(native, name), name


def test_pyo3_error_is_raised_as_public_class() -> None:
    """Given a pyo3 function that fails, when it is called, then the public `_errors` class is raised."""
    native_or_skip()
    a = pyrmpauli.identity(3) if hasattr(pyrmpauli, "identity") else None
    b = pyrmpauli.identity(5) if a is not None else None
    if a is None:
        pytest.skip("no identity function")
    with pytest.raises(pyrmpauli.SizeMismatchError) as caught:
        pyrmpauli.commutes(a, b)
    assert isinstance(caught.value, pyrmpauli.PauliError)
    assert caught.value.kind == pyrmpauli.SizeMismatchError.kind
    assert caught.value.name
