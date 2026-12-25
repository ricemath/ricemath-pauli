"""Gate check of spec/*.yaml (standard library only): python3 -I tools/check_specs.py.

Each spec names a function module declared in src/lib.rs, has the keys below, a `read:` value
for each citation, the routes O, S and P with a test file, and a fixture `<file> <key>` whose
key has rows in that file (or `all`). Each `pub fn` of a function module is in the `functions`
list of exactly one spec of that module. A spec has status `implemented` exactly when all its
functions exist (a part is an error), and then its test file exists.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MODULES = [
    "pauli",
    "tableau",
    "text",
    "tableau_text",
    "single",
    "two",
    "circuit",
    "compose",
    "inverse",
    "synthesis",
    "random",
    "state",
]
KEYS = [
    "name",
    "module",
    "status",
    "row",
    "functions",
    "signatures",
    "summary",
    "fixture",
    "formula",
    "range_note",
    "citations",
    "validation",
    "types",
]
READ = {"direct", "via", "none"}


def keys_of(fixture_file: str) -> set[str] | None:
    """Return fixture keys, or None when the file is missing."""
    path = ROOT / "tests" / "fixtures" / fixture_file
    if not path.is_file():
        return None
    return {
        line.split("\t", 1)[0]
        for line in path.read_text(encoding="utf-8").splitlines()
        if not line.startswith("#")
    }


def _functions(errors: list[str]) -> dict[str, str]:
    """Collect public functions and report missing module declarations."""
    lib = (ROOT / "src" / "lib.rs").read_text(encoding="utf-8")
    fns = {}
    for mod in MODULES:
        path = ROOT / "src" / f"{mod}.rs"
        if not path.is_file() or f"pub mod {mod};" not in lib:
            errors.append(f"module {mod}: src/{mod}.rs missing or not declared in src/lib.rs")
            continue
        for name in re.findall(
            r"^pub (?:const )?fn (\w+)", path.read_text(encoding="utf-8"), re.MULTILINE
        ):
            fns[f"{mod}::{name}"] = mod
    return fns


def _fixture(top: dict[str, str], where: pathlib.Path, errors: list[str]) -> None:
    """Check that the fixture file and requested key exist."""
    parts = top["fixture"].split()
    if len(parts) != 2:
        errors.append(f"{where}: fixture must be '<file> <key>'")
    else:
        ks = keys_of(parts[0])
        if ks is None:
            errors.append(f"{where}: fixture file {parts[0]} missing")
        elif parts[1] != "all" and parts[1] not in ks:
            errors.append(f"{where}: fixture key {parts[1]} has no rows in {parts[0]}")


def _validation(text: str, where: pathlib.Path, errors: list[str]) -> list[str]:
    """Check citation metadata and validation routes, returning test paths."""
    reads = re.findall(r"^\s+read:\s*(\S+)", text, re.MULTILINE)
    if not reads or any(r not in READ for r in reads):
        errors.append(f"{where}: each citation needs read: direct, via or none")
    if len(re.findall(r"^\s+read:\s*via\b", text, re.MULTILINE)) != len(
        re.findall(r"^\s+via:", text, re.MULTILINE)
    ):
        errors.append(f"{where}: each citation with read: via needs a via: line")
    routes = re.findall(r"^\s+- route:\s*(\S+)", text, re.MULTILINE)
    tests = re.findall(r"^\s+test:\s*(\S+)", text, re.MULTILINE)
    if sorted(routes) != ["O", "P", "S"] or len(tests) != 3:
        errors.append(f"{where}: needs the routes O, S and P, each with a test")
    return tests


def _status(
    top: dict[str, str],
    listed: list[str],
    fns: dict[str, str],
    tests: list[str],
    *,
    where: pathlib.Path,
) -> list[str]:
    """Check implementation status and the test paths for implemented functions."""
    errors: list[str] = []
    mod, status = top["module"], top["status"]
    exist = [fns.get(f"{mod}::{f}") == mod for f in listed]
    if status not in ("planned", "implemented"):
        errors.append(f"{where}: status must be planned or implemented")
    elif any(exist) and not all(exist):
        errors.append(f"{where}: only some of {listed} exist in src/{mod}.rs")
    elif all(exist) != (status == "implemented"):
        errors.append(
            f"{where}: status {status}, but the functions in src/{mod}.rs exist: {all(exist)}"
        )
    elif status == "implemented":
        errors += [
            f"{where}: test file {t} missing" for t in set(tests) if not (ROOT / t).is_file()
        ]

    return errors


def _spec(
    spec: pathlib.Path,
    fns: dict[str, str],
    owner: dict[str, pathlib.Path],
    errors: list[str],
) -> None:
    """Check one spec and record the owner of each listed function."""
    text = spec.read_text(encoding="utf-8")
    top = dict(re.findall(r"^(\w+):\s*(.*)$", text, re.MULTILINE))
    where = spec.relative_to(ROOT)
    missing = [k for k in KEYS if k not in top]
    if missing:
        errors.append(f"{where}: missing keys {missing}")
        return
    name, mod = top["name"], top["module"]
    if spec.stem != name:
        errors.append(f"{where}: file name differs from name {name}")
    if mod not in MODULES:
        errors.append(f"{where}: module {mod} is not a function module")
    listed = [f.strip() for f in top["functions"].strip("[]").split(",") if f.strip()]
    if not listed:
        errors.append(f"{where}: functions list is empty")
    for f in listed:
        if f"{mod}::{f}" in owner:
            errors.append(f"{where}: {f} is also in {owner[f'{mod}::{f}']}")
        owner[f"{mod}::{f}"] = where
        if not re.search(rf"pub (const )?fn {f}[<(]", text):
            errors.append(f"{where}: signatures do not name pub fn {f}")
    _fixture(top, where, errors)
    tests = _validation(text, where, errors)
    errors.extend(_status(top, listed, fns, tests, where=where))


def main() -> None:
    """Validate every spec and report inconsistencies in deterministic order."""
    errors: list[str] = []
    fns = _functions(errors)
    owner: dict[str, pathlib.Path] = {}
    specs = sorted((ROOT / "spec").glob("*.yaml"))
    for spec in specs:
        _spec(spec, fns, owner, errors)
    errors += [
        f"src/{mod}.rs: pub fn {n.split('::')[1]} is in no spec"
        for n, mod in fns.items()
        if n not in owner
    ]
    for e in errors:
        print(f"check_specs: {e}", file=sys.stderr)
    if errors:
        sys.exit(1)
    print(
        f"check_specs: {len(specs)} specs, {len(owner)} functions, "
        f"{len(fns)} implemented, all consistent"
    )


if __name__ == "__main__":
    main()
