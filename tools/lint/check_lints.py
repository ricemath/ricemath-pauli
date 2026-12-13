"""Lint standard v1: the tables, the attributes and the shrink-only baseline.

Run from the repository root, or from anywhere:

    python3 -I tools/lint/check_lints.py
    python3 -I tools/lint/check_lints.py --self-test

The standard library only. The repository root is two directories above this file.
"""

import json
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

SKIP_DIRS = {"target", ".git", "node_modules", "__pycache__", ".codegraph"}
SOURCE_SUFFIXES = {
    ".rs",
    ".c",
    ".h",
    ".hh",
    ".hpp",
    ".hxx",
    ".cc",
    ".cpp",
    ".cxx",
    ".inl",
    ".js",
    ".mjs",
    ".cjs",
}

RUST_LINTS = """\
[workspace.lints.rust]
rust_2018_idioms = { level = "deny", priority = -1 }
missing_docs = "deny"
missing_debug_implementations = "deny"
unreachable_pub = "deny"
trivial_casts = "deny"
trivial_numeric_casts = "deny"
unused_qualifications = "deny"
unsafe_op_in_unsafe_fn = "deny"
"""

CLIPPY_LINTS = """\
[workspace.lints.clippy]
all = { level = "deny", priority = -1 }
pedantic = { level = "deny", priority = -1 }
many_single_char_names = "allow"
allow_attributes = "deny"
allow_attributes_without_reason = "deny"
cognitive_complexity = "deny"
dbg_macro = "deny"
expect_used = "deny"
float_cmp_const = "deny"
indexing_slicing = "deny"
lossy_float_literal = "deny"
multiple_unsafe_ops_per_block = "deny"
panic = "deny"
print_stderr = "deny"
print_stdout = "deny"
std_instead_of_core = "deny"
todo = "deny"
undocumented_unsafe_blocks = "deny"
unimplemented = "deny"
unreachable = "deny"
unwrap_used = "deny"
"""

CLIPPY_TOML = """\
cognitive-complexity-threshold = 20
too-many-lines-threshold = 80
too-many-arguments-threshold = 8
allow-unwrap-in-tests = true
allow-expect-in-tests = true
allow-panic-in-tests = true
allow-indexing-slicing-in-tests = true
allow-print-in-tests = true
"""

RUFF_IGNORES = (
    "D203", "D213", "COM812", "ISC001", "N802", "N803", "N806", "PLR2004", "CPY001", "INP001",
    "S101", "T201",
)
RUFF_TOML = (
    'line-length = 100\n\n[lint]\nselect = ["ALL"]\n'
    "ignore = [" + ", ".join(f'"{code}"' for code in RUFF_IGNORES) + "]\n"
)

CLANG_TIDY = (
    "Checks: "
    "'-*,bugprone-*,cert-*,clang-analyzer-*,performance-*,portability-*,readability-*,-bugprone-easily-swappable-parameters,-readability-identifier-length,-readability-magic-numbers,-readability-math-missing-parentheses,-readability-uppercase-literal-suffix,-cert-err33-c,-clang-analyzer-security.insecureAPI.DeprecatedOrUnsafeBufferHandling'\n"
    "WarningsAsErrors: '*'\n"
    "HeaderFilterRegex: 'capi/'\n"
    "CheckOptions:\n"
    "  readability-function-cognitive-complexity.Threshold: 20\n"
    "  readability-function-size.LineThreshold: 80\n"
)

CARGO_CONFIG = """\
[env]
CLIPPY_CONF_DIR = { value = "tools/lint", relative = true }
"""

TSCONFIG_OPTIONS = {
    "strict": True,
    "allowJs": True,
    "checkJs": True,
    "noEmit": True,
    "noUnusedLocals": True,
    "noUnusedParameters": True,
    "noImplicitReturns": True,
    "noFallthroughCasesInSwitch": True,
    "exactOptionalPropertyTypes": True,
    "noImplicitOverride": True,
    "target": "es2022",
    "lib": ["es2022", "dom"],
    "module": "nodenext",
    "moduleResolution": "nodenext",
    "types": [],
}

TEXT_FILES = {
    "tools/lint/clippy.toml": CLIPPY_TOML,
    "tools/lint/ruff.toml": RUFF_TOML,
    "tools/lint/clang-tidy.yaml": CLANG_TIDY,
    ".cargo/config.toml": CARGO_CONFIG,
}

