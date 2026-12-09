"""Gate check: the npm workflow publishes only from a tag npm-v<version> and the environment npm.

Rules (each failure names the file and the line):
  1. A line that runs `npm publish` without `--dry-run` must sit in a step or job whose `if:`
     requires `github.ref_type == 'tag'` and `startsWith(github.ref_name, 'npm-v')`.
     Otherwise it can run on workflow_dispatch.
  2. A job that publishes for real must have `environment: npm`.
  3. The push tag pattern must be `npm-v*`.
  4. The workflow must check that the tag is `npm-v` + the version of wasm/js/package.json,
     and must fail (exit 1) when it is not.
  5. Every `uses:` line must pin an action by a 40-character commit sha.
  6. A workflow_dispatch trigger needs a `npm publish --dry-run` line.

Standard library only. Run with --self-test to check that the rules reject each bad file
and accept a good one. Without arguments the default file is .github/workflows/npm.yml.
"""

import re
import sys
from pathlib import Path

DEFAULT = ".github/workflows/npm.yml"
JOB_HEADER = re.compile(r"^  [A-Za-z0-9_-]+:\s*$")
STEP_START = re.compile(r"^\s*-\s")
USES = re.compile(r"^\s*(?:-\s*)?uses:\s*([^\s#]+)")
FULL_SHA = re.compile(r"@[0-9a-f]{40}$")
PUBLISH = re.compile(r"\bnpm publish\b")
TAG_IF = ("github.ref_type == 'tag'", "startsWith(github.ref_name, 'npm-v')")
DISPATCH_DRY_RUN = "      - run: npm publish --dry-run --access public\n"
DISPATCH_IF = "        if: github.event_name == 'workflow_dispatch'\n"
PLAIN_PUBLISH = "      - run: npm publish --access public\n"

PY_VERSION = (
    "python3 -c \"import json; "
    "print(json.load(open('wasm/js/package.json'))['version'])\""
)

GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: tag matches the package version
        if: github.ref_type == 'tag'
        env:
          TAG: ${{ github.ref_name }}
        run: |
          version=$(@PY_VERSION@)
          if [ "$TAG" != "npm-v$version" ]; then
            echo "::error::tag $TAG does not match npm-v$version from wasm/js/package.json" >&2
            exit 1
          fi
      - run: npm publish --dry-run --access public
        if: github.event_name == 'workflow_dispatch'
        working-directory: wasm/js
  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - run: npm publish --provenance --access public
        working-directory: wasm/js
