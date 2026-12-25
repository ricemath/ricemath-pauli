"""Check the user pages: docs/pages/functions.md and each page with the user-page line.

Standard library only. Run `python3 -I tools/check_pages.py`; add `--self-test` to test the checks.
"""
import re
import sys
from pathlib import Path

MARK = "<!-- user-page -->"
BASE = "https://github.com/ricemath/ricemath-pauli/blob/main/"
UC = BASE + "docs/pages/under-construction.md#"
LANGS = [
    ("Rust", BASE + "README.md"), ("Go", BASE + "go/README.md"),
    ("Python", BASE + "python/README.md"),
    ("JavaScript and TypeScript", BASE + "wasm/js/README.md"),
    ("C", BASE + "docs/c-api.md"), ("R", BASE + "r/README.md"),
    ("Perl", BASE + "docs/perl.md"), ("Java", BASE + "java/README.md"),
    ("Ada (under construction)", UC + "ada"), ("Kotlin (under construction)", UC + "kotlin"),
    ("Fortran", BASE + "fortran/README.md"), ("COBOL", BASE + "cobol/README.md"),
    ("MATLAB and Octave", BASE + "docs/matlab.md"),
    ("C# and .NET", BASE + "csharp/README.md"), ("Excel", BASE + "docs/excel.md"),
    ("PHP (under construction)", UC + "php"), ("Swift (under construction)", UC + "swift"),
    ("Visual Basic (under construction)", UC + "vb"),
]
LANGUAGES_LINE = "**Languages:** " + " | ".join(f"[{n}]({u})" for n, u in LANGS)
FOOTER = (
    "---\n**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\nCopyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({BASE}LICENSE-MIT) or the [Apache Licence 2.0]({BASE}LICENSE-APACHE), "
    "at your option.\n\n" + MARK
)
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap"]
STATE_FUNCS = ["zero_state", "measure_z", "measure_pauli", "expectation", "reset_z", "states_equal"]
STATE_PAGES = ("python/README.md", "cobol/README.md")
SKIP_RELEASE = ("functions.md", "under-construction.md")


def read(path: str) -> str:
    """Return the text of a file."""
    return Path(path).read_text(encoding="utf-8")


def norm(name: str) -> str:
    """Return a name without case and without punctuation."""
    return re.sub(r"[^a-z0-9]", "", name.lower())


def root_functions(lib: str) -> list:
    """Lower-case names that `pub use` puts at the crate root."""
    names = []
    for stmt in re.findall(r"^pub use ([^;]+);", lib, re.MULTILINE):
        inner = re.search(r"\{(.*)\}", stmt, re.DOTALL)
        items = inner.group(1).split(",") if inner else [stmt.split("::")[-1]]
        names += [i.strip() for i in items if re.fullmatch(r"[a-z][a-z0-9_]*", i.strip())]
    return names


def sections(text: str) -> dict:
    """Map the normalised `###` header to its 'In plain words' paragraph (or None)."""
    out = {}
    tag = "**In plain words:**"
    for part in re.split(r"^### ", text, flags=re.MULTILINE)[1:]:
        lines = part.split("\n")
        out[norm(lines[0])] = next((x[len(tag):].strip() for x in lines if x.startswith(tag)), None)
    return out


def check_master(text: str, funcs: list) -> list:
    """Return the faults of the master page."""
    secs = sections(text)
    faults = []
    for f in funcs:
        if norm(f) not in secs:
            faults.append(f"no ### header for function {f}")
        elif not secs[norm(f)]:
            faults.append(f"no 'In plain words' paragraph for function {f}")
    return faults


