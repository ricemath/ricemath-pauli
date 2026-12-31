# Copyright (c) 2026 Kevin J. Rice
"""The assistant description file in the package."""

from __future__ import annotations

import json
from importlib import resources
from pathlib import Path

import pyrmathpauli as rp

ROOT = Path(__file__).resolve().parents[2]


def test_package_has_assistant_json_equal_to_the_docs_copy() -> None:
    """Given the package, when assistant.json is opened, then it lists the functions and equals the docs copy."""
    text = resources.files("pyrmathpauli").joinpath("assistant.json").read_text(encoding="utf-8")
    names = [e["function"] for e in json.loads(text)["functions"]]
    assert names == sorted(names)
    assert "product" in names
    assert hasattr(rp, names[0])
    docs = ROOT / "docs" / "assistant" / "functions.json"
    if docs.is_file():
        assert docs.read_text(encoding="utf-8") == text
