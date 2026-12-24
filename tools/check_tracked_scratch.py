"""Fail when a tracked file is a scratch or build leftover.

Run from the repository root: python3 -I tools/check_tracked_scratch.py
With git, the file list is `git ls-files`. Without git (a copy of the
repository), the list is every file under the copy except target/ and .git/.
"""

import fnmatch
import shutil
import subprocess
import sys
from pathlib import Path

BAD_EXTENSIONS = (".o", ".so", ".a", ".dll", ".exe", ".class", ".pyc")
BAD_NAME_GLOBS = ("*.orig", "*.tmp", ".grok-write-*")
SKIPPED_DIRS = ("target", ".git")


def bad_reason(path: str) -> str | None:
    """Return why a repository path must not be tracked, or None."""
    parts = path.split("/")
    name = parts[-1]
    dirs = parts[:-1]
    checks = (
        (any(d.startswith(".scratch") for d in dirs), "scratch folder"),
        (any(d == "obj" for d in dirs), "obj/ build output"),
        (path.startswith(("perl/blib/", "python/build/")), "build output folder"),
        (
            path == "perl/pm_to_blib" or path.startswith("perl/pm_to_blib/"),
            "perl/pm_to_blib build output",
        ),
        (dirs == ["perl"] and name.startswith("MYMETA."), "perl/MYMETA.* build output"),
        (
            any(fnmatch.fnmatchcase(name, glob) for glob in BAD_NAME_GLOBS),
            "scratch or temporary file",
        ),
        (name.endswith(BAD_EXTENSIONS), "compiled or build output"),
    )
    reason = None
    for hit, why in checks:
        if hit and reason is None:
            reason = why
    return reason


def bad_files(paths: list[str]) -> list[tuple[str, str]]:
    """Return (path, reason) for every bad path, in input order."""
    found = []
    for path in paths:
        reason = bad_reason(path)
        if reason is not None:
            found.append((path, reason))
    return found


def walk_paths() -> list[str]:
    """Return every file under the current folder, minus target/ and .git/."""
    root = Path()
    paths = []
    for item in root.rglob("*"):
        parts = item.relative_to(root).parts
        if item.is_file() and not any(p in SKIPPED_DIRS for p in parts):
            paths.append("/".join(parts))
    return sorted(paths)


def tracked_paths() -> list[str]:
    """Return the git-tracked files, or the files of a copy without git."""
    git = shutil.which("git")
    if git is not None:
        try:
            # The arguments are fixed literals; no outside text reaches the command.
            out = subprocess.run(  # noqa: S603
                [git, "ls-files", "-z"], capture_output=True, check=True
            ).stdout.decode("utf-8", "surrogateescape")
            return [p for p in out.split("\x00") if p]
        except (OSError, subprocess.CalledProcessError):
            pass
    return walk_paths()


def self_test() -> None:
    """Check the rules on fixed paths; exit with an error when one is wrong."""
    cases = (
        ("one scratch file", [".scratch-cpan/a.txt", "src/lib.rs"], 1),
        ("one object file", ["tests/x.o", "src/lib.rs"], 1),
        ("one build folder", ["perl/blib/arch/x.pm", "README.md"], 1),
        ("clean tree", ["src/lib.rs", "tests/x.rs", "scratchpad.md"], 0),
        ("nested scratch note allowed", ["docs/scratch-notes.md"], 0),
        ("obj name allowed in text", ["docs/objective.md"], 0),
    )
    for name, paths, expected in cases:
        got = len(bad_files(paths))
        if got != expected:
            sys.exit(
                f"gate: ERROR: scratch self-test '{name}': "
                f"expected {expected} bad file(s), got {got}"
            )


def main() -> None:
    """Run the self-test, then fail on any tracked scratch or build file."""
    self_test()
    bad = bad_files(tracked_paths())
    if bad:
        for path, reason in bad:
            print(f"gate: ERROR: tracked {reason}: {path}", file=sys.stderr)
        sys.exit(1)
    print("tracked files: no scratch or build leftovers")


if __name__ == "__main__":
    main()
