# Copyright (c) 2026 Kevin J. Rice
"""The import of the package does not turn the lock on in a free-threaded Python."""

from __future__ import annotations

import json
import os
import subprocess
import sys
import sysconfig
from pathlib import Path

HERE = Path(__file__).resolve().parent
PACKAGE_ROOT = HERE.parent


def compare(state: dict[str, bool], *, free_threaded: bool) -> bool:
    """Return True when the pair is right: equal with a lock, both False when free-threaded."""
    if free_threaded:
        return state["before"] is False and state["after"] is False
    return state["before"] == state["after"]


def probe() -> dict[str, bool]:
    """Run the probe in a fresh process and return its two values."""
    env = {**os.environ, "PYTHONPATH": str(PACKAGE_ROOT)}
    done = subprocess.run(  # noqa: S603
        [sys.executable, str(HERE / "gil_probe.py")],
        capture_output=True,
        text=True,
        check=True,
        env=env,
    )
    return json.loads(done.stdout.strip().splitlines()[-1])


def test_import_keeps_the_lock_state() -> None:
    """With a lock the two values are equal; free-threaded, both are False."""
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    assert compare(probe(), free_threaded=free)


def test_compare_finds_a_wrong_pair() -> None:
    """A wrong pair does not pass."""
    assert not compare({"before": True, "after": False}, free_threaded=False)
    assert not compare({"before": False, "after": True}, free_threaded=False)
    assert not compare({"before": False, "after": True}, free_threaded=True)
    assert not compare({"before": True, "after": True}, free_threaded=True)
    assert compare({"before": False, "after": False}, free_threaded=True)
    assert compare({"before": True, "after": True}, free_threaded=False)
