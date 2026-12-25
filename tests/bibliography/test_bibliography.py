"""Tests of tools/bibliography.py on a small sample repository (standard library, under 1 second)."""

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


def build(
    root, src=SRC, funcs=FUNCS, gaps="beta\tno locator\n", first="beta\tno locator\n", works=WORKS
) -> None:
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
    def errors(self, **kw):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            build(root, **kw)
            return B.check(root)

    def test_sample_is_green(self) -> None:
        assert self.errors() == []

    def test_new_function_without_entry_fails_and_names_it(self) -> None:
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            build(root)
            (root / "src/m.rs").write_text(SRC + "pub fn gamma() {}\n")
            errs = B.check(root)
            assert any(e.startswith("gamma:") for e in errs), errs
            assert B.main(["--root", str(root), "--check"]) == 1

    def test_incomplete_function_must_be_in_gap_list(self) -> None:
        errs = self.errors(gaps="", first="")
        assert any(e.startswith("beta:") and "missing-citations" in e for e in errs), errs

    def test_gap_name_not_in_first_gaps_fails(self) -> None:
        errs = self.errors(first="")
        assert any("first-gaps" in e and e.startswith("beta") for e in errs), errs

    def test_complete_function_in_gap_list_fails(self) -> None:
        errs = self.errors(gaps="alpha\tx\nbeta\tx\n", first="alpha\tx\nbeta\tx\n")
        assert any(e.startswith("alpha: complete") for e in errs), errs

    def test_name_not_in_src_fails(self) -> None:
        errs = self.errors(
            funcs=FUNCS + '\n["ghost"]\nkind = "definition"\nmethod = "docs/methods/m.md#alpha"\n'
        )
        assert any("ghost" in e and "no such public function" in e for e in errs), errs

    def test_ref_to_unknown_work_fails(self) -> None:
        errs = self.errors(funcs=FUNCS.replace("paper2000", "nobody1999"))
        assert any("nobody1999" in e for e in errs), errs

    def test_via_without_via_key_and_missing_locator_fail(self) -> None:
        bad = FUNCS.replace('locator = "missing", read = "none"', 'locator = "", read = "via"')
        errs = self.errors(funcs=bad)
        assert any("read is via" in e for e in errs), errs
        assert any("write a locator" in e for e in errs), errs

    def test_missing_heading_fails(self) -> None:
        errs = self.errors(funcs=FUNCS.replace("#alpha", "#nothing-here"))
        assert any("heading" in e and "alpha" in e for e in errs), errs

    def test_edited_generated_file_fails(self) -> None:
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            build(root)
            (root / "docs/pages/bibliography.md").write_text("changed\n")
            errs = B.check(root)
            assert any("bibliography.md" in e and "--write" in e for e in errs), errs

    def test_spec_read_may_not_exceed_register(self) -> None:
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
        funcs = FUNCS + '\n["gamma"]\nkind = "same-as"\nof = "alpha"\n'
        errs = self.errors(src=SRC + "pub fn gamma() {}\n", funcs=funcs)
        assert errs == []


class Repository(unittest.TestCase):
    def test_repository_register_is_green(self) -> None:
        assert B.check(Path(__file__).resolve().parents[2]) == []


if __name__ == "__main__":
    unittest.TextTestRunner().run(
        unittest.TestSuite(
            unittest.defaultTestLoader.loadTestsFromTestCase(c) for c in (Sample, Repository)
        )
    )
