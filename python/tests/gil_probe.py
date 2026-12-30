# Copyright (c) 2026 Kevin J. Rice
"""Print the state of the GIL before and after the import of the package, as JSON.

Run it in a fresh process: `python gil_probe.py`. A Python without `sys._is_gil_enabled` has a lock.
"""

from __future__ import annotations

import importlib
import json
import sys


def gil_enabled() -> bool:
    """Return True when the lock is on."""
    check = getattr(sys, "_is_gil_enabled", None)
    return True if check is None else bool(check())


def measure() -> dict[str, bool]:
    """Read the state, import the package, read the state again."""
    before = gil_enabled()
    importlib.import_module("pyrmathpauli")
    return {"before": before, "after": gil_enabled()}


def main() -> None:
    """Print the two values as JSON."""
    print(json.dumps(measure()))


if __name__ == "__main__":
    main()
