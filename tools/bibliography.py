"""Register of sources and methods of the public functions (standard library only).

`--check` fails, with the name and what to write, when the register and the code disagree.
`--write` makes the generated files: docs/bibliography/works.bib, docs/pages/bibliography.md, the
`# References` part of each rustdoc, the `**Sources:**` line of each function in
docs/pages/functions.md and the `**Sources and methods:**` line of README.md.
The form is explained in docs/bibliography/README.md. `--root DIR` selects another repository.
"""

import argparse
import re
import sys
import tomllib
from itertools import starmap
from pathlib import Path

KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
READS = {"direct", "via", "none"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
RANK = {"none": 0, "via": 1, "direct": 2}
WORDS = {
    "direct": "read directly by the authors",
    "via": "taken from another source that was read",
    "none": "not read by the authors",
}


def slug(heading: str) -> str:
    """Anchor of a heading."""
    return re.sub(r"[^\w\- ]", "", heading.strip().lower()).replace(" ", "-")


def load(root: Path) -> tuple[dict, dict, dict, dict]:
    """Read the four register files."""

    def toml(rel: str) -> dict:
        p = root / rel
        return tomllib.loads(p.read_text()) if p.exists() else {}

    def tsv(rel: str) -> dict:
        out = {}
        p = root / rel
        if p.exists():
            for line in p.read_text().splitlines():
                if line.strip():
                    name, _, reason = line.partition("\t")
                    out[name] = reason
        return out

    return (
        toml("docs/bibliography/works.toml"),
        toml("docs/bibliography/functions.toml"),
        tsv("docs/missing-citations.txt"),
        tsv("docs/bibliography/first-gaps.txt"),
    )


def scan(root: Path) -> list:
    """Public functions of src/*.rs: list of (module, type or None, name, path, line index)."""
    found = []
    for path in sorted((root / "src").glob("*.rs")):
        mod = path.stem
        typ = None
        lines = path.read_text().splitlines()
        for i, line in enumerate(lines):
            if line.startswith("#[cfg(test)]"):
                break
            m = re.match(r"impl(?:<.*>)?\s+(?:[\w:<>']+\s+for\s+|(\w+))", line)
            if line.startswith("impl"):
                typ = m.group(1) if m else None
                if " for " in line:
                    typ = None
                continue
            if line.startswith("}"):
                typ = None
            m = re.match(r"(\s*)pub (?:const )?(?:unsafe )?fn (\w+)", line)
            if m and ((m.group(1) == "" and typ is None) or (m.group(1) == "    " and typ)):
                found.append((mod, typ, m.group(2), path, i))
    return found


def keys_of(found: list) -> dict:
    """Register key of each function; a free name used by two modules becomes module::name."""
    count = {}
    for _mod, typ, name, _, _ in found:
        if typ is None:
            count[name] = count.get(name, 0) + 1
    out = {}
    for item in found:
        mod, typ, name = item[:3]
        key = f"{typ}::{name}" if typ else (f"{mod}::{name}" if count[name] > 1 else name)
        out[key] = item
    return out


def headings(root: Path, rel: str) -> set:
    """Anchors of the headings of a Markdown file."""
    p = root / rel
    if not p.exists():
        return set()
    return {slug(m.group(1)) for m in re.finditer(r"^#+\s+(.*?)\s*$", p.read_text(), re.MULTILINE)}


def has_section(root: Path, entry: dict) -> bool:
    """Tell whether the method heading of an entry exists."""
    method = entry.get("method", "")
    path, _, anchor = method.partition("#")
    return bool(path) and bool(anchor) and anchor in headings(root, path)


def resolve(funcs: dict, key: str) -> tuple:
    """Entry for a key, also through a Type::* wildcard."""
    if key in funcs:
        return funcs[key], key
    if "::" in key:
        typ, _, name = key.partition("::")
        wild = funcs.get(f"{typ}::*")
        if wild and name in wild.get("covers", []):
            return wild, f"{typ}::*"
    return None, None


def is_complete(root: Path, funcs: dict, key: str, seen: tuple = ()) -> bool:
    """Tell whether the function has a complete source entry."""
    entry, _ = resolve(funcs, key)
    if entry is None or key in seen:
        return False
    kind = entry.get("kind")
    if kind == "same-as":
        return is_complete(root, funcs, entry.get("of", ""), (*seen, key))
    if kind in ("definition", "derived"):
        return has_section(root, entry)
    return any(
        r.get("read") in ("direct", "via") and r.get("locator", "missing") not in ("", "missing")
        for r in entry.get("refs", [])
    )


def spec_citations(root: Path) -> list:
    """(file, work key, read) of each spec citation that names a work."""
    out = []
    for p in sorted((root / "spec").glob("*.yaml")):
        work = None
        for line in p.read_text().splitlines():
            m = re.match(r"\s*(?:-\s+)?work:\s*\"?([\w\-]+)\"?\s*$", line)
            if m:
                work = m.group(1)
            m = re.match(r"\s*read:\s*(\w+)", line)
            if m and work:
                out.append((p.name, work, m.group(1)))
                work = None
    return out


def check_works(works: dict) -> list:
    """Errors in works.toml."""
    errs = []
    for k, w in works.items():
        if w.get("kind") not in WORK_KINDS:
            errs.append(f"works.toml [{k}]: kind must be one of {sorted(WORK_KINDS)}")
        errs += [
            f"works.toml [{k}]: write the key {f}"
            for f in ("authors", "title", "year", "checked")
            if f not in w
        ]
    return errs


def check_ref(key: str, r: dict, works: dict) -> list:
    """Errors in one ref of an entry."""
    w = r.get("work")
    pre = f"functions.toml [{key}]: ref {w}"
    errs = []
    if w not in works:
        errs.append(f"functions.toml [{key}]: ref names work {w!r}; add it to works.toml")
    if r.get("read") not in READS:
        errs.append(f"{pre}: read must be direct, via or none")
    if r.get("role") not in ROLES:
        errs.append(f"{pre}: role must be one of {sorted(ROLES)}")
    if r.get("read") == "via" and r.get("via") not in works:
        errs.append(f"{pre}: read is via; write via = <key of the work that was read>")
    if r.get("read") in ("direct", "via") and not r.get("locator"):
        errs.append(f'{pre}: write a locator, or read = none and locator = "missing"')
    return errs


def check_entry(root: Path, key: str, e: dict, ctx: tuple) -> list:
    """Check one functions.toml entry; ctx is (keys, works, funcs)."""
    keys, works, funcs = ctx
    errs = []
    if key not in keys and not (key.endswith("::*") and any(k.startswith(key[:-1]) for k in keys)):
        errs.append(
            f"functions.toml [{key}]: no such public function in src/; remove it or fix the name"
        )
    if e.get("kind") not in KINDS:
        errs.append(f"functions.toml [{key}]: kind must be one of {sorted(KINDS)}")
    errs += [
        f"functions.toml [{key}]: covers {n}, which is not a public function"
        for n in e.get("covers", [])
        if f"{key[:-1]}{n}" not in keys
    ]
    if e.get("kind") == "same-as":
        if e.get("of") not in funcs:
            errs.append(f"functions.toml [{key}]: of = {e.get('of')!r} has no entry")
        if e.get("refs"):
            errs.append(f"functions.toml [{key}]: a same-as entry has no refs")
        return errs
    if e.get("kind") in ("definition", "derived") or e.get("method"):
        if not has_section(root, e):
            errs.append(
                f"functions.toml [{key}]: write the heading of method = {e.get('method')!r}"
                " in docs/methods/<module>.md"
            )
    elif e.get("kind") in KINDS:
        errs.append(f'functions.toml [{key}]: write method = "docs/methods/<module>.md#<heading>"')
    for r in e.get("refs", []):
        errs += check_ref(key, r, works)
    return errs


def check_gaps(root: Path, keys: dict, funcs: dict, gaps: dict, first: dict) -> list:
    """Errors of the gap lists."""
    errs = []
    for key in keys:
        entry, ekey = resolve(funcs, key)
        complete = entry is not None and is_complete(root, funcs, key)
        listed = key in gaps or ekey in gaps
        if entry is None:
            if key not in gaps:
                errs.append(
                    f"{key}: public function with no entry; add it to functions.toml, "
                    "or to docs/missing-citations.txt and docs/bibliography/first-gaps.txt"
                )
        elif complete and listed:
            errs.append(f"{key}: complete, so remove it from docs/missing-citations.txt")
        elif not complete and not listed:
            errs.append(
                f"{key}: no complete source; add `{key}<TAB>reason` to docs/missing-citations.txt"
            )
    errs += [
        f"{n}: in docs/missing-citations.txt but not in docs/bibliography/first-gaps.txt; "
        "the gap list only gets shorter"
        for n in gaps
        if n not in first
    ]
    errs += [
        f"{n}: in first-gaps.txt, but no such public function in src/"
        for n in first
        if n not in keys and not n.endswith("::*")
    ]
    return errs


def check(root: Path) -> list:
    """All errors of the register."""
    works, funcs, gaps, first = load(root)
    keys = keys_of(scan(root))
    errs = check_works(works)
    register_read = {}
    for key, e in funcs.items():
        errs += check_entry(root, key, e, (keys, works, funcs))
        for r in e.get("refs", []):
            if r.get("read") in RANK:
                register_read[r.get("work")] = max(
                    register_read.get(r.get("work"), 0), RANK[r["read"]]
                )
    errs += check_gaps(root, keys, funcs, gaps, first)
    for fname, work, read in spec_citations(root):
        if work not in works:
            errs.append(f"spec/{fname}: work {work!r} is not in works.toml")
        elif RANK.get(read, 0) > register_read.get(work, 0):
            errs.append(f"spec/{fname}: read {read} for {work} is more than the register says")
    for rel, text in generate(root).items():
        p = root / rel
        if not p.exists() or p.read_text() != text:
            errs.append(
                f"{rel}: differs from what `python3 -I tools/bibliography.py --write` gives; run it"
            )
    return errs


def ref_lines(funcs: dict, works: dict, key: str, gaps: dict) -> list | None:
    """Lines of the `# References` part of a function."""
    entry, ekey = resolve(funcs, key)
    if entry is None:
        return None
    lines = []
    kind = entry.get("kind")
    if kind == "same-as":
        lines.append(
            f"Same method as `{entry['of']}`; see its section for the method and the sources."
        )
        return lines
    lines.append(f"Kind: {kind}. Method: `{entry.get('method', '')}`.")
    for r in entry.get("refs", []):
        w = works.get(r["work"], {})
        who = ", ".join(w.get("authors", []))
        loc = r.get("locator", "missing")
        lines.append(
            f"- {who} ({w.get('year', '')}), {w.get('title', '')}; role: {r.get('role')}; "
            f"locator: {loc}; {WORDS.get(r.get('read'), '')}."
        )
    if entry.get("refs"):
        lines.append("")
    if key in gaps or ekey in gaps:
        lines.append(f"Source status: not complete yet ({gaps.get(key, gaps.get(ekey, ''))}).")
    else:
        lines.append("Source status: complete.")
    return lines


def rewrite_doc(lines: list, idx: int, body: list) -> None:
    """Put the `# References` part into the doc comment above line idx, if there is one."""
    indent = lines[idx][: len(lines[idx]) - len(lines[idx].lstrip())]
    j = idx
    while j > 0 and lines[j - 1].strip().startswith("#["):
        j -= 1
    k = j
    while k > 0 and lines[k - 1].strip().startswith("///"):
        k -= 1
    if k == j:
        return
    block = lines[k:j]
    for n, b in enumerate(block):
        if b.strip() == "/// # References":
            block = block[:n]
            break
    while block and block[-1].strip() == "///":
        block.pop()
    new = [f"{indent}///", f"{indent}/// # References", f"{indent}///"]
    new += [f"{indent}/// {t}" if t else f"{indent}///" for t in body]
    lines[k:j] = block + new


def rewrite_rust(root: Path, ctx: tuple, keys: dict) -> dict:
    """Rewrite the References part of each function; ctx is (works, funcs, gaps)."""
    works, funcs, gaps = ctx
    out = {}
    by_file = {}
    for key, item in keys.items():
        by_file.setdefault(item[3], []).append((item[4], key))
    for path, items in by_file.items():
        lines = path.read_text().splitlines()
        for idx, key in sorted(items, reverse=True):
            body = ref_lines(funcs, works, key, gaps)
            if body is not None:
                rewrite_doc(lines, idx, body)
        out[str(path.relative_to(root))] = "\n".join(lines) + "\n"
    return out


def bibtex(k: str, w: dict) -> str:
    """BibTeX record of a work."""
    kind = {"paper": "article", "book": "book"}.get(w["kind"], "misc")
    f = [
        f"  author = {{{' and '.join(w['authors'])}}}",
        f"  title = {{{w['title']}}}",
        f"  year = {{{w['year']}}}",
    ]
    for src, dst in (
        ("container", "journal"),
        ("volume", "volume"),
        ("issue", "number"),
        ("pages", "pages"),
        ("publisher", "publisher"),
        ("edition", "edition"),
        ("doi", "doi"),
        ("url", "url"),
    ):
        if src in w:
            f.append(f"  {dst} = {{{w[src]}}}")
    return f"@{kind}{{{k},\n" + ",\n".join(f) + "\n}\n"


def counts(keys: dict, funcs: dict, root: Path) -> tuple[int, int]:
    """Count the public functions and the complete ones."""
    done = sum(1 for k in keys if is_complete(root, funcs, k))
    return len(keys), done


def generate(root: Path) -> dict:
    """Text of each generated file, by path."""
    works, funcs, gaps, _ = load(root)
    keys = keys_of(scan(root))
    out = {}
    out["docs/bibliography/works.bib"] = "\n".join(starmap(bibtex, sorted(works.items())))
    total, done = counts(keys, funcs, root)
    md = [
        "# Bibliography",
        "",
        (
            f"{done} of {total} public functions have a complete source entry. The others are in "
            "`docs/missing-citations.txt`."
        ),
        "",
    ]
    for k, w in sorted(works.items()):
        md += [
            f"## {k}",
            "",
            f"{', '.join(w['authors'])} ({w['year']}), {w['title']}"
            + (f", {w['container']}" if "container" in w else "")
            + (f" {w['volume']}" if "volume" in w else "")
            + (f", {w['pages']}" if "pages" in w else "")
            + ".",
            "",
        ]
        if "doi" in w:
            md += [f"DOI: {w['doi']}", ""]
        md += [f"Publication data checked: {w['checked']}.", ""]
        users = [
            (fk, r)
            for fk, e in sorted(funcs.items())
            for r in e.get("refs", [])
            if r.get("work") == k
        ]
        if users:
            md.append("Functions that use it:")
            md += [f"- `{fk}`: {r.get('role')}, {WORDS.get(r.get('read'))}" for fk, r in users]
        else:
            md.append("No function uses it yet.")
        md.append("")
    out["docs/pages/bibliography.md"] = "\n".join(md)
    if (root / "src").exists():
        out.update(rewrite_rust(root, (works, funcs, gaps), keys))
    page = root / "docs/pages/functions.md"
    if page.exists():
        out["docs/pages/functions.md"] = rewrite_page(page.read_text(), keys, funcs, root)
    readme = root / "README.md"
    if readme.exists():
        line = (
            f"**Sources and methods:** {done} of {total} public functions have a complete "
            "source entry and "
            "method section; see [the bibliography](docs/pages/bibliography.md)."
        )
        text = readme.read_text()
        if "**Sources and methods:**" in text:
            text = re.sub(
                r"^\*\*Sources and methods:\*\*.*$", lambda _: line, text, flags=re.MULTILINE
            )
        out["README.md"] = text
    return out


def rewrite_page(text: str, keys: dict, funcs: dict, root: Path) -> str:
    """Put a Sources line in each function section of functions.md."""
    lines = text.split("\n")
    names = {}
    for key in sorted(keys, reverse=True):
        names[key.split("::")[-1] if "::" in key and not key[0].isupper() else key] = key
    out, i = [], 0
    while i < len(lines):
        m = re.match(r"### (\S+)$", lines[i])
        if not m or (m.group(1) not in keys and m.group(1) not in names):
            out.append(lines[i])
            i += 1
            continue
        key = m.group(1) if m.group(1) in keys else names[m.group(1)]
        j = i + 1
        while j < len(lines) and not lines[j].startswith("#"):
            j += 1
        sec = [x for x in lines[i:j] if not x.startswith("**Sources:**")]
        while sec and sec[-1] == "":
            sec.pop()
        entry, _ = resolve(funcs, key)
        if entry is None:
            note = "no entry yet (next part of the register)"
        else:
            kind = entry.get("kind")
            note = (
                f"{kind}; method `{entry.get('method', '')}`"
                if kind != "same-as"
                else f"same as `{entry['of']}`"
            )
            note += "; complete" if is_complete(root, funcs, key) else "; not complete yet"
        sec += ["", f"**Sources:** {note}.", ""]
        out += sec
        i = j
    return "\n".join(out)


def main(argv: list | None = None) -> int:
    """Command line entry."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--root", default=str(Path(__file__).resolve().parent.parent))
    a = ap.parse_args(argv)
    root = Path(a.root)
    if a.write:
        for rel, text in generate(root).items():
            p = root / rel
            p.parent.mkdir(parents=True, exist_ok=True)
            if not p.exists() or p.read_text() != text:
                p.write_text(text)
        print("bibliography: written")
    if a.check or not a.write:
        errs = check(root)
        for e in errs:
            print(f"bibliography: {e}", file=sys.stderr)
        if errs:
            return 1
        print("bibliography: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
