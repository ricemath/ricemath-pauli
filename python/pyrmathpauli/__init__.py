# Copyright (c) 2026 Kevin J. Rice
"""Bindings over ricemath-pauli: the compiled pyo3 module when it is present, else ctypes."""

from __future__ import annotations

from ._errors import (
    BufferTooSmallError as BufferTooSmallError,
)
from ._errors import (
    InvalidInputError as InvalidInputError,
)
from ._errors import (
    NotSymplecticError as NotSymplecticError,
)
from ._errors import (
    NullPointerError as NullPointerError,
)
from ._errors import (
    PanicError as PanicError,
)
from ._errors import (
    ParseError as ParseError,
)
from ._errors import (
    PauliError as PauliError,
)
from ._errors import (
    SizeMismatchError as SizeMismatchError,
)
from ._errors import (
    UnknownError as UnknownError,
)
from ._functions import PUBLIC, version
from ._functions import Gate as Gate
from ._functions import Letter as Letter
from ._functions import PauliString as PauliString
from ._functions import Tableau as Tableau
from ._native import LibraryNotFoundError as LibraryNotFoundError

try:
    from . import _native_pyo3
except ImportError:
    _native_pyo3 = None

BACKEND = "ctypes"
if _native_pyo3 is not None:
    from ._pyo3 import adopt

    PUBLIC = adopt(PUBLIC, _native_pyo3)
    BACKEND = "pyo3"

globals().update(PUBLIC)
from ._state import STATE as _STATE  # noqa: E402
from ._state import Measurement as Measurement  # noqa: E402

globals().update(_STATE)
apply_circuit = PUBLIC["apply_circuit"]
apply_cx = PUBLIC["apply_cx"]
apply_cz = PUBLIC["apply_cz"]
apply_gate = PUBLIC["apply_gate"]
apply_swap = PUBLIC["apply_swap"]
parse_pauli = PUBLIC["parse_pauli"]
synthesis_bound = PUBLIC["synthesis_bound"]
synthesize = PUBLIC["synthesize"]
write_pauli = PUBLIC["write_pauli"]
__version__ = version()
# The public functions come from PUBLIC (bound above with globals().update), so they are listed
# through the dict keys; a string literal here would name a symbol that static checkers cannot see.
_NAMED_EXPORTS = [
    "BufferTooSmallError",
    "Gate",
    "InvalidInputError",
    "Letter",
    "LibraryNotFoundError",
    "NotSymplecticError",
    "NullPointerError",
    "PanicError",
    "ParseError",
    "PauliError",
    "PauliString",
    "SizeMismatchError",
    "Tableau",
    "UnknownError",
    "__version__",
]
globals()["__all__"] = [*_NAMED_EXPORTS, "Measurement", *sorted(PUBLIC), *sorted(_STATE)]
