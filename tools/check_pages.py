"""Check the user pages: docs/pages/functions.md and each page with the user-page line.

Standard library only. Run `python3 -I tools/check_pages.py`; add `--self-test` to test the checks.
"""
import glob
import re
import sys

MARK = "<!-- user-page -->"
BASE = "https://github.com/ricemath/ricemath-pauli/blob/main/"
UC = BASE + "docs/pages/under-construction.md#"
LANGS = [
    ("Rust", BASE + "README.md"), ("Go", BASE + "go/README.md"),
    ("Python", BASE + "python/README.md"),
    ("JavaScript and TypeScript", BASE + "wasm/js/README.md"),
    ("C", BASE + "docs/c-api.md"), ("R (under construction)", UC + "r"),
    ("Perl", BASE + "docs/perl.md"), ("Java (under construction)", UC + "java"),
    ("Ada (under construction)", UC + "ada"), ("Kotlin (under construction)", UC + "kotlin"),
    ("Fortran (under construction)", UC + "fortran"),
    ("MATLAB and Octave", BASE + "docs/matlab.md"),
    ("C# and .NET (under construction)", UC + "csharp"), ("Excel", BASE + "docs/excel.md"),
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
SKIP_RELEASE = ("functions.md", "under-construction.md")


def read(path):
    with open(path, encoding="utf-8") as handle:
        return handle.read()


def norm(name):
    return re.sub(r"[^a-z0-9]", "", name.lower())


def root_functions(lib):
    """Lower-case names that `pub use` puts at the crate root."""
    names = []
    for stmt in re.findall(r"^pub use ([^;]+);", lib, re.MULTILINE):
        inner = re.search(r"\{(.*)\}", stmt, re.DOTALL)
        items = inner.group(1).split(",") if inner else [stmt.split("::")[-1]]
        names += [i.strip() for i in items if re.fullmatch(r"[a-z][a-z0-9_]*", i.strip())]
    return names


def sections(text):
    """Map the normalised `###` header to its 'In plain words' paragraph (or None)."""
    out = {}
    for part in re.split(r"^### ", text, flags=re.MULTILINE)[1:]:
        lines = part.split("\n")
        para = None
        for i, line in enumerate(lines):
            if line.startswith("**In plain words:**"):
                buf = [line[len("**In plain words:**"):].strip()]
                for nxt in lines[i + 1:]:
                    if not nxt.strip():
                        break
                    buf.append(nxt.strip())
                para = " ".join(b for b in buf if b)
                break
        out[norm(lines[0])] = para
    return out


def check_master(text, funcs):
    secs = sections(text)
    faults = []
    for f in funcs:
        if norm(f) not in secs:
            faults.append(f"no ### header for function {f}")
        elif not secs[norm(f)]:
            faults.append(f"no 'In plain words' paragraph for function {f}")
    return faults


def check_page(name, text, master, funcs):
    faults = []
    if LANGUAGES_LINE not in text.split("\n"):
        faults.append("Languages line is missing or not exact")
    if FOOTER not in text:
        faults.append("footer text is missing or not exact")
    base = name.rsplit("/", 1)[-1]
    if base not in SKIP_RELEASE and "\n## Release notes" not in "\n" + text:
        faults.append("## Release notes is missing")
    main_text = text.split("\n## Technical notes")[0]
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


def run():
    funcs = root_functions(read("src/lib.rs"))
    master_text = read("docs/pages/functions.md")
    faults = [("docs/pages/functions.md", m) for m in check_master(master_text, funcs)]
    master = sections(master_text)
    paths = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md"]
    paths += sorted(glob.glob("docs/*.md") + glob.glob("docs/pages/*.md"))
    for path in dict.fromkeys(paths):
        try:
            text = read(path)
        except FileNotFoundError:
            continue
        if MARK in text.split("\n"):
            faults += [(path, m) for m in check_page(path, text, master, funcs)]
    for path, msg in faults:
        print(f"{path}: {msg}")
    return 1 if faults else 0


def self_test():
    lib = "pub use a::{b, Big, c_d};\npub use e::f;\npub use error::Error;\n"
    assert root_functions(lib) == ["b", "c_d", "f"]
    para = "**In plain words:** Does a thing.\n\n"
    sec = lambda n, p=para: f"### {n}\n\n{p}**Inputs:** none.\n\n"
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
    print("check_pages self-test: ok")
    return 0


if __name__ == "__main__":
    sys.exit(self_test() if "--self-test" in sys.argv else run())
