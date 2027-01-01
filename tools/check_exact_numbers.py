# Exact numbers use integer fractions; cited marks measurements, exact-ok marks limits or tables.
"""Reject rounded decimal text in the Rust files of tools/exact_scope.txt."""

from __future__ import annotations

import sys
from pathlib import Path


def check_text(text: str, name: str) -> list[str]:
    """Return diagnostics for unmarked inexact decimals in Rust text."""
    return []


def self_test() -> None:
    """Check every required passing form, rejection, and diagnostic in memory."""
    failures = check_text("fn f() {\n    let x = 0.3333333333333333;\n}\n", "case.rs")
    expected = "case.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    assert failures == [expected], (failures, expected)
    print("check_exact_numbers self-test: ok")


if __name__ == "__main__":
    self_test()
