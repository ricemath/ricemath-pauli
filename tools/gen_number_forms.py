"""Write and check the f32 and ratio forms of public functions.

Use ``python3 -I tools/gen_number_forms.py`` with ``--write MODULE...``,
``--check [--complete]`` or ``--join``. Per-module TSV files live in
``docs/number-forms``; generated Rust files live in ``src/generated``.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LISTS = ROOT / "docs/number-forms"
JOINED = ROOT / "docs/number-forms.tsv"
COLUMNS = (
    "function",
    "f64",
    "f32",
    "uncertain",
    "ratio",
    "integer",
    "formula",
    "example",
    "reason",
)
HEAD = "\t".join(COLUMNS) + "\n"
FUNCTION = re.compile(
    r"^pub (?:const )?fn (\w+)(<(?:[^ (]|\([^()]*\))*?>)?\(", re.MULTILINE
)
FORM = re.compile(r"_(?:u|propagate|budget|f32|ratio)$")


def source_functions(module: str) -> list[str]:
    """Find public functions in one Rust module, excluding generated forms."""
    path = ROOT / "src" / f"{module}.rs"
    if not path.is_file():
        message = f"gen_number_forms: missing module: src/{module}.rs"
        raise SystemExit(message)
    text = path.read_text(encoding="utf-8").split("#[cfg(test)]", 1)[0]
    text = re.sub(r"//[^\n]*", "", text)
    return [
        match.group(1)
        for match in FUNCTION.finditer(text)
        if not FORM.search(match.group(1))
    ]


def modules() -> list[str]:
    """List source modules that contain public functions."""
    return [
        p.relative_to(ROOT / "src").with_suffix("").as_posix()
        for p in sorted((ROOT / "src").rglob("*.rs"))
        if p.stem not in {"lib", "number"}
        and "generated" not in p.parts
        and source_functions(p.relative_to(ROOT / "src").with_suffix("").as_posix())
    ]


def expected_list(module: str) -> str:
    """Build the list header and preserve any existing editable cells."""
    path = LISTS / f"{module}.tsv"
    old = path.read_text(encoding="utf-8").splitlines()[1:] if path.is_file() else []
    by_name = {
        line.split("\t", 1)[0]: line.split("\t")
        for line in old
        if line and not line.startswith("#")
    }
    lines = [HEAD.rstrip("\n")]
    for name in source_functions(module):
        cells = by_name.get(name, [name, "", "", "", "", "", "", "", ""])
        cells = (cells + [""] * len(COLUMNS))[: len(COLUMNS)]
        cells[0] = name
        lines.append("\t".join(cells))
    return "\n".join(lines) + "\n"


def check(*, complete: bool) -> None:
    """Verify existing lists and generated files; an absent list is allowed by default."""
    listed = (
        sorted(
            p.relative_to(LISTS).with_suffix("").as_posix()
            for p in LISTS.rglob("*.tsv")
        )
        if LISTS.exists()
        else []
    )
    absent = [m for m in modules() if m not in listed]
    faults = (
        [f"{m}: no docs/number-forms/{m}.tsv; run --write {m}" for m in absent]
        if complete
        else []
    )
    for module in listed:
        path = LISTS / f"{module}.tsv"
        if path.read_text(encoding="utf-8") != expected_list(module):
            faults.append(f"{path.relative_to(ROOT)}: stale; run --write {module}")
    if JOINED.exists():
        expected = (
            "module\t"
            + HEAD
            + "".join(
                f"{m}\t{line}\n"
                for m in listed
                for line in (LISTS / f"{m}.tsv")
                .read_text(encoding="utf-8")
                .splitlines()[1:]
                if line and not line.startswith("#")
            )
        )
        if JOINED.read_text(encoding="utf-8") != expected:
            faults.append("docs/number-forms.tsv: stale; run --join")
    if faults:
        raise SystemExit("\n".join(faults))
    print(
        f"number forms: ok, {len(listed)} modules; without a list: {' '.join(absent) or 'none'}"
    )


def main() -> None:
    """Run the requested operation."""
    args = sys.argv[1:]
    if args[:1] == ["--check"] and set(args) <= {"--check", "--complete"}:
        check(complete="--complete" in args)
    elif args == ["--join"]:
        LISTS.mkdir(parents=True, exist_ok=True)
        body = (
            "module\t"
            + HEAD
            + "".join(
                f"{m}\t{line}\n"
                for m in sorted(p.stem for p in LISTS.glob("*.tsv"))
                for line in (LISTS / f"{m}.tsv")
                .read_text(encoding="utf-8")
                .splitlines()[1:]
                if line and not line.startswith("#")
            )
        )
        JOINED.write_text(body, encoding="utf-8")
    elif args[:1] == ["--write"] and len(args) > 1:
        for module in args[1:]:
            LISTS.mkdir(parents=True, exist_ok=True)
            (LISTS / f"{module}.tsv").write_text(
                expected_list(module), encoding="utf-8"
            )
    else:
        raise SystemExit(__doc__)


if __name__ == "__main__":
    main()
