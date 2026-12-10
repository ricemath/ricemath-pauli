"""Gate check: workflow action pins are real full commit hashes.

A `uses: owner/repo@<sha>` line must carry a 40-character lowercase hex sha.
The publish action must not use the known-bad commit (see BAD_PUBLISH_PIN below),
because that commit does not exist in the upstream repository.
The gate has no network, so this check never calls GitHub.
Run with --self-test to check that the rules reject bad files and accept a correct one.
"""

import pathlib
import re
import sys

WORKFLOWS = pathlib.Path(".github/workflows")
BAD_PUBLISH_PIN = "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
GOOD_PUBLISH_PIN = "pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086"
USES = re.compile(r"^\s*(?:-\s*)?uses:\s*([^\s#]+)")
FULL_SHA = re.compile(r"[0-9a-f]{40}")


def check(name: str, text: str) -> list[str]:
    """Return one error for each bad action pin or sha that is not 40 lowercase hex."""
    errors = []
    for number, line in enumerate(text.splitlines(), 1):
        if BAD_PUBLISH_PIN in line:
            errors.append(
                f"{name}: line {number}: pypa/gh-action-pypi-publish pinned to a commit"
                " that does not exist (use 7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3)"
            )
            continue
        match = USES.match(line)
        if match and "@" in match.group(1):
            sha = match.group(1).split("@", 1)[1]
            if not FULL_SHA.fullmatch(sha):
                errors.append(
                    f"{name}: line {number}: action must be pinned by a 40-character"
                    f" lowercase hex commit sha: {match.group(1)}"
                )
    return errors


def self_test() -> list[str]:
    """Return the failures of the rules on known bad and good files (empty when they work)."""
    head = "jobs:\n  publish:\n    steps:\n"
    bad_pin = head + f"      - uses: {BAD_PUBLISH_PIN} # v1.14.3\n"
    short_sha = head + "      - uses: pypa/gh-action-pypi-publish@7245906 # v1.14.3\n"
    good = head + (
        f"      - uses: {GOOD_PUBLISH_PIN} # v1.14.3\n"
        "      - uses: actions/checkout@34e114876b0b11c390a56381ad16ebd13914f8d5 # v4\n"
    )
    failures = []
    if not check("bad-pin.yml", bad_pin):
        failures.append("bad publish pin not rejected")
    if not check("short-sha.yml", short_sha):
        failures.append("short sha not rejected")
    if check("good.yml", good):
        failures.append("correct file rejected")
    return failures


def main() -> int:
    """Check every workflow file, or run the self-test with --self-test."""
    if "--self-test" in sys.argv[1:]:
        failures = self_test()
        for failure in failures:
            print(f"check_action_pins self-test: {failure}", file=sys.stderr)
        if not failures:
            print("check_action_pins self-test: bad pins rejected, correct file accepted")
        return 1 if failures else 0
    paths = sorted([*WORKFLOWS.glob("*.yml"), *WORKFLOWS.glob("*.yaml")])
    errors = [e for path in paths for e in check(str(path), path.read_text(encoding="utf-8"))]
    for error in errors:
        print(f"gate: ERROR: {error}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
