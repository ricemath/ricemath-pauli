#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
# Caller environments may set FORCE_COLOR. Node then colors numbers in redirected
# example output, and NO_COLOR does not win. The checked text is plain.
unset FORCE_COLOR
export NO_COLOR=1
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "$(dirname "$0")/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() { command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"; }
# rust-toolchain.toml selects one channel. A required std may be installed on
# another toolchain. Remember that toolchain; the cross build uses it.
require_target() {
  local installed tools line name found var
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  case $'\n'"$installed"$'\n' in
    *$'\n'"$1"$'\n'*) return 0 ;;
  esac
  tools=$(rustup toolchain list 2>/dev/null || true)
  found=
  while IFS= read -r line; do
    name=${line%% *}
    [ -n "$name" ] || continue
    installed=$(rustup target list --installed --toolchain "$name" 2>/dev/null || true)
    case $'\n'"$installed"$'\n' in
      *$'\n'"$1"$'\n'*) found=$name; break ;;
    esac
  done <<EOF
$tools
EOF
  if [ -n "$found" ]; then
    var=TC_${1//-/_}
    printf -v "$var" '%s' "$found"
    return 0
  fi
  fail "required Rust target $1 is not installed (rustup target add $1)"
}
cargo_target() {
  local target=$1
  shift
  local var=TC_${target//-/_}
  if [ -n "${!var+x}" ]; then
    cargo "+${!var}" "$@"
  else
    cargo "$@"
  fi
}

for tool in c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint \
  dotnet java javac javadoc mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy prove python3 \
  ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc; do
  require_tool "$tool"
done
for target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
  require_target "$target"
done
perl -MFFI::Platypus -e1 >/dev/null 2>&1 || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is not installed"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is not installed"

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs
step "workflow actions are pinned by full commit hash"
node .github/workflows/gate-prerequisites.mjs --check-workflows .github/workflows

step "NOTICE carries the licence texts of the compiled-in crates"
python3 -I tools/third_party_notices.py --check

step "workflow files name no retired macOS runner"
python3 -I tools/check_runners.py --self-test
python3 -I tools/check_runners.py

step "workflow action pins: real full commit shas, no retired publish pin"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py

step "npm.yml: publish only from tag npm-v*, environment npm, manual run is a dry run"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "wheels.yml: py-v* trigger, publish job, pinned actions, id-token only in publish"
python3 -I - <<'PY_WHEELS_PUBLISH'
import re
import sys
from pathlib import Path


def fail(message):
    sys.exit(f"wheels.yml: {message}")


def manylinux_off(workflow):
    """Return the ubuntu-* runners that would build a Linux wheel with manylinux off."""
    code = re.sub(r"(?m)(^|\s)#.*$", r"\1", workflow)
    off = re.compile(r"""\bmanylinux:\s*(["']?)off\1(?![\w-])""")
    found = set()
    for job in re.split(r"(?m)^(?=  [\w-]+:\s*$)", code):
        runners = set()
        step_off = False
        # One item for each list entry: a matrix entry or a step.
        for item in re.split(r"(?m)^(?=\s*- )", job):
            own = {
                runner
                for value in re.findall(r"\bos:[ \t]*(\[[^\]]*\]|[^\s,}]+)", item)
                for runner in re.findall(r"ubuntu-[\w.-]+", value)
            }
            runners |= own
            if off.search(item):
                found |= own
                step_off = step_off or "PyO3/maturin-action@" in item
        if step_off:
            found |= runners
    return sorted(found)


def manylinux_self_test():
    """Stop the gate if the manylinux rule misses a fault or rejects a correct file."""
    head = "jobs:\n  wheels:\n    strategy:\n      matrix:\n        include:\n"
    linux = "          - { os: ubuntu-24.04, target: x86_64 }\n"
    mac = "          - { os: macos-15, target: aarch64 }\n"
    step = "    steps:\n      - uses: PyO3/maturin-action@v1\n        with:\n          manylinux: "
    matrix_value = step + "${{ matrix.manylinux }}\n"
    cases = (
        ("literal off on the step", head + linux + mac + step + '"off"\n', ["ubuntu-24.04"]),
        ("unquoted off on the step", head + linux + step + "off\n", ["ubuntu-24.04"]),
        (
            "off in a matrix entry",
            head + '          - { os: ubuntu-24.04-arm, manylinux: "off" }\n' + mac + matrix_value,
            ["ubuntu-24.04-arm"],
        ),
        (
            "off in a block matrix entry",
            head + "          - os: ubuntu-22.04\n            manylinux: 'off'\n" + matrix_value,
            ["ubuntu-22.04"],
        ),
        ("correct file", head + linux + mac + step + "auto\n", []),
        (
            "off only for macOS",
            head + linux + '          - { os: macos-15, manylinux: "off" }\n' + matrix_value,
            [],
        ),
        ("off without a Linux runner", head + mac + step + '"off"\n', []),
    )
    for name, workflow, expected in cases:
        got = manylinux_off(workflow)
        if got != expected:
            fail(f"manylinux self-test '{name}': expected {expected}, got {got}")


manylinux_self_test()
text = Path(".github/workflows/wheels.yml").read_text(encoding="utf-8")
if runners := manylinux_off(text):
    fail(f"manylinux is off for the Linux runner(s) {', '.join(runners)}; PyPI refuses linux_* tags")
lines = text.splitlines()
top = {m.group(1) for line in lines if (m := re.match(r"^([A-Za-z_-]+):", line))}
if "on" not in top:
    fail("no top-level on trigger")
trigger = text.split("\non:\n", 1)[1].split("\npermissions:", 1)[0]
if not re.search(r'^  push:\n    tags: \["py-v\*"\]\n', trigger, re.M):
    fail("push trigger must be tags py-v*")
if '"v*"' in trigger:
    fail("the v* tag trigger must be removed")
if "workflow_dispatch:" not in trigger:
    fail("workflow_dispatch trigger is missing")
jobs = text.split("\njobs:\n", 1)[1]
blocks = dict(
    (m.group(1), m.group(2))
    for m in re.finditer(r"^  ([\w-]+):\n((?:    .*\n|\n)*)", jobs, re.M)
)
if "publish" not in blocks:
    fail("job publish is missing")
publish = blocks["publish"]
if not re.search(r"^    needs: wheels$", publish, re.M):
    fail("job publish must need the build job wheels")
if not re.search(r"^    if: startsWith\(github\.ref, 'refs/tags/py-v'\)$", publish, re.M):
    fail("job publish must run only on a py-v tag")
if not re.search(r"^    runs-on: ubuntu-24\.04$", publish, re.M):
    fail("job publish must run on ubuntu-24.04")
if not re.search(r"^      name: pypi$", publish, re.M):
    fail("job publish environment must be pypi")
if not re.search(r"^      url: https://pypi\.org/p/pyrmathpauli$", publish, re.M):
    fail("environment url must be https://pypi.org/p/pyrmathpauli")
if not re.search(r"^    permissions:\n      id-token: write\n      contents: read$", publish, re.M):
    fail("job publish needs id-token: write and contents: read")
if "pypa/gh-action-pypi-publish@" not in publish or "packages-dir: dist" not in publish:
    fail("job publish must publish dist with pypa/gh-action-pypi-publish")
if "pyproject.toml" not in publish or "GITHUB_REF_NAME" not in publish:
    fail("job publish must check the version against the tag")
if "pyrmathpauli-" not in publish:
    fail("job publish must check the dist file prefix")
for name, body in blocks.items():
    if name != "publish" and "id-token" in body:
        fail(f"job {name} must not request id-token")
if len(re.findall(r"id-token: write", text)) != 1:
    fail("id-token: write must appear once, in publish")
for line in lines:
    if re.match(r"^\s*(?:-\s*)?uses:", line) and not re.search(
        r"@[a-f0-9]{40} # (?:v\S+|stable)$", line
    ):
        fail(f"action must be pinned by full commit hash with a version comment: {line.strip()}")
print("wheels.yml: publish job, trigger, pins and manylinux are as required")
PY_WHEELS_PUBLISH

step "version: python/pyproject.toml equals the root Cargo.toml"
python3 -I tools/check_versions.py
python3 -I tools/check_versions.py --self-test

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PY_RELEASE_FILES'
import json
from pathlib import Path
import re
import sys


def require(condition, message):
    if not condition:
        sys.exit(f"release files: {message}")


# Read the seed CFF scalar fields without a YAML dependency. Check every owner
# field, including fields nested in authors, rather than only the first match.
cff = Path("CITATION.cff").read_text(encoding="utf-8")
fields = {}
for line in cff.splitlines():
    match = re.fullmatch(r"(?:\s*-\s*)?\s*([\w-]+):\s*(.*?)\s*", line)
    if match:
        key, value = match.groups()
        if key in {"orcid", "doi", "date-released"}:
            require(value == '""', f"CITATION.cff {key} must be absent or empty")
        if key in {"cff-version", "title", "license"} and not line[0].isspace():
            require(key not in fields, f"CITATION.cff duplicate {key}")
            fields[key] = json.loads(value) if value.startswith('"') else value
require(fields.get("cff-version") == "1.2.0", "CITATION.cff cff-version must be 1.2.0")
require(bool(fields.get("title")), "CITATION.cff title is required")
require(fields.get("license") == "MIT OR Apache-2.0", "CITATION.cff license must be MIT OR Apache-2.0")
metadata = json.loads(Path(".zenodo.json").read_text(encoding="utf-8"))
require(isinstance(metadata, dict), ".zenodo.json must be an object")
require(metadata.get("title") == fields["title"], ".zenodo.json title must match CITATION.cff title")
require(metadata.get("license") == "MIT OR Apache-2.0", ".zenodo.json license must be MIT OR Apache-2.0")
for key in ("doi", "publication_date"):
    require(metadata.get(key) == "", f".zenodo.json {key} must be empty")
creators = metadata.get("creators")
require(isinstance(creators, list) and bool(creators), ".zenodo.json creators must be a nonempty list")
for creator in creators:
    require(isinstance(creator, dict) and creator.get("orcid") == "", ".zenodo.json creator orcid must be empty")
PY_RELEASE_FILES

step "crates.io package: file list and size"
python3 -I - <<'PY_CRATE_PACKAGE'
import os
import subprocess
import sys
import tarfile
import tempfile

LIMIT = 5000000  # bytes; the crates.io limit is 10 MB
ROOT = (
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
)
FOLDERS = ("src/", "tests/", "examples/")
# Files outside the folders above that a test under tests/ reads (Cargo.toml include).
EXTRA = (
    "PLAN.md", "capi/include/ricemath_pauli.h", "docs/c-api.md", "docs/go.md", "docs/python.md",
    "docs/wasm.md", "docs/mutants/core-phase.md", "docs/sverif/report.md", "docs/sverif/dod.md",
    "docs/sverif/followups.md", "go/cgo/paulicgo.go", "python/pyrmathpauli/_functions.py",
    "tools/sverif/generated/surface_matrix.tsv", "tools/lint/check_fn_docs.py",
    "tools/lint/check_lints.py", "tools/lint/baseline.txt", "docs/guide/",
)
# Tests of the repository itself: they read files outside the package or start another program.
REPO_TESTS = (
    "sverif_repo.rs", "doc_links_repo.rs", "fn_docs.rs", "lint_unsafe_members.rs",
    "perl_page_examples.rs", "validation_report_coverage.rs", "xll_cobol_coverage.rs",
)
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")


def die(message):
    sys.exit(f"crates.io package: {message}")


run = subprocess.run(
    ["cargo", "package", "--list", "--allow-dirty", "--offline"],
    capture_output=True, text=True, check=False,
)
if run.returncode != 0:
    die(f"cargo package --list failed (exit {run.returncode}): {run.stderr.strip()}")
paths = [line.strip() for line in run.stdout.splitlines() if line.strip()]
for path in paths:
    # An EXTRA entry that ends with "/" is a folder: it allows each path under it.
    prefixes = FOLDERS + tuple(extra for extra in EXTRA if extra.endswith("/"))
    allowed = path in ROOT or path in EXTRA or path.startswith(prefixes)
    if path.startswith("tests/") and os.path.basename(path) in REPO_TESTS:
        die(f"repository test in the package: {path}")
    if not allowed:
        die(f"path not allowed in the package: {path}")
for path in REQUIRED:
    if path not in paths:
        die(f"required path missing from the package: {path}")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if os.path.isfile(path):
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    die(f"archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
PY_CRATE_PACKAGE

step "crates.io package: the unpacked package is tested as a user gets it (no python3, node or git)"
python3 -I - "$PWD" <<'PY_PACKAGE_TEST'
import glob
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile

repo = sys.argv[1]


def die(message):
    sys.exit(f"package test: {message}")


run = subprocess.run(
    [
        "cargo", "package", "--no-verify", "--allow-dirty", "--offline",
        "--config", f"patch.crates-io.ricemath-core.path='{repo}/vendor/generated/num-core'",
    ],
    capture_output=True, text=True, check=False, cwd=repo,
)
if run.returncode != 0:
    die(f"cargo package failed (exit {run.returncode}): {run.stderr.strip()}")
crates = glob.glob(os.path.join(repo, "target", "package", "ricemath-pauli-*.crate"))
if len(crates) != 1:
    die(f"expected exactly one .crate file, found {len(crates)}")
work = tempfile.mkdtemp(prefix="pauli-package-test-")
try:
    unpacked = os.path.join(work, "unpacked")
    bindir = os.path.join(work, "bin")
    os.mkdir(unpacked)
    os.mkdir(bindir)
    with tarfile.open(crates[0], "r:gz") as tar:
        for member in tar.getmembers():
            target = os.path.realpath(os.path.join(unpacked, member.name))
            if not target.startswith(os.path.realpath(unpacked) + os.sep):
                die(f"unsafe path in the package: {member.name}")
        tar.extractall(unpacked)
    roots = glob.glob(os.path.join(unpacked, "ricemath-pauli-*"))
    if len(roots) != 1:
        die("the package has no single top folder")
    for tool in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
        found = shutil.which(tool)
        if found:
            os.symlink(found, os.path.join(bindir, tool))
    for tool in ("python3", "node", "git"):
        path = os.path.join(bindir, tool)
        with open(path, "w", encoding="utf-8") as handle:
            handle.write(f"#!/bin/sh\necho '{tool}: not available in the package test' >&2\nexit 127\n")
        os.chmod(path, 0o755)
    env = dict(os.environ)
    env["PATH"] = bindir
    # A build kept from an earlier unpack holds the path of a folder that is gone (CARGO_MANIFEST_DIR).
    shutil.rmtree(os.path.join(repo, "target", "package-test"), ignore_errors=True)
    env["CARGO_TARGET_DIR"] = os.path.join(repo, "target", "package-test")
    env.pop("RICEMATH_REPO_TESTS", None)
    test = subprocess.run(
        [
            "cargo", "test", "--offline",
            "--config", f"patch.crates-io.ricemath-core.path='{repo}/vendor/generated/num-core'",
        ],
        capture_output=True, text=True, check=False, cwd=roots[0], env=env,
    )
    output = test.stdout + test.stderr
    if test.returncode != 0:
        print(output)
        die(f"cargo test failed in the unpacked package (exit {test.returncode})")
    total = sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", output))
    print(f"package test: {total} tests passed in the unpacked package")
    if total == 0:
        die("no test ran")
finally:
    shutil.rmtree(work, ignore_errors=True)
PY_PACKAGE_TEST

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "register of sources and methods (standard-library check and its tests)"
python3 -I -m unittest discover -s tests/bibliography
python3 -I tools/bibliography.py --check

step "public function rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

step "user pages: plain words, Languages line, footer (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "user text: no plan row, no task name (standard-library check)"
python3 -I tools/check_user_text.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"
else
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python: package name prefix is pyrmath"
# The old prefix is split in two parts so this file does not name it.
a='py''rm'; b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then
  echo "old Python name prefix: rename to pyrmath"; exit 1
fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report matches committed output"
cargo run --offline --locked $J --release --example validation_report -- target/validation-report.json
cmp docs/validation-report.json target/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
export RICEMATH_REPO_TESTS=1
# Tool caches live under target/ so a read-only home cache does not fail the gate.
export GOCACHE="$PWD/target/go-build-cache"
export STATICCHECK_CACHE="$PWD/target/staticcheck-cache"
export GOLANGCI_LINT_CACHE="$PWD/target/golangci-lint-cache"
mkdir -p "$GOCACHE" "$STATICCHECK_CACHE" "$GOLANGCI_LINT_CACHE"
step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
for copy in go/testdata/fixtures/*; do
  original="tests/fixtures/${copy##*/}"
  cmp -s "$copy" "$original" || fail "fixture copies differ: $copy and $original"
done
(cd go && go build ./... && go vet -tags ricemath_capi ./...)
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
(cd go && golangci-lint run --build-tags ricemath_capi ./...)
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -race -tags ricemath_capi -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -tags ricemath_capi -bench . -benchtime 1x ./...)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
step "Go: the module alone (a copy of go/ outside the repository)"
(
  tmp=$(mktemp -d)
  trap 'python3 -c "import shutil, sys; shutil.rmtree(sys.argv[1])" "$tmp"' EXIT
  cp -R go "$tmp/go"
  cd "$tmp/go"
  unset RICEMATH_REPO_TESTS
  export CGO_ENABLED=0
  test "$(go list -m)" = ricemath.com/pauli
  go build ./...
  go vet ./...
  go test -count=1 ./...
  go mod tidy -diff
)

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-pauli-capi
mkdir -p target/capi
step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_pauli_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke
step "Fortran: fpm test over the C library (fortran/): fixture replay, state replay, conjugate_inverse data, errors, example"
command -v fpm >/dev/null || { echo "fortran: fpm is not installed (looked in PATH and \$HOME/.local/rlang/bin)"; exit 1; }
command -v gfortran >/dev/null || { echo "fortran: gfortran is not installed"; exit 1; }
(cd fortran && \
  LIBRARY_PATH="$PWD/../target/release" LD_LIBRARY_PATH="$PWD/../target/release" \
  RICEMATH_FIXTURES="$PWD/../tests/fixtures" nice -n 10 fpm test --profile release)