SECTION_RE = re.compile(r"(?m)^\[([^\]]+)\]\s*$")
FORBID_RE = re.compile(r"#\s*!\s*\[\s*forbid\s*\(\s*unsafe_code\s*\)\s*\]")
DIRECT_EXPECT_RE = re.compile(r"#\s*!?\s*\[\s*expect\s*\(")
DIRECT_ALLOW_RE = re.compile(r"#\s*!?\s*\[\s*allow\s*\(")
CFG_ATTR_RE = re.compile(r"\bcfg_attr\s*\(")
REASON_RE = re.compile(r"\breason\s*=\s*\"")
NOQA_RE = re.compile(r"#\s*noqa\b")
def repo_root() -> Path:
    """Return the repository root (two directories above this file)."""
    return Path(__file__).resolve().parents[2]


def significant_lines(text: str) -> list[str]:
    """Drop blank lines and whole-line comments."""
    kept = []
    for line in text.splitlines():
        stripped = line.strip()
        if not stripped or stripped.startswith("#"):
            continue
        kept.append(stripped)
    return kept


def sections(text: str) -> list[tuple[str, str]]:
    """Return ``(header, body)`` for each TOML section."""
    found = list(SECTION_RE.finditer(text))
    out = []
    for index, match in enumerate(found):
        end = found[index + 1].start() if index + 1 < len(found) else len(text)
        out.append((match.group(1).strip(), text[match.end() : end]))
    return out


def section_map(text: str) -> dict[str, str]:
    """Map a section header to its body. A repeated header keeps the first body."""
    mapped: dict[str, str] = {}
    for header, body in sections(text):
        mapped.setdefault(header, body)
    return mapped


def read_balanced(text: str, open_index: int) -> tuple[str, int]:
    """Return the inside of the ``(`` at ``open_index``, and the index after its close."""
    depth = 1
    index = open_index + 1
    length = len(text)
    while index < length:
        char = text[index]
        if char == '"':
            index += 1
            while index < length:
                if text[index] == "\\":
                    index += 2
                    continue
                if text[index] == '"':
                    index += 1
                    break
                index += 1
            continue
        if char == "(":
            depth += 1
        elif char == ")":
            depth -= 1
            if depth == 0:
                return text[open_index + 1 : index], index + 1
        index += 1
    return text[open_index + 1 :], length


def _ident_at(text: str, index: int, name: str) -> bool:
    if not text.startswith(name, index):
        return False
    before = text[index - 1] if index else ""
    after_index = index + len(name)
    after = text[after_index] if after_index < len(text) else ""
    if before.isalnum() or before == "_":
        return False
    return not (after.isalnum() or after == "_")


def reason_index(inner: str) -> int:
    """Index of the ``reason`` key at parenthesis depth 0, or the length of ``inner``."""
    depth = 0
    index = 0
    length = len(inner)
    while index < length:
        char = inner[index]
        if char == '"':
            _, index = _skip_string(inner, index)
            continue
        if char == "(":
            depth += 1
        elif char == ")":
            depth -= 1
        elif depth == 0 and _ident_at(inner, index, "reason"):
            cursor = index + len("reason")
            while cursor < length and inner[cursor].isspace():
                cursor += 1
            if cursor < length and inner[cursor] == "=":
                return index
        index += 1
    return length


def _skip_string(text: str, index: int) -> tuple[str, int]:
    """Skip double-quoted string at ``index``; return unused text and new index."""
    index += 1
    length = len(text)
    while index < length:
        if text[index] == "\\":
            index += 2
            continue
        if text[index] == '"':
            return "", index + 1
        index += 1
    return "", length


def split_top_commas(text: str) -> list[str]:
    """Split ``text`` on commas that are not inside parentheses or strings."""
    parts: list[str] = []
    start = 0
    depth = 0
    index = 0
    length = len(text)
    while index < length:
        char = text[index]
        if char == '"':
            _, index = _skip_string(text, index)
            continue
        if char == "(":
            depth += 1
        elif char == ")":
            depth -= 1
        elif char == "," and depth == 0:
            parts.append(text[start:index])
            start = index + 1
        index += 1
    parts.append(text[start:])
    return parts


def lint_names(inner: str) -> list[str]:
    """Lint names in an ``expect`` attribute, the tokens before ``reason``."""
    head = inner[: reason_index(inner)]
    names = []
    for part in split_top_commas(head):
        name = "".join(part.split())
        if name:
            names.append(name)
    return names