"""


GOOD = GOOD.replace("@PY_VERSION@", PY_VERSION)


def _job_bounds(lines: list[str], index: int) -> tuple[int, int]:
    """Return (start, end) line indexes of the job that holds line `index`."""
    start = 0
    for j in range(index, -1, -1):
        if JOB_HEADER.match(lines[j]):
            start = j
            break
    return start, _next_header(lines, start)


def _tag_condition(text: str) -> bool:
    """Return True when the text names both tag conditions."""
    return all(token in text for token in TAG_IF)


def _next_header(lines: list[str], start: int) -> int:
    """Return the index of the next job header after `start`, or the end of the file."""
    for j in range(start + 1, len(lines)):
        if JOB_HEADER.match(lines[j]):
            return j
    return len(lines)


def _publish_error(name: str, lines: list[str], number: int) -> str | None:
    """Return a rule 1 failure for the publish line `number`, or None when it is guarded."""
    step_start = 0
    for j in range(number - 1, -1, -1):
        if STEP_START.match(lines[j]):
            step_start = j
            break
    job_start, job_end = _job_bounds(lines, number - 1)
    job_if = [item for item in lines[job_start:job_end] if item.startswith("    if:")]
    step_if = lines[step_start:number]
    if any(_tag_condition(item) for item in job_if + step_if):
        return None
    return (
        f"{name}: line {number}: npm publish without --dry-run can run on "
        "workflow_dispatch (rule 1)"
    )


def _line_errors(name: str, number: int, line: str) -> list[str]:
    """Return failures for one line that matches a per-line rule."""
    errors: list[str] = []
    match = USES.match(line)
    if match and not FULL_SHA.search(match.group(1)):
        errors.append(
            f"{name}: line {number}: action is not pinned by a 40-character sha (rule 5)"
        )
    if line.strip().startswith("tags:") and "'npm-v*'" not in line and '"npm-v*"' not in line:
        errors.append(f"{name}: line {number}: tag pattern is not npm-v* (rule 3)")
    return errors


def check(name: str, text: str) -> list[str]:
    """Return a list of failure messages (empty when the workflow passes)."""
    lines = text.splitlines()
    errors: list[str] = []
    publish_jobs: set[int] = set()
    for number, line in enumerate(lines, 1):
        errors.extend(_line_errors(name, number, line))
        if not PUBLISH.search(line) or line.strip().startswith("#"):
            continue
        if "--dry-run" in line:
            continue
        error = _publish_error(name, lines, number)
        if error:
            errors.append(error)
        publish_jobs.add(_job_bounds(lines, number - 1)[0])
    for start in sorted(publish_jobs):
        end = _next_header(lines, start)
        if not any(item.strip() == "environment: npm" for item in lines[start:end]):
            errors.append(f"{name}: line {start + 1}: publish job has no environment: npm (rule 2)")
    errors.extend(_workflow_errors(name, text))
    return errors


def _workflow_errors(name: str, text: str) -> list[str]:
    """Return failures that concern the whole file: tag pattern, version check, dispatch."""
    lines = text.splitlines()
    errors: list[str] = []
    tags = [item for item in lines if item.strip().startswith("tags:")]
    if not any("'npm-v*'" in item or '"npm-v*"' in item for item in tags):
        errors.append(f"{name}: no push tag pattern npm-v* (rule 3)")
    if "wasm/js/package.json" not in text or "npm-v" not in text or "exit 1" not in text:
        errors.append(
            f"{name}: missing the tag/version check against wasm/js/package.json (rule 4)"
        )
    dispatch = any(item.strip().startswith("workflow_dispatch") for item in lines)
    dry_run = any("npm publish" in item and "--dry-run" in item for item in lines)
    if dispatch and not dry_run:
        errors.append(f"{name}: workflow_dispatch has no npm publish --dry-run step (rule 6)")
    return errors


def self_test() -> list[str]:
    """Return a list of self-test failures (empty when every case behaves)."""
    cases = [
        ("good file", GOOD, False),
        (
            "publish without dry-run on dispatch",
            GOOD.replace(DISPATCH_DRY_RUN + DISPATCH_IF, PLAIN_PUBLISH),
            True,
        ),
        ("no environment npm", GOOD.replace("    environment: npm\n", ""), True),
        ("tag pattern not npm-v*", GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"), True),
        ("tag/version check missing", GOOD.replace("exit 1", "true"), True),
        (
            "action not pinned by sha",
            GOOD.replace(
                "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2",
                "actions/checkout@v4",
            ),
            True,
        ),
    ]
    failures = []
    for label, text, should_fail in cases:
        errors = check("self-test", text)
        if bool(errors) != should_fail:
            failures.append(
                f"self-test case '{label}': expected fail={should_fail}, got {errors}"
            )
    return failures


def main(argv: list[str]) -> int:
    """Run the self-test or check the named workflow file; return the exit status."""
    if argv[1:] == ["--self-test"]:
        failures = self_test()
        for failure in failures:
            print(failure, file=sys.stderr)
        if failures:
            return 1
        print("check_npm_workflow self-test: ok")
        return 0
    path = argv[1] if len(argv) > 1 else DEFAULT
    text = Path(path).read_text(encoding="utf-8")
    errors = check(path, text)
    for error in errors:
        print(error, file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
