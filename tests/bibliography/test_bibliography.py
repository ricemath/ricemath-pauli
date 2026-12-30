"""Tests of tools/bibliography.py on a small sample repository (under 1 second)."""

import importlib.util
import tempfile
import unittest
from pathlib import Path

_SPEC = importlib.util.spec_from_file_location(
    "bibliography_tool", Path(__file__).resolve().parents[2] / "tools/bibliography.py"
)
assert _SPEC is not None
assert _SPEC.loader is not None
B = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(B)

SRC = "/// Doc.\npub fn alpha() {}\n\n/// Doc.\npub fn beta() {}\n"
WORKS = (
    '[paper2000]\nkind = "paper"\nauthors = ["A, B."]\ntitle = "T"\nyear = 2000\nchecked = "no"\n'
)
FUNCS = """["alpha"]
kind = "definition"
method = "docs/methods/m.md#alpha"

["beta"]
kind = "algorithm"
method = "docs/methods/m.md#beta"
refs = [{ work = "paper2000", locator = "missing", read = "none", role = "algorithm" }]
"""
METHODS = "## alpha\n\ntext\n\n## beta\n\ntext\n"


def build(root: Path, **given: str) -> None:
    """Write a sample repository under root and generate its files."""
    src = given.get("src", SRC)
    funcs = given.get("funcs", FUNCS)
    gaps = given.get("gaps", "beta\tno locator\n")
    first = given.get("first", "beta\tno locator\n")
    works = given.get("works", WORKS)
    files = {
        "src/m.rs": src,
        "docs/bibliography/works.toml": works,
        "docs/bibliography/functions.toml": funcs,
        "docs/missing-citations.txt": gaps,
        "docs/bibliography/first-gaps.txt": first,
        "docs/methods/m.md": METHODS,
    }
    for rel, text in files.items():
        p = root / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text)
    B.main(["--root", str(root), "--write"])


class Sample(unittest.TestCase):
    """Each failure of the check on a small sample."""

    def errors(self, **kw: str) -> list:
        """Errors of a sample built with the given files."""
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            build(root, **kw)
            return B.check(root)

    def test_sample_is_green(self) -> None:
        """Case: sample is green."""
        assert not self.errors()

    def test_new_function_without_entry_fails_and_names_it(self) -> None:
        """Case: new function without entry fails and names it."""
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            build(root)
            (root / "src/m.rs").write_text(SRC + "pub fn gamma() {}\n")
            errs = B.check(root)
            assert any(e.startswith("gamma:") for e in errs), errs
            assert B.main(["--root", str(root), "--check"]) == 1

    def test_incomplete_function_must_be_in_gap_list(self) -> None:
        """Case: incomplete function must be in gap list."""
        errs = self.errors(gaps="", first="")
        assert any(e.startswith("beta:") and "missing-citations" in e for e in errs), errs

    def test_gap_name_not_in_first_gaps_fails(self) -> None:
        """Case: gap name not in first gaps fails."""
        errs = self.errors(first="")
        assert any("first-gaps" in e and e.startswith("beta") for e in errs), errs

    def test_complete_function_in_gap_list_fails(self) -> None:
        """Case: complete function in gap list fails."""
        errs = self.errors(gaps="alpha\tx\nbeta\tx\n", first="alpha\tx\nbeta\tx\n")
        assert any(e.startswith("alpha: complete") for e in errs), errs

    def test_name_not_in_src_fails(self) -> None:
        """Case: name not in src fails."""
        errs = self.errors(
            funcs=FUNCS + '\n["ghost"]\nkind = "definition"\nmethod = "docs/methods/m.md#alpha"\n'
        )
        assert any("ghost" in e and "no such public function" in e for e in errs), errs

    def test_ref_to_unknown_work_fails(self) -> None:
        """Case: ref to unknown work fails."""
        errs = self.errors(funcs=FUNCS.replace("paper2000", "nobody1999"))
        assert any("nobody1999" in e for e in errs), errs

    def test_via_without_via_key_and_missing_locator_fail(self) -> None:
        """Case: via without via key and missing locator fail."""
        bad = FUNCS.replace('locator = "missing", read = "none"', 'locator = "", read = "via"')
        errs = self.errors(funcs=bad)
        assert any("read is via" in e for e in errs), errs
        assert any("write a locator" in e for e in errs), errs

    def test_missing_heading_fails(self) -> None:
        """Case: missing heading fails."""
        errs = self.errors(funcs=FUNCS.replace("#alpha", "#nothing-here"))
        assert any("heading" in e and "alpha" in e for e in errs), errs

    def test_edited_generated_file_fails(self) -> None:
        """Case: edited generated doc comment fails."""
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            build(root)
            rs = root / "src/m.rs"
            rs.write_text(rs.read_text().replace("# References", "# Changed"))
            errs = B.check(root)
            assert any("src/m.rs" in e and "--write" in e for e in errs), errs

    def test_check_writes_files_that_are_not_in_git(self) -> None:
        """Case: check writes bibliography.md and works.bib and does not compare them."""
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            build(root)
            page = root / "docs/pages/bibliography.md"
            page.write_text("changed\n")
            errs = B.check(root)
            assert not any("bibliography.md" in e for e in errs), errs
            assert page.read_text().startswith("# Bibliography")
            assert (root / "docs/bibliography/works.bib").is_file()

    def test_spec_read_may_not_exceed_register(self) -> None:
        """Case: spec read may not exceed register."""
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            build(root)
            (root / "spec").mkdir()
            (root / "spec/s.yaml").write_text(
                "citations:\n  - work: paper2000\n    locator: x\n    read: direct\n"
            )
            errs = B.check(root)
            assert any("more than the register" in e for e in errs), errs

    def test_wildcard_and_same_as(self) -> None:
        """Case: wildcard and same as."""
        funcs = FUNCS + '\n["gamma"]\nkind = "same-as"\nof = "alpha"\n'
        errs = self.errors(src=SRC + "pub fn gamma() {}\n", funcs=funcs)
        assert not errs


class Repository(unittest.TestCase):
    """The register of this repository."""

    def test_repository_register_is_green(self) -> None:
        """Case: repository register is green."""
        assert not B.check(Path(__file__).resolve().parents[2])


if __name__ == "__main__":
    unittest.TextTestRunner().run(
        unittest.TestSuite(
            unittest.defaultTestLoader.loadTestsFromTestCase(c) for c in (Sample, Repository)
        )
    )