FORTRAN_EXAMPLE=$(cd fortran && LIBRARY_PATH="$PWD/../target/release" LD_LIBRARY_PATH="$PWD/../target/release" \
  fpm run --example --profile release 2>/dev/null)
[ "$FORTRAN_EXAMPLE" = "conjugate_inverse(H, +Y) = -Y" ] || { echo "fortran: example output differs: $FORTRAN_EXAMPLE"; exit 1; }
step "COBOL: cobc builds and runs the tests of cobol/ against the C library"
command -v cobc >/dev/null || { echo "cobol: cobc (GnuCOBOL 3 or later) is not installed"; exit 1; }
mkdir -p target/cobol
for T in replay smoke state; do
  cobc -x -static -Wall -I cobol/copy -o "target/cobol/$T" "cobol/tests/$T.cob" \
    target/release/libricemath_pauli_capi.a -ldl -lpthread -lm
done
target/cobol/replay tests/fixtures | tail -n 2 | grep -qx "REPLAY OK" || { echo "cobol: replay failed"; exit 1; }
target/cobol/smoke
[ "$(target/cobol/state)" = "STATE OK" ] || { echo "cobol: state test failed"; exit 1; }
cobc -x -static -I cobol/copy -o target/cobol/example cobol/example/example.cob \
  target/release/libricemath_pauli_capi.a -ldl -lpthread -lm