def iter_expect_inners(text: str) -> list[str]:
    """Bodies of ``#[expect]``, ``#![expect]`` and ``cfg_attr`` ``expect`` attributes."""
    inners = []
    for match in DIRECT_EXPECT_RE.finditer(text):
        inner, _end = read_balanced(text, match.end() - 1)
        inners.append(inner)
    for match in CFG_ATTR_RE.finditer(text):
        inner, _end = read_balanced(text, match.end() - 1)
        inners.extend(_expects_inside_cfg(inner))
    return inners


def _expects_inside_cfg(inner: str) -> list[str]:
    found = []
    depth = 0
    index = 0
    length = len(inner)
    while index < length:
        char = inner[index]
        if char == '"':
            _, index = _skip_string(inner, index)
            continue
        if char == "(":
            depth += 1
            index += 1
            continue
        if char == ")":
            depth -= 1
            index += 1
            continue
        if depth == 0 and _ident_at(inner, index, "expect"):
            cursor = index + len("expect")
            while cursor < length and inner[cursor].isspace():
                cursor += 1
            if cursor < length and inner[cursor] == "(":
                body, index = read_balanced(inner, cursor)
                found.append(body)
                continue
        index += 1
    return found


def allow_attribute(text: str) -> bool:
    """Find an ``allow`` lint attribute, including ``cfg_attr``."""
    if DIRECT_ALLOW_RE.search(text):
        return True
    if re.search(r"#\s*!?\s*\[[^\]]*?\ballow\s*\(", text, re.DOTALL):
        return True
    for match in CFG_ATTR_RE.finditer(text):
        inner, _end = read_balanced(text, match.end() - 1)
        if re.search(r"(^|[\s,(])allow\s*\(", inner):
            return True
    return False


def marker_count(text: str) -> int:
    """Count suppression markers. The needles are built so this file holds none of them."""
    next_line = "NOLINT" + "NEXTLINE"
    plain = "NOLINT"
    cppcheck = "cppcheck-" + "suppress"
    nolint = "//" + "nolint:"
    count = text.count(next_line)
    without = text.replace(next_line, " ")
    count += without.count(plain)
    count += text.count(cppcheck)
    count += text.count(nolint)
    return count


def iter_files(root: Path, suffixes: set[str] | None) -> list[Path]:
    """Walk ``root``, skip build and cache directories, and optionally filter by suffix."""
    found = []
    for dirpath, dirnames, filenames in root.walk():
        dirnames[:] = [name for name in dirnames if name not in SKIP_DIRS]
        for name in filenames:
            path = dirpath / name
            if suffixes is not None and path.suffix not in suffixes:
                continue
            found.append(path)
    return found


def rel(root: Path, path: Path) -> str:
    """Return ``path`` relative to ``root`` with forward slashes."""
    return path.relative_to(root).as_posix()


UNSAFE_MEMBERS = ("capi/Cargo.toml", "wasm/Cargo.toml")


def check_workspace(root: Path, faults: list[str]) -> None:
    """R1: workspace lints; forbid unsafe except for the members capi/ and wasm/."""
    cargo_files = [path for path in iter_files(root, None) if path.name == "Cargo.toml"]
    workspaces = []
    for path in cargo_files:
        text = path.read_text(encoding="utf-8")
        headers = [header for header, _body in sections(text)]
        if "workspace" in headers:
            workspaces.append((path, text, headers))
    if not workspaces:
        faults.append("check_lints: Cargo.toml: no [workspace] table")
        return
    for path, text, headers in workspaces:
        mapped = section_map(text)
        name = rel(root, path)
        _expect_table(faults, name, mapped, "workspace.lints.rust", RUST_LINTS)
        _expect_table(faults, name, mapped, "workspace.lints.clippy", CLIPPY_LINTS)
        member_paths = _member_manifests(path, text, headers)
        for member in member_paths:
            member_name = rel(root, member) if member.is_file() else f"{rel(root, path)} member"
            if not member.is_file():
                faults.append(f"check_lints: {member_name}: workspace member manifest is missing")
                continue
            member_text = member.read_text(encoding="utf-8")
            _check_member_lints(faults, rel(root, member), member_text)
            lib = member.parent / "src" / "lib.rs"
            if (rel(root, member) not in UNSAFE_MEMBERS and lib.is_file()
                    and not FORBID_RE.search(lib.read_text(encoding="utf-8"))):
                faults.append(
                    f"check_lints: {rel(root, lib)}: missing #![forbid(unsafe_code)]"
                )


