"""Tests of tools/bibliography.py: each failure of --check on a small sample tree."""

import importlib.util
import pathlib
import tempfile
import unittest

TOOL = pathlib.Path(__file__).resolve().parents[2] / "tools" / "bibliography.py"
SPEC = importlib.util.spec_from_file_location("bibliography", TOOL)
assert SPEC is not None
assert SPEC.loader is not None
BIB = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(BIB)

SRC = """/// Doc.
pub fn alpha(x: u32) -> u32 {
    x
}

/// Doc.
pub fn beta(x: u32) -> u32 {
    x
}
"""
WORKS = (
    '[smith1990]\nkind = "book"\nauthors = ["Smith, A."]\ntitle = "A Book"\n'
    'year = 1990\nchecked = "no"\n'
)
FUNCS = (
    '["alpha"]\nkind = "definition"\nmethod = "docs/methods/m.md#alpha"\n\n'
    '["beta"]\nkind = "published"\nmethod = "docs/methods/m.md#beta"\n'
    'refs = [{ work = "smith1990", locator = "missing", read = "none", role = "formula" }]\n'
)
METHODS = "# Methods\n\n## alpha\n\nDefinition of alpha.\n\n## beta\n\nSteps of beta.\n"


class Sample(unittest.TestCase):
    """Build a sample tree, write the generated files, then break one thing."""

    def setUp(self) -> None:
        """Make the sample tree with its generated files."""
        self.tmp = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.tmp.name)
        self.put("src/m.rs", SRC)
        self.put("docs/bibliography/works.toml", WORKS)
        self.put("docs/bibliography/functions.toml", FUNCS)
        self.put("docs/bibliography/modules.txt", "m\n")
        self.put("docs/methods/m.md", METHODS)
        self.put("docs/missing-citations.txt", "beta\tnot read\n")
        self.put("docs/bibliography/first-gaps.txt", "beta\n")
        self.rewrite()

    def tearDown(self) -> None:
        """Remove the sample tree."""
        self.tmp.cleanup()

    def put(self, rel: str, text: str) -> None:
        """Write one file of the sample tree."""
        path = self.root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")

    def rewrite(self) -> None:
        """Write the generated files, as --write does."""
        for rel, text in BIB.outputs(self.root).items():
            self.put(rel, text)

    def faults(self) -> str:
        """Return the faults of the check as one text."""
        return "\n".join(BIB.check(self.root))

    def test_clean_sample_passes(self) -> None:
        """Pass a true register."""
        assert BIB.check(self.root) == []

    def test_new_public_function_without_entry_fails_and_names_it(self) -> None:
        """Name a new public function that has no entry."""
        self.put("src/m.rs", SRC + "\n/// Doc.\npub fn gamma() {}\n")
        assert "gamma" in self.faults()

    def test_incomplete_function_missing_from_gap_list_fails(self) -> None:
        """Fail an incomplete function that is not in the gap list."""
        self.put("docs/missing-citations.txt", "")
        assert "beta: not complete" in self.faults()

    def test_gap_name_not_in_first_gaps_fails(self) -> None:
        """Fail a gap name that first-gaps.txt lacks."""
        self.put("docs/bibliography/first-gaps.txt", "other\n")
        assert "first-gaps.txt lacks" in self.faults()

    def test_complete_function_in_gap_list_fails(self) -> None:
        """Fail a complete function in the gap list."""
        self.put("docs/missing-citations.txt", "beta\tnot read\nalpha\tx\n")
        self.put("docs/bibliography/first-gaps.txt", "beta\nalpha\n")
        assert "alpha: is complete" in self.faults()

    def test_entry_for_name_not_in_src_fails(self) -> None:
        """Fail an entry for a name that src/ lacks."""
        extra = '\n["ghost"]\nkind = "definition"\nmethod = "docs/methods/m.md#alpha"\n'
        self.put("docs/bibliography/functions.toml", FUNCS + extra)
        assert "ghost: not a public function" in self.faults()

    def test_ref_to_unknown_work_fails(self) -> None:
        """Fail a ref to a work that works.toml lacks."""
        self.put("docs/bibliography/functions.toml", FUNCS.replace("smith1990", "nobody2000"))
        assert "nobody2000" in self.faults()

    def test_missing_heading_fails(self) -> None:
        """Fail a method heading that the file lacks."""
        self.put("docs/methods/m.md", "# Methods\n\n## alpha\n\nDefinition.\n")
        assert "heading of method docs/methods/m.md#beta is missing" in self.faults()

    def test_ref_locator_rules(self) -> None:
        """Fail via without via key and direct without locator; pass a direct ref with one."""
        miss = 'locator = "missing", read = "none"'
        cases = [
            ('locator = "p. 1", read = "via"', "needs `via`"),
            ('locator = "missing", read = "direct"', "needs a locator"),
            ('locator = "p. 1", read = "direct"', "beta: is complete"),
        ]
        for new, expect in cases:
            self.put("docs/bibliography/functions.toml", FUNCS.replace(miss, new))
            assert expect in self.faults()

    def test_stale_written_file_fails(self) -> None:
        """Fail a written file that differs from what --write gives."""
        self.put("src/m.rs", SRC)
        assert "src/m.rs: differs" in self.faults()

    def test_files_not_in_git_are_not_compared(self) -> None:
        """Pass when works.bib and bibliography.md differ: --check writes them."""
        self.put("docs/pages/bibliography.md", "old\n")
        self.put("docs/bibliography/works.bib", "old\n")
        assert self.faults() == ""

    def test_readme_is_not_touched(self) -> None:
        """Make no README.md output."""
        self.put("README.md", "# R\n")
        assert "README.md" not in BIB.outputs(self.root)

    def test_last_sources_line_goes_to_the_bibliography_page(self) -> None:
        """Write no Sources line after the end of functions.md; put it in bibliography.md."""
        self.put("docs/pages/functions.md", "# F\n\n### alpha\n\nText.\n\n---\nfooter\n")
        out = BIB.outputs(self.root)
        assert out["docs/pages/functions.md"] == "# F\n\n### alpha\n\nText.\n\n---\nfooter\n"
        tail = "**Sources of `alpha`:** Status: complete.\n"
        assert out["docs/pages/bibliography.md"].endswith(tail)

    def test_spec_read_above_register_fails(self) -> None:
        """Fail a spec read state that is above the register."""
        spec = 'citations:\n  - source: "Smith"\n    work: smith1990\n    read: direct\n'
        self.put("spec/m.yaml", spec)
        assert "more than the register says" in self.faults()

    def test_spec_work_unknown_fails(self) -> None:
        """Fail a spec citation that names an unknown work."""
        self.put("spec/m.yaml", 'citations:\n  - source: "X"\n    work: zz\n    read: none\n')
        assert "works.toml lacks" in self.faults()

    def test_rustdoc_references_are_written_once(self) -> None:
        """Write the References part once, also on a second --write."""
        path = self.root / "src/m.rs"
        assert path.read_text(encoding="utf-8").count("/// # References") == 2
        self.rewrite()
        assert path.read_text(encoding="utf-8").count("/// # References") == 2


if __name__ == "__main__":
    unittest.TextTestRunner().run(unittest.defaultTestLoader.loadTestsFromTestCase(Sample))
