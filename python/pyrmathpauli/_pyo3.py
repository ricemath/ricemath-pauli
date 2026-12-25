# Copyright (c) 2026 Kevin J. Rice
"""Put the functions of the compiled module `_native_pyo3` in place of the ctypes functions.

A name that the pyo3 module does not have keeps its ctypes function. The pyo3 module has its own
exception classes; each one is raised again as the public class of `_errors` with the same
attributes, so `except pyrmathpauli.ParseError` catches both layers.
"""

from __future__ import annotations

import functools
import inspect
from typing import TYPE_CHECKING, Any

from . import _errors

if TYPE_CHECKING:
    from collections.abc import Callable
    from types import ModuleType

def translate(error: BaseException) -> _errors.PauliError:
    """Return the `_errors` class instance for the pyo3 exception `error`."""
    cls = getattr(_errors, type(error).__name__, _errors.UnknownError)
    if not (isinstance(cls, type) and issubclass(cls, _errors.PauliError)):
        cls = _errors.UnknownError
    public = cls.__new__(cls)
    public.args = error.args
    public.__dict__.update(vars(error))
    return public


def wrap(
    function: Callable[..., object], base: type[BaseException], public: Callable[..., object]
) -> Callable[..., object]:
    """Call the pyo3 `function`; raise a pyo3 error as the public `_errors` class."""

    @functools.wraps(public)
    def call(*args: object, **kwargs: object) -> object:
        try:
            return function(*args, **kwargs)
        except base as error:
            raise translate(error) from None

    call.__signature__ = inspect.signature(public)  # type: ignore[attr-defined]
    call.native = function  # type: ignore[attr-defined]
    return call


def adopt(public: dict[str, Any], native: ModuleType) -> dict[str, Any]:
    """Return `public`, with each function that `native` has replaced by the wrapped one."""
    base = native.PauliError
    out = public.copy()
    for name, function in public.items():
        if callable(function) and inspect.isbuiltin(getattr(native, name, None)):
            out[name] = wrap(getattr(native, name), base, function)
    return out
