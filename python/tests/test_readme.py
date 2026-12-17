# Copyright (c) 2026 Kevin J. Rice
"""The readme of the package page: its example, its links and its words."""

from __future__ import annotations

import contextlib
import importlib
import io
import re
import runpy
import sys
import tomllib
from pathlib import Path

PACKAGE = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(PACKAGE))
README = (PACKAGE / "README.md").read_text(encoding="utf-8")
BLOCK = re.compile(r"^```(\w*)\n(.*?)^```$", re.MULTILINE | re.DOTALL)


def test_every_example_prints_the_output_block(tmp_path: Path) -> None:
    """Check each python block prints the text block after it."""
    blocks = BLOCK.findall(README)
    checked = 0
    for i, (language, code) in enumerate(blocks):
        if language != "python" or i + 1 >= len(blocks) or blocks[i + 1][0] != "text":
            continue
        example = tmp_path / f"readme_example_{i}.py"
        example.write_text(code, encoding="utf-8")
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            runpy.run_path(str(example))
        assert out.getvalue() == blocks[i + 1][1], code
        checked += 1
    assert checked >= 40


def test_every_python_block_has_an_output_block() -> None:
    """Check no python example lacks its output block."""
    blocks = BLOCK.findall(README)
    for i, (language, code) in enumerate(blocks):
        if language == "python" and "print(" in code:
            assert i + 1 < len(blocks), code
            assert blocks[i + 1][0] == "text", code


def test_headings_are_in_order() -> None:
    """Check the README headings are in order."""
    assert README.splitlines()[0] == "# pyrmathpauli"
    assert re.findall(r"^## (.+)$", README, re.MULTILINE) == [
        "Install",
        "Quick start",
        "Functions",
        "Errors",
        "Number types",
        "Accuracy",
        "Release notes",
        "Help",
    ]
    assert "pip install pyrmathpauli" in README
    assert README.rstrip().endswith("<!-- user-page -->")


def test_each_public_function_has_a_full_section() -> None:
    """Check each public function has a section with all parts."""
    rp = importlib.import_module("pyrmathpauli")

    names = [n for n in rp.PUBLIC if callable(getattr(rp, n)) and not n[0].isupper()]
    assert names
    for name in names:
        match = re.search(rf"^### `{name}`\n(.*?)(?=^##+ |\Z)", README, re.MULTILINE | re.DOTALL)
        assert match, name
        for part in ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"):
            assert f"**{part}:**" in match.group(1), (name, part)


def test_pyproject_names_the_readme_and_the_urls() -> None:
    """Check pyproject names the README and the URLs."""
    text = (PACKAGE / "pyproject.toml").read_text(encoding="utf-8")
    project = tomllib.loads(text)["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    assert {"Homepage", "Documentation", "Repository", "Issues"} <= project["urls"].keys()


def test_every_link_is_absolute() -> None:
    """Check every README link is absolute."""
    targets = re.findall(r"\]\(\s*([^)\s]+)", README)
    targets += re.findall(r"^\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE)
    assert targets
    assert [t for t in targets if not t.startswith(("https://", "#"))] == []


def test_no_repository_work_text() -> None:
    """Check the README holds no repository work text."""
    for word in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert word not in README
    # Not case-blind for all text: `UnknownError` in lower case holds "owner".
    assert re.search(r"\bowner", README, re.IGNORECASE) is None
