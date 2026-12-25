"""Tests of tools/bibliography.py: each failure of --check on a small sample tree."""

import importlib.util
import pathlib
import tempfile
import unittest

TOOL = pathlib.Path(__file__).resolve().parents[2] / "tools" / "bibliography.py"
SPEC = importlib.util.spec_from_file_location("bibliography", TOOL)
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
WORKS = '[smith1990]\nkind = "book"\nauthors = ["Smith, A."]\ntitle = "A Book"\nyear = 1990\nchecked = "no"\n'
FUNCS = (
    '["alpha"]\nkind = "definition"\nmethod = "docs/methods/m.md#alpha"\n\n'
    '["beta"]\nkind = "published"\nmethod = "docs/methods/m.md#beta"\n'
    'refs = [{ work = "smith1990", locator = "missing", read = "none", role = "formula" }]\n'
)
METHODS = "# Methods\n\n## alpha\n\nDefinition of alpha.\n\n## beta\n\nSteps of beta.\n"


class Sample(unittest.TestCase):
    """Build a sample tree, write the generated files, then break one thing."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.tmp.name)
        self.put("src/m.rs", SRC)
        self.put("docs/bibliography/works.toml", WORKS)
        self.put("docs/bibliography/functions.toml", FUNCS)
        self.put("docs/bibliography/modules.txt", "m\n")
        self.put("docs/methods/m.md", METHODS)
        self.put("docs/missing-citations.txt", "beta\tnot read\n")
        self.put("docs/bibliography/first-gaps.txt", "beta\n")
        for rel, text in BIB.outputs(self.root).items():
            self.put(rel, text)

    def tearDown(self):
        self.tmp.cleanup()

    def put(self, rel, text):
        path = self.root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")

    def rewrite(self):
        for rel, text in BIB.outputs(self.root).items():
            self.put(rel, text)

    def faults(self):
        return "\n".join(BIB.check(self.root))

    def test_clean_sample_passes(self):
        self.assertEqual(BIB.check(self.root), [])

    def test_new_public_function_without_entry_fails_and_names_it(self):
        self.put("src/m.rs", SRC + "\n/// Doc.\npub fn gamma() {}\n")
        self.assertIn("gamma", self.faults())

    def test_incomplete_function_missing_from_gap_list_fails(self):
        self.put("docs/missing-citations.txt", "")
        self.assertIn("beta: not complete", self.faults())

    def test_gap_name_not_in_first_gaps_fails(self):
        self.put("docs/bibliography/first-gaps.txt", "other\n")
        self.assertIn("first-gaps.txt lacks", self.faults())

    def test_complete_function_in_gap_list_fails(self):
        self.put("docs/missing-citations.txt", "beta\tnot read\nalpha\tx\n")
        self.put("docs/bibliography/first-gaps.txt", "beta\nalpha\n")
        self.assertIn("alpha: is complete", self.faults())

    def test_entry_for_name_not_in_src_fails(self):
        self.put("docs/bibliography/functions.toml", FUNCS + '\n["ghost"]\nkind = "definition"\nmethod = "docs/methods/m.md#alpha"\n')
        self.assertIn("ghost: not a public function", self.faults())

    def test_ref_to_unknown_work_fails(self):
        self.put("docs/bibliography/functions.toml", FUNCS.replace("smith1990", "nobody2000"))
        self.assertIn("nobody2000", self.faults())

    def test_via_without_via_key_fails(self):
        self.put("docs/bibliography/functions.toml", FUNCS.replace('locator = "missing", read = "none"', 'locator = "p. 1", read = "via"'))
        self.assertIn("needs `via`", self.faults())

    def test_missing_heading_fails(self):
        self.put("docs/methods/m.md", "# Methods\n\n## alpha\n\nDefinition.\n")
        self.assertIn("heading of method docs/methods/m.md#beta is missing", self.faults())

    def test_direct_ref_without_locator_fails(self):
        self.put("docs/bibliography/functions.toml", FUNCS.replace('read = "none"', 'read = "direct"'))
        self.assertIn("needs a locator", self.faults())

    def test_direct_ref_with_locator_is_complete_and_leaves_gap_list(self):
        self.put("docs/bibliography/functions.toml", FUNCS.replace('locator = "missing", read = "none"', 'locator = "p. 1", read = "direct"'))
        self.assertIn("beta: is complete", self.faults())

    def test_stale_written_file_fails(self):
        self.put("docs/pages/bibliography.md", "old\n")
        self.assertIn("docs/pages/bibliography.md: differs", self.faults())

    def test_spec_read_above_register_fails(self):
        self.put("spec/m.yaml", 'citations:\n  - source: "Smith"\n    work: smith1990\n    locator: "p. 1"\n    read: direct\n')
        self.assertIn("more than the register says", self.faults())

    def test_spec_work_unknown_fails(self):
        self.put("spec/m.yaml", 'citations:\n  - source: "X"\n    work: zz\n    locator: "missing"\n    read: none\n')
        self.assertIn("works.toml lacks", self.faults())

    def test_rustdoc_references_are_written_once(self):
        text = (self.root / "src/m.rs").read_text(encoding="utf-8")
        self.assertEqual(text.count("/// # References"), 2)
        self.rewrite()
        self.assertEqual((self.root / "src/m.rs").read_text(encoding="utf-8").count("/// # References"), 2)


if __name__ == "__main__":
    unittest.main()
