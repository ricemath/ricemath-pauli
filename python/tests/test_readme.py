# Copyright (c) 2026 Kevin J. Rice
"""The readme of the package page: its example, its links and its words."""

from __future__ import annotations

import contextlib
import io
import re
import runpy
import tomllib
from pathlib import Path

PACKAGE = Path(__file__).resolve().parents[1]
README = (PACKAGE / "README.md").read_text(encoding="utf-8")
BLOCK = re.compile(r"^```(\w*)\n(.*?)^```$", re.MULTILINE | re.DOTALL)


def test_example_prints_the_output_block(tmp_path: Path) -> None:
    """Check the example prints the output block."""
    blocks = BLOCK.findall(README)
    first = next(i for i, (language, _) in enumerate(blocks) if language == "python")
    example = tmp_path / "readme_example.py"
    example.write_text(blocks[first][1], encoding="utf-8")
    language, expected = blocks[first + 1]
    assert language == "text"
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        runpy.run_path(str(example))
    assert out.getvalue() == expected


def test_headings_are_in_order() -> None:
    """Check the README headings are in order."""
    assert README.splitlines()[0] == "# pyrmathpauli"
    assert re.findall(r"^## (.+)$", README, re.MULTILINE) == [
        "Install",
        "Example",
        "What you can calculate",
        "Errors and number types",
        "Accuracy",
        "Rust core",
        "Licence",
    ]
    assert "pip install pyrmathpauli" in README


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
    assert [t for t in targets if not t.startswith("https://")] == []


def test_no_repository_work_text() -> None:
    """Check the README holds no repository work text."""
    for word in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert word not in README
    # Not case-blind for all text: `UnknownError` in lower case holds "owner".
    assert re.search(r"\bowner", README, re.IGNORECASE) is None
