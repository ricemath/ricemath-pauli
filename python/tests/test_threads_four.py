# Copyright (c) 2026 Kevin J. Rice
"""Four threads run the replay rows with the serial bits; the import keeps the GIL state."""

from __future__ import annotations

import os
import sys
from concurrent.futures import ThreadPoolExecutor

from test_replay import read_rows
from test_threads import outcome

WORKERS = 4


def test_four_threads_equal_serial_bits() -> None:
    """Given 4 threads running every replay row, then each result equals the one-thread result."""
    rows, _ = read_rows()
    serial = [outcome(row) for row in rows]
    with ThreadPoolExecutor(max_workers=WORKERS) as pool:
        runs = [pool.submit(lambda: [outcome(row) for row in rows]) for _ in range(WORKERS)]
        results = [run.result() for run in runs]
    assert all(result == serial for result in results)


def test_import_keeps_the_gil_state() -> None:
    """Given a GIL that is off before the import, then it is still off after the import."""
    code = (
        "import sys\n"
        "check = getattr(sys, '_is_gil_enabled', None)\n"
        "before = check() if check else None\n"
        "import pyrmathpauli\n"
        "after = check() if check else None\n"
        "raise SystemExit(1 if before is False and after is not False else 0)\n"
    )
    pid = os.posix_spawn(sys.executable, [sys.executable, "-c", code], os.environ)
    _, status = os.waitpid(pid, 0)
    assert os.waitstatus_to_exitcode(status) == 0
