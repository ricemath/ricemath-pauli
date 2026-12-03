# Copyright (c) 2026 Kevin J. Rice
"""Errors raised for a nonzero C status code."""

from __future__ import annotations

from typing import TYPE_CHECKING

from ._native import LIB

if TYPE_CHECKING:
    from ._native import Detail

MIN_POSITIONED = 256
SET_FIELDS = (
    (1, "expected"),
    (2, "found"),
    (4, "index"),
    (8, "expected_value"),
    (16, "found_value"),
)


class PauliError(Exception):
    """Base class: status, kind, names, position and the numbers the C detail marks."""

    kind = 0

    def __init__(self, status: int, detail: Detail) -> None:
        """Copy the fields of `detail`."""
        self.status = status
        self.kind = status & 255
        self.kind_name = (LIB.rm_pauli_error_kind_name(status) or b"").decode()
        self.name = detail.field.decode(errors="replace")
        self.reason = detail.reason.decode(errors="replace")
        self.position = (status >> 8) - 1 if status >= MIN_POSITIONED else None
        for bit, field in SET_FIELDS:
            setattr(self, field, getattr(detail, field) if detail.set & bit else None)
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(PauliError, ValueError):
    """Kind 1: invalid input."""


class SizeMismatchError(PauliError, ValueError):
    """Kind 2: size mismatch."""


class NotSymplecticError(PauliError, ArithmeticError):
    """Kind 3: the tableau is not symplectic."""


class ParseError(PauliError, ValueError):
    """Kind 4: parse error."""


class BufferTooSmallError(PauliError, ValueError):
    """Kind 5: buffer too small."""


class NullPointerError(PauliError, ValueError):
    """Kind 6: null pointer."""


class PanicError(PauliError):
    """Kind 7: the library caught a panic."""


class UnknownError(PauliError):
    """Kind 8: unknown error."""


KINDS = {
    1: InvalidInputError,
    2: SizeMismatchError,
    3: NotSymplecticError,
    4: ParseError,
    5: BufferTooSmallError,
    6: NullPointerError,
    7: PanicError,
    8: UnknownError,
}


def check(code: int, detail: Detail) -> None:
    """Raise the class of the kind of `code` unless it is 0."""
    if code:
        raise KINDS.get(code & 255, PauliError)(code, detail)
