"""Check that the text a user reads has no words from the work on the library.

Standard library only. Run: python3 -I tools/check_user_text.py
The script first runs its self-test, then checks the repository.

Checked text:
  README.md, CHANGELOG.md, */README.md, python/README.md, wasm/js/README.md,
  docs/*.md, docs/pages/, docs/guide/, docs/validation/,
  the citation fields of spec/*.yaml (source, via, read, locator, note),
  and the doc comments (/// and //!) of src/.

Not checked: cobol/, code blocks, PROVENANCE.md, PLAN.md, docs/planning/,
docs/expansion/, docs/sources/ (COBOL names such as RM-...-OK are real there),
and the work notes listed in WORK_NOTES below. The key "row:" of a spec file is kept.

Fails, with file and line, on:
  - user install pages that say a package is not on/in a registry, or that an
    install command applies only once it is on a registry;
  - "plan row" and "plan rows";
  - a task name: "PAULI-" followed by at least three more words in capitals joined by "-";
  - "Row " or "task " before a word in capitals that starts with "PAULI-".
"""

import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Work notes in docs/ that no page links to. Each has a reason.
WORK_NOTES: dict[str, str] = {
    "docs/density-work-note.md": "a work note of one task; no page links to it",
}

PLAN_ROW = re.compile(r"\bplan rows?\b", re.IGNORECASE)
REGISTRY_ABSENCE = re.compile(
    r"\b(?:not\s+(?:yet\s+)?(?:on|in)|when\s+(?:the\s+)?(?:package|crate|release)\s+is\s+on)\s+"
    r"(?:NuGet|Maven Central|npm|CPAN|PyPI|crates\.io)\b",
    re.IGNORECASE,
)
TASK_NAME = re.compile(r"\bPAULI-(?:[A-Z0-9]+-){2,}[A-Z0-9]+\b")
ROW_BEFORE_NAME = re.compile(r"\b(?:Row|task) PAULI-[A-Z0-9][A-Z0-9-]*")
CITATION = re.compile(r"^\s*(?:-\s+)?(source|via|read|locator|note):\s*(.*)$")
FENCE = re.compile(r"^\s*(```|~~~)")


def problems_in_line(text: str) -> list[tuple[str, str]]:
    """Return a list of (kind, matched text) for one line of checked text."""
    found = [("registry availability", m.group(0)) for m in REGISTRY_ABSENCE.finditer(text)]
    found += [("plan row", m.group(0)) for m in PLAN_ROW.finditer(text)]
    found += [("task name", m.group(0)) for m in TASK_NAME.finditer(text)]
    found.extend(
        ("task name after Row or task", m.group(0))
        for m in ROW_BEFORE_NAME.finditer(text)
    )
    return found


def markdown_lines(path: Path) -> list[tuple[int, str]]:
    """Return (line number, text) of a Markdown file, skipping fenced code blocks."""
    result: list[tuple[int, str]] = []
    in_fence = False
    with path.open(encoding="utf-8") as handle:
        for number, line in enumerate(handle, 1):
            if FENCE.match(line):
                in_fence = not in_fence
                continue
            if not in_fence:
                result.append((number, line))
    return result


def spec_lines(path: Path) -> list[tuple[int, str]]:
    """Return (line number, text) of the citation fields of a spec file."""
    result: list[tuple[int, str]] = []
    with path.open(encoding="utf-8") as handle:
        for number, line in enumerate(handle, 1):
            m = CITATION.match(line)
            if m:
                result.append((number, m.group(2)))
    return result


def comment_lines(path: Path) -> list[tuple[int, str]]:
    """Return (line number, text) of the doc comments of a Rust file."""
    result: list[tuple[int, str]] = []
    with path.open(encoding="utf-8") as handle:
        for number, line in enumerate(handle, 1):
            stripped = line.lstrip()
            if stripped.startswith(("///", "//!")):
                result.append((number, stripped[3:]))
    return result


def files_in(folder: str, suffix: str, *, recursive: bool = False) -> list[str]:
    """List the files of a folder with a suffix, relative to ROOT, as POSIX paths."""
    base = ROOT / folder
    if not base.is_dir():
        return []
    candidates = base.rglob("*") if recursive else base.iterdir()
    return sorted(
        path.relative_to(ROOT).as_posix()
        for path in candidates
        if path.is_file() and path.name.endswith(suffix)
    )


