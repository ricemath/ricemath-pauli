# Copyright (c) 2026 Kevin J. Rice
"""Print the time of one call through the ctypes layer and through the pyo3 module (docs/python.md)."""

from __future__ import annotations

import timeit

import pyrmathpauli as rp
from pyrmathpauli._functions import PUBLIC


def main() -> None:
    """Time `weight` and `commutes` on a short and a long Pauli string."""
    short = rp.PauliString(n=64, x=(5,), z=(3,), phase=0)
    long = rp.PauliString(n=4096, x=tuple(range(64)), z=tuple(range(64)), phase=0)
    print(f"backend: {rp.BACKEND}")
    for name, args in (("weight", (short,)), ("commutes", (short, short)), ("weight", (long,))):
        layers = [("ctypes", PUBLIC[name])]
        if rp.BACKEND == "pyo3":
            public = getattr(rp, name)
            layers += [("pyo3 (public)", public), ("pyo3 (module)", public.native)]
        for label, function in layers:
            number = 20000
            best = min(timeit.repeat(lambda f=function: f(*args), number=number, repeat=3))
            print(f"{name} n={args[0].n} {label}: {best / number * 1e6:.2f} us/call")


if __name__ == "__main__":
    main()
