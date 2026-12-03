# Copyright (c) 2026 Kevin J. Rice
"""The Python example, its block in docs/python.md and the C example block agree."""

from __future__ import annotations

import os
import re
import subprocess
import sys
from pathlib import Path

import ricemath_pauli as rp

ROOT = Path(__file__).resolve().parents[2]


def block(doc: str, marker: str) -> str:
    """Return the `text` block that follows the marker line of a document."""
    source = (ROOT / doc).read_text("utf-8")
    found = re.search(re.escape(marker) + r"\s*```text\n(.*?)```", source, re.DOTALL)
    assert found, f"no block after {marker} in {doc}"
    return found.group(1)


def python_block() -> str:
    """Return the block of docs/python.md."""
    return block("docs/python.md", "<!-- expected output of python/examples/example.py -->")


def test_example_output_equals_the_document_block() -> None:
    """Given the example, when run, then its output equals the block of docs/python.md."""
    env = os.environ | {"PYTHONPATH": str(ROOT / "python")}
    run = subprocess.run(
        [sys.executable, "python/examples/example.py"],
        capture_output=True,
        check=True,
        cwd=ROOT,
        env=env,
        text=True,
        timeout=60,
    )
    assert python_block().strip()
    assert run.stdout == python_block()


def test_document_block_equals_the_c_example_block() -> None:
    """Given both documents, when compared, then the Python block equals the C block."""
    c_block = block("docs/c-api.md", "<!-- expected output of capi/examples/example.c -->")
    assert c_block.strip()
    assert python_block() == c_block


def test_api_table_names_every_public_name() -> None:
    """Given docs/python.md, when read, then the API section names every name of `__all__`."""
    text = (ROOT / "docs/python.md").read_text("utf-8")
    api = text.split("\n## API\n", 1)[1].split("\n## ", 1)[0]
    names: list[str] = list(vars(rp)["__all__"])
    missing = [name for name in names if f"`{name}`" not in api]
    assert not missing, f"names missing from the API section: {missing}"