def _expect_table(
    faults: list[str], name: str, mapped: dict[str, str], header: str, expected: str
) -> None:
    if header not in mapped:
        faults.append(f"check_lints: {name}: missing [{header}]")
        return
    got = significant_lines(f"[{header}]\n{mapped[header]}")
    want = significant_lines(expected)
    if got != want:
        faults.append(f"check_lints: {name}: [{header}] does not match lint standard v1")


def _member_manifests(path: Path, text: str, headers: list[str]) -> list[Path]:
    body = section_map(text).get("workspace", "")
    match = re.search(r"(?m)^members\s*=\s*\[(.*?)\]", body, re.DOTALL)
    if match:
        members = re.findall(r'"([^"]*)"', match.group(1))
    elif "package" in headers:
        members = ["."]
    else:
        members = []
    manifests = []
    for member in members:
        if member == ".":
            manifests.append(path)
        else:
            manifests.append(path.parent / member / "Cargo.toml")
    return manifests


def _check_member_lints(faults: list[str], name: str, text: str) -> None:
    headers = [header for header, _body in sections(text)]
    dotted = [header for header in headers if header.startswith("lints.")]
    if dotted:
        faults.append(f"check_lints: {name}: [lints.*] table is not allowed ({dotted[0]})")
    if "lints" not in headers:
        faults.append(f"check_lints: {name}: missing [lints] workspace = true")
        return
    body = significant_lines(section_map(text)["lints"])
    if body != ["workspace = true"]:
        faults.append(f"check_lints: {name}: [lints] must be only workspace = true")