[ "$(target/cobol/example)" = "conjugate_inverse(H, +Y) = -Y" ] || { echo "cobol: example output differs"; exit 1; }
step "Python: binding tests under pytest against the generated tables (python/tests)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-pauli-wasm --example fixture_results > target/python/fixture_results.tsv
RICEMATH_PAULI_LIB="$PWD/target/release/libricemath_pauli_capi.so" RICEMATH_PAULI_RESULTS="$PWD/target/python/fixture_results.tsv" \
  PYTHONPATH="$PWD/python:$PWD/python/tests" python3 -m pytest -q -p no:cacheprovider python/tests
step "Python: maturin wheel build (pyo3 module and ctypes layer), install and replay"
MATURIN=$(command -v maturin || echo "$HOME/.local/bin/maturin")
[ -x "$MATURIN" ] || { echo "wheel: maturin is not installed"; exit 1; }
rm -rf target/wheels target/wheel-venv python/pyrmathpauli/_lib
bash tools/python/stage_licences.sh
mkdir -p python/pyrmathpauli/_lib
cp target/release/libricemath_pauli_capi.so python/pyrmathpauli/_lib/
(cd python && "$MATURIN" build --quiet --release --offline --locked --compatibility linux \
  --target-dir "$OLDPWD/target/pyo3" --out "$OLDPWD/target/wheels") || { rm -rf python/pyrmathpauli/_lib; exit 1; }
