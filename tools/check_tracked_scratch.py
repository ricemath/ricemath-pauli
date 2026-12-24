"""Fail when a tracked file is a scratch or build leftover.

Run from the repository root: python3 -I tools/check_tracked_scratch.py
With git, the file list is `git ls-files`. Without git (a copy of the
repository), the list is every file under the copy except target/ and .git/.
"""

import os
import subprocess
import sys

BAD_EXTENSIONS = (".o", ".so", ".a", ".dll", ".exe", ".class", ".pyc")
BAD_NAME_GLOBS = ("*.orig", "*.tmp", ".grok-write-*")


def _name_matches(name, pattern):
    if pattern.startswith("*"):
        return name.endswith(pattern[1:])
    if pattern.endswith("*"):
        return name.startswith(pattern[:-1])
    return name == pattern


def bad_reason(path):
    """Return why a repository path must not be tracked, or None."""
    parts = path.split("/")
    name = parts[-1]
    dirs = parts[:-1]
    for dir_name in dirs:
        if dir_name.startswith(".scratch"):
            return "scratch folder"
        if dir_name == "obj":
            return "obj/ build output"
    if path.startswith("perl/blib/"):
        return "perl/blib/ build output"
    if path == "perl/pm_to_blib" or path.startswith("perl/pm_to_blib/"):
        return "perl/pm_to_blib build output"
    if dirs == ["perl"] and name.startswith("MYMETA."):
        return "perl/MYMETA.* build output"
    if path.startswith("python/build/"):
        return "python/build/ build output"
    for pattern in BAD_NAME_GLOBS:
        if _name_matches(name, pattern):
            return "scratch or temporary file"
    if name.endswith(BAD_EXTENSIONS):
        return "compiled or build output"
    return None


def bad_files(paths):
    """Return (path, reason) for every bad path, in input order."""
    found = []
    for path in paths:
        reason = bad_reason(path)
        if reason is not None:
            found.append((path, reason))
    return found


def tracked_paths():
    try:
        out = subprocess.run(
            ["git", "ls-files", "-z"], capture_output=True, check=True
        ).stdout.decode("utf-8", "surrogateescape")
        return [p for p in out.split("\x00") if p]
    except (OSError, subprocess.CalledProcessError):
        paths = []
        for root, dirs, files in os.walk("."):
            dirs[:] = [d for d in dirs if d not in ("target", ".git")]
            for name in files:
                rel = os.path.relpath(os.path.join(root, name), ".")
                paths.append(rel.replace(os.sep, "/"))
        return sorted(paths)


def self_test():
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


self_test()
bad = bad_files(tracked_paths())
if bad:
    for path, reason in bad:
        print(f"gate: ERROR: tracked {reason}: {path}", file=sys.stderr)
    sys.exit(1)
print("tracked files: no scratch or build leftovers")
