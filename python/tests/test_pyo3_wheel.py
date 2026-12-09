# Copyright (c) 2026 Kevin J. Rice
"""The package uses the compiled pyo3 module when it is present, else the ctypes layer.

`RICEMATH_PAULI_EXPECT_PYO3=1` (tools/gate.sh wheel step) asserts that the installed wheel
uses `pyrmathpauli._native_pyo3`. Without it, the pyo3 tests skip when the module is absent.
"""

from __future__ import annotations

import asyncio
import importlib
import inspect
import os
import sys
import textwrap

import pyrmathpauli
import pytest
from pyrmathpauli import _errors
from pyrmathpauli._functions import PUBLIC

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
        return importlib.import_module("pyrmathpauli._native_pyo3")
    except ImportError:
        if EXPECT:
            raise
        pytest.skip("pyrmathpauli._native_pyo3 is not built here")


def test_installed_wheel_uses_pyo3() -> None:
    """Given the installed wheel, when `import pyrmathpauli` runs, then pyo3 is in use."""
    native = native_or_skip()
    assert pyrmathpauli.BACKEND == "pyo3"
    assert vars(pyrmathpauli)["_native_pyo3"] is native
    assert inspect.getfile(native).endswith((".so", ".pyd"))
    if EXPECT:
        assert inspect.getfile(native).startswith(sys.prefix), inspect.getfile(native)
    assert pyrmathpauli.weight.native is native.weight
    assert pyrmathpauli.commutes.native is native.commutes


async def _run_python(code: str) -> str:
    """Return stdout of a fresh interpreter that runs `code`, within 50 seconds."""
    child = await asyncio.create_subprocess_exec(
        sys.executable, "-c", code, stdout=asyncio.subprocess.PIPE
    )
    out, _ = await asyncio.wait_for(child.communicate(), timeout=50)
    assert child.returncode == 0
    return out.decode()


def test_fallback_to_ctypes() -> None:
    """Given no pyo3 module, when `import pyrmathpauli` runs, then ctypes is used."""
    code = textwrap.dedent(
        """
        import sys
        sys.modules["pyrmathpauli._native_pyo3"] = None
        import pyrmathpauli
        from pyrmathpauli._functions import PUBLIC
        assert pyrmathpauli.BACKEND == "ctypes", pyrmathpauli.BACKEND
        assert pyrmathpauli._native_pyo3 is None
        for name, function in PUBLIC.items():
            assert getattr(pyrmathpauli, name) is function, name
        print(" ".join(sorted(pyrmathpauli.__all__)))
        """
    )
    stdout = asyncio.run(_run_python(code))
    assert stdout.split() == sorted(pyrmathpauli.__all__)


def test_public_names_signatures_and_errors_equal() -> None:
    """Given both layers, when public names are compared, then signatures and errors match."""
    native = native_or_skip()
    for name, function in PUBLIC.items():
        public = getattr(pyrmathpauli, name)
        assert inspect.signature(public) == inspect.signature(function), name
        if hasattr(native, name):
            assert public.native is getattr(native, name), name
    for name in ERRORS:
        assert getattr(pyrmathpauli, name) is getattr(_errors, name)
        assert hasattr(native, name), name


def test_pyo3_error_is_raised_as_public_class() -> None:
    """Given a failing pyo3 function, when it is called, then the public error class is raised."""
    native_or_skip()
    a = pyrmathpauli.PauliString(n=3, x=(0,), z=(0,), phase=0)
    b = pyrmathpauli.PauliString(n=70, x=(0, 0), z=(0, 0), phase=0)
    with pytest.raises(pyrmathpauli.SizeMismatchError) as caught:
        pyrmathpauli.commutes(a, b)
    assert type(caught.value) is _errors.SizeMismatchError
    assert caught.value.kind == 2
    assert caught.value.kind_name
    assert str(caught.value) == caught.value.args[0]
