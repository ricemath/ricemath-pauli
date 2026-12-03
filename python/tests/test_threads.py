# Copyright (c) 2026 Kevin J. Rice
"""Concurrent calls through the public Python package equal the serial bits."""

from __future__ import annotations

from concurrent.futures import ThreadPoolExecutor

import ricemath_pauli as rp
from test_replay import BadCallError, Row, arguments, read_rows, result_bits

REPEATS = 4
WORKERS = 8

Outcome = tuple[object, ...]


def outcome(row: Row) -> Outcome:
    """Call the package once; return the bits, or the error class, status and name."""
    try:
        args = arguments(row)
    except BadCallError:
        return ("bad-call",)
    try:
        result = getattr(rp, row.function)(*args)
        if row.function in {"cancel_inverse_pairs", "synthesize"}:
            assert isinstance(result, tuple)
            result = (len(result), result)
        if row.function == "pauli_to_z_circuit":
            assert isinstance(result, tuple)
            gates, target = result
            assert isinstance(gates, tuple)
            result = (len(gates), target, gates)
        return ("ok", result_bits(result))
    except rp.PauliError as error:
        return ("error", type(error).__name__, error.status, error.name)
    except (AttributeError, TypeError, ValueError) as error:
        return ("python-error", type(error).__name__)


def test_threads_equal_serial_bits() -> None:
    """Given 8 threads running every row 4 times, then each result equals the serial one."""
    # The C library has no state, each call makes its own detail struct, and ctypes
    # releases the interpreter lock during a foreign call, so the calls really overlap.
    rows, _ = read_rows()
    serial = [outcome(row) for row in rows]
    with ThreadPoolExecutor(max_workers=WORKERS) as pool:
        futures = [
            (i, pool.submit(outcome, rows[i])) for _ in range(REPEATS) for i in range(len(rows))
        ]
        differences = [
            f"{rows[i].case} {rows[i].function}"
            for i, future in futures
            if future.result() != serial[i]
        ]
    assert not differences, f"{len(differences)} thread differences; first ten: {differences[:10]}"
    assert any(item[0] == "ok" for item in serial)
    assert any(item[0] == "error" for item in serial)