rm -rf python/pyrmathpauli/_lib
python3 tools/python/check_wheel_licences.py target/wheels
WHEELS=(target/wheels/*.whl)
if [ "${#WHEELS[@]}" -ne 1 ]; then echo "wheel: expected exactly one wheel, found ${WHEELS[*]}"; exit 1; fi
WHEEL="${WHEELS[0]}"
case "$(basename "$WHEEL")" in
  pyrmathpauli-0.1.2-cp311-abi3-*.whl) ;;
  *) echo "wheel: $WHEEL is not a pyrmathpauli cp311-abi3 wheel"; exit 1 ;;
esac
WHEEL_FILES=$(python3 -I -m zipfile -l "$WHEEL")
for member in pyrmathpauli/_native_pyo3.abi3.so pyrmathpauli/_lib/libricemath_pauli_capi.so \
  pyrmathpauli/__init__.py pyrmathpauli/_functions.py pyrmathpauli/_native.py pyrmathpauli/_errors.py pyrmathpauli/_pyo3.py \
  pyrmathpauli/assistant.json; do
  grep -q "^$member " <<<"$WHEEL_FILES" || { echo "wheel: $WHEEL holds no $member"; exit 1; }
done
python3 -m venv --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install -q --no-deps --no-index "$WHEEL"
# The installed wheel must use the compiled module; the replay and the wheel tests run through it.
(cd target/wheel-venv && env -u RICEMATH_PAULI_LIB -u PYTHONPATH \
  RICEMATH_PAULI_RESULTS="$OLDPWD/target/python/fixture_results.tsv" RICEMATH_PAULI_EXPECT_PYO3=1 \
  bin/python -m pytest -q -p no:cacheprovider --rootdir "$OLDPWD/python/tests" \
  "$OLDPWD/python/tests/test_pyo3_wheel.py" "$OLDPWD/python/tests/test_replay.py")
step "Python: pyo3 module pyrmathpauli._native_pyo3 (python/pyo3): fmt, clippy, build, tests in a venv"
PYO3_TARGET="$PWD/target/pyo3"
cargo fmt --manifest-path python/pyo3/Cargo.toml --check
cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --target-dir "$PYO3_TARGET" --all-targets -- -D warnings
cargo build --offline --locked $J --release --manifest-path python/pyo3/Cargo.toml --target-dir "$PYO3_TARGET"
rm -rf target/pyo3-venv
python3 -m venv --system-site-packages target/pyo3-venv
PYO3_SITE=$(target/pyo3-venv/bin/python -I -c 'import sysconfig; print(sysconfig.get_paths()["purelib"])')
cp -r python/pyrmathpauli "$PYO3_SITE/pyrmathpauli"
cp "$PYO3_TARGET/release/lib_native_pyo3.so" "$PYO3_SITE/pyrmathpauli/_native_pyo3.abi3.so"
(cd target/pyo3-venv && env -u PYTHONPATH RICEMATH_PAULI_LIB="$OLDPWD/target/release/libricemath_pauli_capi.so" \
  bin/python -c 'import pyrmathpauli._native_pyo3 as m, sys; sys.exit(0 if "/target/pyo3-venv/" in m.__file__ else f"pyo3: module imported from {m.__file__}")' && \
  env -u PYTHONPATH RICEMATH_PAULI_LIB="$OLDPWD/target/release/libricemath_pauli_capi.so" \
  bin/python -m pytest -q -p no:cacheprovider "$OLDPWD/python/pyo3/tests")
step "Python: keep list, source package contents, source package install with no built C library"
python3 -I tests/test_sdist_workflow.py -q
python3 -I tools/gen_keep.py --check
cargo check --offline --locked $J --manifest-path python/pyo3/Cargo.toml --target-dir "$PYO3_TARGET" --no-default-features --features free-threaded
rm -rf target/sdist-out python/pyrmathpauli/_lib
MATURIN="$MATURIN" bash tools/python/build_sdist.sh target/sdist-out
python3 -I - <<'PY_SDIST'
import glob
import sys
import tarfile

archives = glob.glob("target/sdist-out/*.tar.gz")
if len(archives) != 1:
    sys.exit(f"sdist: expected one archive, found {archives}")
with tarfile.open(archives[0]) as tar:
    names = tar.getnames()
rel = [n.split("/", 1)[1] for n in names if "/" in n]
for need in ("Cargo.toml", "Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs",
             "capi/Cargo.toml", "capi/src/lib.rs", "python/pyo3/Cargo.toml",
             "python/pyo3/Cargo.lock", "python/pyo3/src/lib.rs", "python/pyo3/src/keep.rs"):
    if need not in rel:
        sys.exit(f"sdist: {archives[0]} holds no {need}")
bad = [n for n in rel if n.endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd"))]
if bad:
    sys.exit(f"sdist: built library files in the source package: {bad}")
print(f"sdist: {archives[0]} holds the Rust sources, the lock file and the licence files, no built library")
PY_SDIST
bash tools/python/sdist_install_check.sh target/sdist-out target/python/fixture_results.tsv

step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-pauli-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_pauli_capi.a

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
mkdir -p target/capi
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_pauli_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_pauli_capi -lm -o target/capi/example-shared
awk 'f==1 && $0=="```text"{f=2; next} f==2 && $0=="```"{exit} f==2{print} $0=="<!-- expected output of capi/examples/example.c -->"{f=1}' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.out
diff -u target/capi/example.expected target/capi/example.out
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.out
diff -u target/capi/example.expected target/capi/example-shared.out
step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release -p ricemath-pauli-wasm --target wasm32-unknown-unknown
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_pauli_wasm.wasm target/wasm/pauli.wasm
node wasm/tests/check-types.mjs
cargo run --offline --locked $J --quiet -p ricemath-pauli-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs
node wasm/tests/state.mjs
node --test wasm/tests/readme.mjs
step "WebAssembly: example of docs/wasm.md, output as in the document"
awk 'f==1 && $0=="```text"{f=2; next} f==2 && $0=="```"{exit} f==2{print} $0=="<!-- expected output of wasm/js/example.mjs -->"{f=1}' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
node wasm/js/example.mjs target/wasm/pauli.wasm > target/wasm/example.out
diff -u target/wasm/example.expected target/wasm/example.out
mapfile -t PERL_FILES < <(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)
step "Perl: perl -c and podchecker (perl/)"
for f in "${PERL_FILES[@]}"; do
  perl -Iperl/lib -c "$f"
  if [[ "$f" == *.pm ]]; then
    if pod_output=$(podchecker -warnings -warnings "$f" 2>&1); then
      printf '%s\n' "$pod_output"
      if printf '%s\n' "$pod_output" | grep -Eq '^\*\*\* (ERROR|WARNING)'; then exit 1; fi
    else
      printf '%s\n' "$pod_output"
      exit 1
    fi
  fi
done
step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
perl -ne '
  if (/##\s*no\s+critic\b/ &&
      !/## no critic \([A-Za-z]\w*(?:::\w+)+(?:,\s*[A-Za-z]\w*(?:::\w+)+)*\) -- \S/) {
    die "$ARGV:$.: lint exception needs a named policy and a -- reason\n";
  }
  close ARGV if eof;
' "${PERL_FILES[@]}"
perlcritic --profile perl/.perlcriticrc "${PERL_FILES[@]}"
step "Perl: perltidy -st shows no change"
for f in "${PERL_FILES[@]}"; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done
step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-pauli-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-pauli-wasm --example fixture_results > target/perl/fixture_results.tsv
perl_log=target/perl/prove.log
if ! RICEMATH_PAULI_LIB="$PWD/target/release/libricemath_pauli_capi.so" RICEMATH_PAULI_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -v -I perl/lib -r perl/t >"$perl_log" 2>&1; then
  cat "$perl_log"
  fail "Perl tests failed against the built library"
fi
cat "$perl_log"
# With the built library every Perl test must run: a skip here means the library was not used.
if grep -E -q '# SKIP|^t/.* skipped' "$perl_log"; then
  grep -E '# SKIP|^t/.* skipped' "$perl_log" >&2
  fail "Perl tests skipped although the built library is present"
fi
step "Perl: standalone CPAN tarball test outside the repository"
CPAN_SRC="$(mktemp -d)"
CPAN_OUT="$(mktemp -d)"
PWD_REPO="$PWD"
cp -R perl/. "$CPAN_SRC/"
(cd "$CPAN_SRC" && perl Makefile.PL >/dev/null && make distcheck && make dist >/dev/null) || fail "CPAN make dist failed"
tar -xzf "$CPAN_SRC/Math-RiceMath-Pauli-v0.1.2.tar.gz" -C "$CPAN_OUT"
(cd "$CPAN_OUT/Math-RiceMath-Pauli-v0.1.2" && perl Makefile.PL >/dev/null \
  && RICEMATH_PAULI_LIB="$PWD_REPO/target/release/libricemath_pauli_capi.so" RICEMATH_PAULI_RESULTS="$PWD_REPO/target/perl/fixture_results.tsv" make test) || fail "standalone CPAN tarball test failed"
step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
python3 -I - <<'PYTHON'
import pathlib
import re
for path in pathlib.Path('matlab').rglob('*.m'):
    for line in path.read_text().splitlines():
        if ('mh:ignore_style' in line and not re.search(r'mh:ignore_style -- \S', line)) or (
            'pragma Justify' in line and not re.search(r'Justify\([^,]+, "[^"]+", "[^"\s][^"]*"\);', line)
        ):
            raise SystemExit(f'{path}: lint exception needs a reason')
PYTHON
mh_style matlab/
mh_lint matlab/
mh_metric --ci matlab/
step "MATLAB: MEX gateway C lint"
MATLAB_INC=(-Icapi/include -Imatlab/src -Imatlab/generated -isystem "$(mkoctfile -p OCTINCLUDEDIR)")
MATLAB_WARN=(-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla)
gcc -std=c99 "${MATLAB_WARN[@]}" -fanalyzer "${MATLAB_INC[@]}" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 "${MATLAB_WARN[@]}" "${MATLAB_INC[@]}"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated -I "$(mkoctfile -p OCTINCLUDEDIR)" matlab/src/mex_core.c
step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-pauli-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_pauli_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_pauli_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-pauli-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_PAULI_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else
  echo "SKIPPED: excel/tools/addin.mjs is not present; functions.json check"
fi
step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
[ -d "$JS_TOOLS/node_modules/@types/node" ] || fail "required JavaScript package @types/node is not installed"
tsc --noEmit --strict --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
step "Excel: eslint (typescript-eslint strict) and prettier --check"
require_tool eslint
require_tool prettier
python3 -I - <<'PYTHON'
import pathlib
import re
for path in pathlib.Path('excel').rglob('*'):
    if path.suffix not in ('.ts', '.js', '.mjs'):
        continue
    for number, line in enumerate(path.read_text().splitlines(), 1):
        if re.search(r'eslint-disable', line) and not re.search(
            r'// eslint-disable-next-line [@\w/.-]+(?:,\s*[@\w/.-]+)* -- \S', line
        ):
            raise SystemExit(f'{path}:{number}: lint exception needs a named rule and a -- reason')
PYTHON
[ -d "$JS_TOOLS/node_modules/typescript-eslint" ] || fail "required JavaScript package typescript-eslint is not installed"
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel
step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  node excel/tools/addin.mjs check-manifest
else
  echo "SKIPPED: excel/manifest.xml is not present; manifest check"
fi
step "Excel: custom functions under Node over the wasm module"
RICEMATH_PAULI_WASM="$PWD/target/wasm/pauli.wasm" RICEMATH_PAULI_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs build target/excel/dist
else
  echo "SKIPPED: excel/tools/addin.mjs is not present; add-in build"
fi
XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
cargo_target "$XLL_TARGET" build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-pauli-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
NATIVE=$(cargo_target "$XLL_TARGET" rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-pauli-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p')
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_LIB="target/$XLL_TARGET/release/libricemath_pauli_capi.a"
$XLL_CC $XLL_FLAGS -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_pauli.xll
$XLL_CC $XLL_FLAGS excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
XLL_SYS=$(dirname "$($XLL_CC -print-file-name=libkernel32.a)")/../include
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 $XLL_FLAGS -isystem "$XLL_SYS"
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
step "XLL: UDF harness under wine"
cargo run --offline --locked $J --quiet -p ricemath-pauli-wasm --example fixture_results > target/xll/fixture_results.tsv
# LoadLibrary error 126: the shared XLL imports libgcc_s / winpthread, and wine
# does not search the MinGW library directories. The harness directory is the
# application directory, so the runtime DLLs must sit beside harness.exe.
XLL_GCC_DIR=$(dirname "$($XLL_CC -print-file-name=libgcc_s_seh-1.dll)")
XLL_MINGW_LIB=$(dirname "$($XLL_CC -print-file-name=libwinpthread-1.dll)")
cp "$XLL_GCC_DIR/libgcc_s_seh-1.dll" "$XLL_MINGW_LIB/libwinpthread-1.dll" target/xll/
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" WINEPATH="$XLL_GCC_DIR;$XLL_MINGW_LIB" wine target/xll/harness.exe target/xll/ricemath_pauli.xll target/xll/fixture_results.tsv tests/fixtures
step "R: install the package (r/) and run its testthat tests"
require_tool R
require_tool Rscript
Rscript -e 'library(testthat)' >/dev/null 2>&1 || fail "required R package testthat is missing"
cargo build --offline --locked $J --release -p ricemath-pauli-capi
rm -rf target/r-build target/r-lib
mkdir -p target/r-build target/r-lib
cp -R r/. target/r-build/
rm -f target/r-build/src/*.o target/r-build/src/*.so
r_log=target/r-lib/test.log
RICEMATH_PAULI_INCLUDE="$PWD/capi/include" RICEMATH_PAULI_LIB="$PWD/target/release/libricemath_pauli_capi.a" \
  R CMD INSTALL -l target/r-lib target/r-build >"$r_log" 2>&1 || { cat "$r_log"; fail "R package install failed"; }
RICEMATH_PAULI_REPO="$PWD" R_LIBS="$PWD/target/r-lib" Rscript -e 'library(testthat); library(ricemathpauli); test_dir("r/tests/testthat", reporter = "summary", stop_on_failure = TRUE, package = "ricemathpauli", load_package = "installed")' >"$r_log" 2>&1 || { cat "$r_log"; fail "R tests failed"; }
cat "$r_log"
# With RICEMATH_PAULI_REPO set every R test must run.
if grep -q '== Skipped\|══ Skipped' "$r_log"; then fail "R tests skipped"; fi
step "Java: javac -Xlint:all -Werror, javadoc -Xdoclint:all, tests (java/)"
cargo build --offline --locked $J --release -p ricemath-pauli-capi
node --test java/workflow-test.mjs
bash java/check.sh
step "C#: dotnet build (no package source), dotnet format, tests (csharp/)"
bash csharp/check.sh
step "C#: pack with the C library, replay from the local package folder"
node --test csharp/workflow-test.mjs
bash csharp/pack.sh
step "no scratch leftovers at the repository root"
python3 -I - <<'PY_SCRATCH_ROOT'
import subprocess
import sys


def bad_root_paths(paths):
    # A root path is a tracked path whose first component starts with scratch- or is msg.tmp.
    bad = []
    for path in paths:
        first = path.split("/", 1)[0]
        if first.startswith("scratch-") or first == "msg.tmp":
            if first not in bad:
                bad.append(first)
    return bad


def self_test():
    cases = (
        ("scratch file at root", ["scratch-x/a.txt", "src/lib.rs"], ["scratch-x"]),
        ("msg.tmp at root", ["msg.tmp/log", "README.md"], ["msg.tmp"]),
        ("clean tree", ["src/lib.rs", "tests/x.rs", "scratchpad.md"], []),
        ("nested scratch is allowed", ["docs/scratch-notes.md"], []),
    )
    for name, paths, expected in cases:
        got = bad_root_paths(paths)
        if got != expected:
            sys.exit(f"gate: ERROR: scratch self-test '{name}': expected {expected}, got {got}")


self_test()
tracked = subprocess.run(
    ["git", "ls-files", "-z"], capture_output=True, check=True, text=True
).stdout.split("\x00")
if bad := bad_root_paths([p for p in tracked if p]):
    sys.exit(
        "gate: ERROR: tracked scratch paths at the repository root: " + ", ".join(bad)
    )
PY_SCRATCH_ROOT
step "no tracked scratch, temporary or build files (git ls-files; standard-library check)"
python3 -I tools/check_tracked_scratch.py

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
printf '\nGATE GREEN\n'