def markdown_items() -> list[tuple[str, str]]:
    """Return the Markdown files that a user can read, as (path, kind) pairs."""
    items = [
        (name, "markdown")
        for name in ("README.md", "CHANGELOG.md", "python/README.md", "wasm/js/README.md")
    ]
    items.extend(
        (f"{entry.name}/README.md", "markdown")
        for entry in sorted(ROOT.iterdir())
        if entry.name != "cobol" and (entry / "README.md").is_file()
    )
    for folder, recursive in (
        ("docs", False),
        ("docs/pages", True),
        ("docs/guide", True),
        ("docs/validation", True),
    ):
        items.extend((name, "markdown") for name in files_in(folder, ".md", recursive=recursive))
    return items


def checked_files() -> list[tuple[str, str]]:
    """Return (relative path, kind) pairs; kind is markdown, spec or rust."""
    items = markdown_items()
    items.extend((name, "spec") for name in files_in("spec", ".yaml"))
    items.extend((name, "rust") for name in files_in("src", ".rs", recursive=True))
    seen: set[str] = set()
    unique: list[tuple[str, str]] = []
    for name, kind in items:
        if name in WORK_NOTES or name in seen:
            continue
        seen.add(name)
        unique.append((name, kind))
    return unique


def check_repository() -> list[tuple[str, int, str, str]]:
    """Return (file, line, kind, matched text) for every problem in the repository."""
    failures: list[tuple[str, int, str, str]] = []
    for name, kind in checked_files():
        path = ROOT / name
        if kind == "markdown":
            lines = markdown_lines(path)
        elif kind == "spec":
            lines = spec_lines(path)
        else:
            lines = comment_lines(path)
        for number, text in lines:
            # Platform availability tables are intentionally retained as package matrices.
            if kind == "markdown" and text.lstrip().startswith("|"):
                continue
            for kind_found, matched in problems_in_line(text):
                # CHANGELOG is a historical record, not an install page for users.
                if name == "CHANGELOG.md" and kind_found == "registry availability":
                    continue
                failures.append((name, number, kind_found, matched))
    return failures


def self_test() -> None:
    """Check the rules on known text, and on a temporary tree."""
    assert problems_in_line("see the plan row QUANTUM-1"), "plan row must fail"
    assert problems_in_line("two plan rows"), "plan rows must fail"
    assert problems_in_line("a task PAULI-SOME-TASK-NAME here"), "task name must fail"
    assert problems_in_line("Row PAULI-SOME-TASK-NAME is done"), "Row name must fail"
    assert problems_in_line("task PAULI-ALPHA-BETA-GAMMA"), "task name must fail"
    assert not problems_in_line("COBOL name RM-ABC-DEF-OK is real"), "COBOL name must pass"
    assert not problems_in_line("the Stim reference and PAULI-TEXT"), "one word passes"
    assert not problems_in_line("(not read)"), "citation text passes"
    bad = problems_in_line("The package is not on NuGet yet.")
    assert bad == [("registry availability", "not on NuGet")], "registry absence must fail"
    assert problems_in_line("When the package is on CPAN, install it with cpanm.")
    assert not problems_in_line("This package is available on NuGet.")

    with tempfile.TemporaryDirectory() as tmp:
        spec_file = Path(tmp) / "spec" / "x.yaml"
        spec_file.parent.mkdir(parents=True)
        spec_file.write_text(
            "row: PAULI-SOME-TASK-NAME\n"
            '  - source: "Papers (named by the plan row QUANTUM-1)"\n',
            encoding="utf-8",
        )
        found: list[tuple[str, str]] = []
        for text in (text for _, text in spec_lines(spec_file)):
            found.extend(problems_in_line(text))
        assert [kind for kind, _ in found] == ["plan row"], "row key kept, source checked"

    with tempfile.TemporaryDirectory() as tmp:
        page = Path(tmp) / "README.md"
        page.write_text("The package is not on NuGet yet.\n", encoding="utf-8")
        line = page.read_text(encoding="utf-8").splitlines()[0]
        assert problems_in_line(line), "a bad user page must identify its registry wording"


def main() -> int:
    """Run the self-test, then check the repository. Return the exit status."""
    self_test()
    print("check_user_text: self-test passed")
    failures = check_repository()
    for name, number, kind, matched in failures:
        print(f"{name}:{number}: {kind}: {matched}")
    if failures:
        print(f"check_user_text: {len(failures)} failure(s)")
        return 1
    print("check_user_text: OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