def check_page(name: str, text: str, master: dict, funcs: list) -> list:
    """Return the faults of one user page."""
    faults = []
    if LANGUAGES_LINE not in text.split("\n"):
        faults.append("Languages line is missing or not exact")
    if FOOTER not in text:
        faults.append("footer text is missing or not exact")
    base = name.rsplit("/", 1)[-1]
    if base not in SKIP_RELEASE and "\n## Release notes" not in "\n" + text:
        faults.append("## Release notes is missing")
    main_text = text.partition("\n## Technical notes")[0]
    faults += [f"banned text: {b}" for b in BANNED if b in main_text]
    if base == "under-construction.md":
        return faults
    secs = sections(text)
    for key, para in secs.items():
        want = master.get(key) or master.get(key.removeprefix("new"))
        if want and para != want:
            faults.append(f"plain words differ for {key}")
    left = set()
    for m in re.finditer(r"^Not in this language:(.*)$", text, re.MULTILINE):
        left |= {norm(x) for x in m.group(1).split(",")}
    for f in funcs:
        k = norm(f)
        if k not in secs and "new" + k not in secs and k not in left:
            faults.append(f"function {f} is neither documented nor listed as not in this language")
    return faults


def run() -> int:
    """Check all pages; return the exit code."""
    funcs = root_functions(read("src/lib.rs"))
    master_text = read("docs/pages/functions.md")
    faults = [
        ("docs/pages/functions.md", m)
        for m in check_master(master_text, funcs + STATE_FUNCS)
    ]
    master = sections(master_text)
    paths = [
        "README.md", "python/README.md", "wasm/js/README.md", "go/README.md",
        "fortran/README.md", "cobol/README.md", "r/README.md",
    ]
    paths += sorted(str(p) for p in [*Path("docs").glob("*.md"), *Path("docs/pages").glob("*.md")])
    for path in dict.fromkeys(paths):
        try:
            text = read(path)
        except FileNotFoundError:
            continue
        if MARK in text.split("\n"):
            need = funcs + STATE_FUNCS if path in STATE_PAGES else funcs
            faults += [(path, m) for m in check_page(path, text, master, need)]
    for path, msg in faults:
        print(f"{path}: {msg}")
    return 1 if faults else 0


def sec(name: str, para: str = "**In plain words:** Does a thing.\n\n") -> str:
    """Return a test section."""
    return f"### {name}\n\n{para}**Inputs:** none.\n\n"


def self_test() -> int:
    """Test each check with a good page and with bad pages."""
    lib = "pub use a::{b, Big, c_d};\npub use e::f;\npub use error::Error;\n"
    assert root_functions(lib) == ["b", "c_d", "f"]
    funcs = ["b", "c_d"]
    master_text = sec("b") + sec("c_d")
    assert check_master(master_text, funcs) == []
    assert check_master(sec("b"), funcs)
    assert check_master(sec("b") + sec("c_d", "**Result:** x\n\n"), funcs)
    master = sections(master_text)
    page = f"{LANGUAGES_LINE}\n\n{sec('b')}{sec('CD')}## Release notes\n\nx\n\n{FOOTER}\n"
    assert check_page("x.md", page, master, funcs) == []
    assert check_page("x.md", page.replace("### b", "### NewB"), master, funcs) == []
    bad = [
        page.replace("### b\n", "### zz\n"),
        page.replace("Does a thing", "Does other", 1),
        page.replace(FOOTER, ""),
        page.replace(LANGUAGES_LINE, "**Languages:** none"),
        page.replace("## Release notes", "## Notes"),
        page.replace("x\n\n---", "a fixture\n\n---", 1),
    ]
    for case in bad:
        assert check_page("x.md", case, master, funcs), case
    ok = page.replace("### b\n", "### zz\n") + "Not in this language: b\n"
    assert check_page("x.md", ok, master, funcs) == []
    tech = page.replace(FOOTER, "## Technical notes\n\nfixture text\n\n" + FOOTER)
    assert check_page("x.md", tech, master, funcs) == []
    state = ["zero_state", "measure_z"]
    spage = f"{LANGUAGES_LINE}\n\n{sec('zero_state')}## Release notes\n\nx\n\n{FOOTER}\n"
    smaster = sections(sec("zero_state") + sec("measure_z"))
    assert check_page("x.md", spage, smaster, state)
    assert not check_page("x.md", spage + "Not in this language: `measure_z`.\n", smaster, state)
    assert check_page("x.md", spage + "Not in this language: `other`.\n", smaster, state)
    print("check_pages self-test: ok")
    return 0


if __name__ == "__main__":
    sys.exit(self_test() if "--self-test" in sys.argv else run())