def check_texts(root: Path, faults: list[str]) -> None:
    """R2: the lint config files match the constants in this script."""
    for relative, expected in TEXT_FILES.items():
        path = root / relative
        if not path.is_file():
            faults.append(f"check_lints: {relative}: missing")
            continue
        got = significant_lines(path.read_text(encoding="utf-8"))
        want = significant_lines(expected)
        if got != want:
            faults.append(f"check_lints: {relative}: text does not match lint standard v1")
    ts_path = root / "tools" / "lint" / "tsconfig.lint.json"
    relative = "tools/lint/tsconfig.lint.json"
    if not ts_path.is_file():
        faults.append(f"check_lints: {relative}: missing")
        return
    try:
        document = json.loads(ts_path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as exc:
        faults.append(f"check_lints: {relative}: invalid json ({exc})")
        return
    options = document.get("compilerOptions")
    if options != TSCONFIG_OPTIONS:
        faults.append(f"check_lints: {relative}: compilerOptions do not match lint standard v1")


def check_attributes(root: Path, faults: list[str]) -> None:
    """R3: no ``allow`` attribute, every ``expect`` has a reason, no noqa directive."""
    for path in iter_files(root, {".rs"}):
        text = path.read_text(encoding="utf-8")
        name = rel(root, path)
        if allow_attribute(text):
            faults.append(f"check_lints: {name}: allow attribute")
        for inner in iter_expect_inners(text):
            if not REASON_RE.search(inner):
                faults.extend([f"check_lints: {name}: expect attribute has no reason"])
    noqa = "#" + " noqa"
    for path in iter_files(root, {".py"}):
        text = path.read_text(encoding="utf-8")
        if NOQA_RE.search(text) or noqa in text:
            faults.append(f"check_lints: {rel(root, path)}: noqa directive")


def exception_counts(root: Path) -> dict[str, int]:
    """R4 counts: expect lint names plus suppression markers, per file."""
    counts: dict[str, int] = {}
    for path in iter_files(root, SOURCE_SUFFIXES):
        text = path.read_text(encoding="utf-8", errors="replace")
        count = marker_count(text)
        if path.suffix == ".rs":
            for inner in iter_expect_inners(text):
                count += len(lint_names(inner))
        if count:
            counts[rel(root, path)] = count
    return counts


def check_baseline(root: Path, faults: list[str]) -> int:
    """Compare the marker counts with ``tools/lint/baseline.txt``. Return the total."""
    path = root / "tools" / "lint" / "baseline.txt"
    relative = "tools/lint/baseline.txt"
    if not path.is_file():
        faults.append(f"check_lints: {relative}: missing")
        return 0
    listed, header = _parse_exception_baseline(path, relative, faults)
    if not header:
        faults.append(f"check_lints: {relative}: header comment must say the list only shrinks")
    actual = exception_counts(root)
    if actual != listed:
        for file_name in sorted(set(actual) | set(listed)):
            got = actual.get(file_name)
            want = listed.get(file_name)
            if got != want:
                faults.append(
                    f"check_lints: {relative}: {file_name} count is {got}, baseline has {want}"
                )
    return sum(listed.values())


def _parse_exception_baseline(
    path: Path, relative: str, faults: list[str]
) -> tuple[dict[str, int], bool]:
    """Read baseline rows and report malformed or duplicate entries."""
    listed: dict[str, int] = {}
    header = False
    for line in path.read_text(encoding="utf-8").splitlines():
        stripped = line.strip()
        if stripped.startswith("#"):
            header |= "only shrinks" in stripped
            continue
        if not stripped:
            continue
        parts = stripped.split()
        if len(parts) != 2 or not parts[1].isdigit():
            faults.append(f"check_lints: {relative}: bad line {stripped!r}")
            continue
        file_name, count_text = parts
        count = int(count_text)
        if file_name in listed:
            faults.append(f"check_lints: {relative}: duplicate {file_name}")
        if count < 1:
            faults.append(f"check_lints: {relative}: {file_name} count must be positive")
        listed[file_name] = count
    return listed, header



def _ruff_report(
    root: Path, relative: str, faults: list[str]
) -> list:
    """Run configured Ruff and decode its finding report."""
    ruff = shutil.which("ruff")
    if ruff is None:
        return []
    # The gate runs on Unix. env resolves the same local Ruff checked above;
    # all arguments are fixed, and no shell interprets repository path names.
    # Match iter_files: only .py files, the same skipped directories, no Git ignores.
    completed = subprocess.run(
        ["/usr/bin/env", "ruff", "check", "--config", "tools/lint/ruff.toml",
         "--config", 'include = ["*.py"]',
         "--config", 'exclude = ["target", ".git", "node_modules", "__pycache__", ".codegraph"]',
         "--no-respect-gitignore", "--output-format", "json", "tools", "tests"],
        cwd=root, capture_output=True, text=True, check=False,
    )
    if completed.returncode not in (0, 1):
        faults.append(
            f"check_lints: {relative}: ruff exited {completed.returncode}: "
            f"{completed.stderr.strip()}"
        )
        return []
    try:
        return json.loads(completed.stdout or "[]")
    except json.JSONDecodeError as exc:
        faults.append(f"check_lints: {relative}: ruff json is invalid ({exc})")
        return []


def _ruff_finding(item: dict, root: Path) -> tuple[str, str]:
    filename = Path(item["filename"])
    if filename.is_absolute():
        file_name = filename.resolve().relative_to(root).as_posix()
    else:
        file_name = filename.as_posix()
    return file_name, item["code"]


def _compare_ruff_findings(found: set, listed: set, relative: str, faults: list[str]) -> None:
    """Report Ruff findings missing from, or extra in, the baseline."""
    for delta, message in ((found - listed, "unlisted"), (listed - found, "absent")):
        if delta:
            sample = ", ".join(
                f"{file_name}:{code}" for file_name, code in sorted(delta)[:8]
            )
            faults.append(f"check_lints: {relative}: {message} ruff findings: {sample}")


def _listed_ignores(ignores: dict, relative: str, faults: list[str]) -> set:
    """Return the (file, code) pairs of the per-file ignore table, reporting bad entries."""
    listed = set()
    for file_name, codes in ignores.items():
        if not isinstance(codes, list):
            faults.append(f"check_lints: {relative}: {file_name} ignores must be a list")
            continue
        listed.update((file_name.replace("\\", "/"), str(code)) for code in codes)
    return listed


def check_ruff_baseline(root: Path, faults: list[str]) -> None:
    """R5: the ruff baseline file lists exactly the strict-config findings."""
    relative = "tools/lint/ruff-baseline.toml"
    path = root / relative
    if not path.is_file():
        faults.append(f"check_lints: {relative}: missing")
        return
    try:
        document = tomllib.loads(path.read_text(encoding="utf-8"))
    except tomllib.TOMLDecodeError as exc:
        faults.append(f"check_lints: {relative}: invalid toml ({exc})")
        return
    if set(document) - {"extend", "lint"}:
        faults.append(f"check_lints: {relative}: unexpected top-level key")
    if document.get("extend") != "ruff.toml":
        faults.append(f'check_lints: {relative}: extend must be "ruff.toml"')
    lint = document.get("lint", {})
    if not isinstance(lint, dict) or set(lint) - {"extend-per-file-ignores"}:
        faults.append(f"check_lints: {relative}: only [lint.extend-per-file-ignores] is allowed")
        return
    ignores = lint.get("extend-per-file-ignores", {})
    if not isinstance(ignores, dict):
        faults.append(f"check_lints: {relative}: extend-per-file-ignores must be a table")
        return
    listed = _listed_ignores(ignores, relative, faults)
    py_files = sorted(
        rel(root, file_path)
        for file_path in iter_files(root, {".py"})
        if rel(root, file_path).startswith(("tools/", "tests/"))
    )
    if not py_files:
        if listed:
            faults.append(f"check_lints: {relative}: ignores set but no Python files")
        return
    reported = _ruff_report(root, relative, faults)
    found = {_ruff_finding(item, root) for item in reported}
    _compare_ruff_findings(found, listed, relative, faults)

def check(root: Path) -> tuple[list[str], int]:
    """Run R1 through R5. Return the faults and the baseline total."""
    faults: list[str] = []
    check_workspace(root, faults)
    check_texts(root, faults)
    check_attributes(root, faults)
    total = check_baseline(root, faults)
    check_ruff_baseline(root, faults)
    return faults, total


def _copy_repo(src: Path, dst: Path) -> None:
    def ignore(directory: str, names: list[str]) -> set[str]:
        del directory
        return {name for name in names if name in SKIP_DIRS}

    shutil.copytree(src, dst, ignore=ignore)


def _run_copy(copy: Path) -> tuple[int, str]:
    # The fixed relative path selects this checker's isolated copy in cwd.
    completed = subprocess.run(
        [sys.executable, "-I", "tools/lint/check_lints.py"],
        cwd=copy, capture_output=True, text=True, check=False,
    )
    output = (completed.stdout or "") + (completed.stderr or "")
    return completed.returncode, output


def self_test(root: Path) -> int:
    """R6: a clean copy passes, and each of the three mutations fails."""
    with tempfile.TemporaryDirectory() as tmp:
        base = Path(tmp) / "base"
        _copy_repo(root, base)
        code, output = _run_copy(base)
        if code != 0:
            print("check_lints: self-test: clean copy failed")
            sys.stdout.write(output)
            return 1
        mutations = (
            ("allow attribute", _mutate_allow),
            ("pedantic warn", _mutate_pedantic),
            ("unlisted expect", _mutate_expect),
        )
        for label, mutate in mutations:
            dest = Path(tmp) / label.replace(" ", "-")
            _copy_repo(base, dest)
            mutate(dest)
            mutated, mutated_output = _run_copy(dest)
            if mutated == 0:
                print(f"check_lints: self-test: {label} was accepted")
                sys.stdout.write(mutated_output)
                return 1
    print("lint standard v1: self-test ok")
    return 0


def _mutate_allow(root: Path) -> None:
    path = root / "src" / "lib.rs"
    path.write_text(path.read_text(encoding="utf-8") + "\n#[allow(dead_code)]\n", encoding="utf-8")


def _mutate_pedantic(root: Path) -> None:
    path = root / "Cargo.toml"
    text = path.read_text(encoding="utf-8")
    old = 'pedantic = { level = "deny", priority = -1 }'
    new = 'pedantic = { level = "warn", priority = -1 }'
    if old not in text:
        message = "check_lints: self-test: pedantic deny line is missing"
        raise SystemExit(message)
    path.write_text(text.replace(old, new, 1), encoding="utf-8")


def _mutate_expect(root: Path) -> None:
    path = root / "src" / "lib.rs"
    addition = '\n#[expect(clippy::unwrap_used, reason = "x")]\n'
    path.write_text(path.read_text(encoding="utf-8") + addition, encoding="utf-8")


def main(argv: list[str]) -> int:
    """Check this tree, or run the self-test when asked."""
    root = repo_root()
    if "--self-test" in argv:
        return self_test(root)
    faults, total = check(root)
    if faults:
        for line in faults:
            print(line)
        return 1
    print(f"lint standard v1: ok, {total} baseline exceptions")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
