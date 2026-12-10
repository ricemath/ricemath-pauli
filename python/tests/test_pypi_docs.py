# Copyright (c) 2026 Kevin J. Rice
"""The documents that the package page links: files, links, URL keys, words and examples."""

from __future__ import annotations

import re
import runpy
import tomllib
from pathlib import Path

import pytest

PACKAGE = Path(__file__).resolve().parents[1]
REPO = PACKAGE.parent
NAMES = ("python-install.md", "python-wheels.md", "python-notes.md")
BASE = "https://github.com/ricemath/ricemath-pauli/blob/main/"
BANNED = ("factory-progress", "dev-0", "owner", "path/to/")
PYTHON_BLOCK = re.compile(r"^```python\n(.*?)^```$", re.MULTILINE | re.DOTALL)
LINK = re.compile(r"\]\(([^)\s]+)\)")


def read(name: str) -> str:
    """Return the text of the document `name` in docs/."""
    return (REPO / "docs" / name).read_text(encoding="utf-8")


def blocks() -> list[object]:
    """Return the python code blocks of the documents."""
    found = []
    for name in ("python-install.md", "python-notes.md"):
        for number, code in enumerate(PYTHON_BLOCK.findall(read(name))):
            if code.partition("\n")[0] != "# not run":
                found.append(pytest.param(code, id=f"{name}-{number}"))
    return found


@pytest.mark.parametrize("name", NAMES)
def test_document_has_title_links_and_no_banned_words(name: str) -> None:
    """Each document has a title, working links and no banned word."""
    text = read(name)
    assert text.startswith("# ")
    # The class name `UnknownError` holds the letters of a banned word.
    words = text.replace("UnknownError", "").lower()
    for word in BANNED:
        assert word not in words, word
    for link in LINK.findall(text):
        if link.startswith(("https://", "#")):
            continue
        assert (REPO / "docs" / link.partition("#")[0]).is_file(), link


def test_project_urls() -> None:
    """The project URLs are set."""
    data = tomllib.loads((PACKAGE / "pyproject.toml").read_text(encoding="utf-8"))
    urls = data["project"]["urls"]
    assert urls["Install"] == BASE + "docs/python-install.md"
    assert urls["Wheels"] == BASE + "docs/python-wheels.md"
    assert urls["Python notes"] == BASE + "docs/python-notes.md"
    if (REPO / "CHANGELOG.md").is_file():
        assert urls["Changelog"] == BASE + "CHANGELOG.md"
    assert all(url.startswith("https://") for url in urls.values())


def test_readme_links_the_documents() -> None:
    """The README links the documents."""
    readme = (PACKAGE / "README.md").read_text(encoding="utf-8")
    for name in NAMES:
        assert f"({BASE}docs/{name})" in readme


@pytest.mark.parametrize("code", blocks())
def test_python_block_runs(code: str, tmp_path: Path) -> None:
    """Each python block of the documents runs."""
    script = tmp_path / "block.py"
    script.write_text(code, encoding="utf-8")
    runpy.run_path(str(script))
