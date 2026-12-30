"""Tests of tools/bibliography.py on a small sample tree. Run: python3 -I tests/bibliography/test_bibliography.py"""

import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

TOOL = Path(__file__).resolve().parent.parent.parent / "tools" / "bibliography.py"

SRC = "/// Doc.\n///\n/// # Examples\npub fn alpha() {}\n\npub fn beta() {}\n"
WORKS = '[w1]\nkind = "book"\nauthors = ["A"]\ntitle = "T"\nyear = 2000\nchecked = "no"\n'
FUNCS = (
    '["alpha"]\nkind = "algorithm"\nmethod = "docs/methods/m.md#alpha"\n'
    'refs = [{ work = "w1", locator = "p. 1", read = "direct", role = "formula" }]\n'
    '["beta"]\nkind = "algorithm"\nmethod = "docs/methods/m.md#beta"\n'
    'refs = [{ work = "w1", locator = "missing", read = "none", role = "see-also" }]\n'
)


def make(root: Path, **over: str) -> None:
    """Write a sample tree; `over` replaces a file by its key (path with `_` for `/`)."""
    files = {
        "src/a.rs": SRC,
        "docs/bibliography/works.toml": WORKS,
        "docs/bibliography/functions.toml": FUNCS,
        "docs/bibliography/first-gaps.txt": "beta\n",
        "docs/missing-citations.txt": "beta\tnot read\n",
        "docs/methods/m.md": "## alpha\n\ntext\n\n## beta\n\ntext\n",
    }
    files.update(over)
    for rel, text in files.items():
        path = root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
    subprocess.run([sys.executable, "-I", str(TOOL), "--root", str(root), "--write"], check=True)


def run(root: Path) -> tuple[int, str]:
    """Run --check and return the code and the error text."""
    done = subprocess.run([sys.executable, "-I", str(TOOL), "--root", str(root), "--check"],
                          capture_output=True, text=True, check=False)
    return done.returncode, done.stderr


class Check(unittest.TestCase):
    """Each failure of --check, on a small sample."""

    def sample(self, **over: str) -> tuple[int, str]:
        """Build a sample with replaced files and check it."""
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            make(root, **over)
            return run(root)

    def test_good_sample_passes(self) -> None:
        self.assertEqual(self.sample()[0], 0)

    def test_new_function_without_entry_fails_and_names_it(self) -> None:
        code, err = self.sample(**{"src/a.rs": SRC + "pub fn gamma() {}\n"})
        self.assertEqual(code, 1)
        self.assertIn("gamma: no entry", err)

    def test_gap_rules_fail(self) -> None:
        code, err = self.sample(**{"docs/bibliography/first-gaps.txt": "\n"})
        self.assertEqual(code, 1)
        self.assertIn("beta: not in first-gaps.txt", err)
        code, err = self.sample(**{"docs/missing-citations.txt": ""})
        self.assertEqual(code, 1)
        self.assertIn("beta: not complete", err)

    def test_complete_function_in_gap_list_fails(self) -> None:
        code, err = self.sample(**{"docs/missing-citations.txt": "beta\tx\nalpha\tx\n",
                                   "docs/bibliography/first-gaps.txt": "beta\nalpha\n"})
        self.assertEqual(code, 1)
        self.assertIn("alpha: complete", err)

    def test_name_not_in_src_fails(self) -> None:
        code, err = self.sample(**{"docs/bibliography/functions.toml": FUNCS + '["zeta"]\nkind = "same-as"\nof = "alpha"\n'})
        self.assertEqual(code, 1)
        self.assertIn("zeta: not a public function", err)

    def test_ref_to_unknown_work_fails(self) -> None:
        code, err = self.sample(**{"docs/bibliography/functions.toml": FUNCS.replace('"w1", locator = "p. 1"', '"w9", locator = "p. 1"')})
        self.assertEqual(code, 1)
        self.assertIn("work 'w9'", err)

    def test_missing_heading_fails(self) -> None:
        code, err = self.sample(**{"docs/methods/m.md": "## beta\n"})
        self.assertEqual(code, 1)
        self.assertIn("alpha: write `method`", err)

    def test_via_without_key_fails(self) -> None:
        funcs = FUNCS.replace('read = "direct"', 'read = "via"')
        code, err = self.sample(**{"docs/bibliography/functions.toml": funcs})
        self.assertEqual(code, 1)
        self.assertIn("needs `via`", err)

    def test_direct_ref_without_locator_fails(self) -> None:
        code, err = self.sample(**{"docs/bibliography/functions.toml": FUNCS.replace('locator = "p. 1"', 'locator = "missing"')})
        self.assertEqual(code, 1)
        self.assertIn("needs a locator", err)

    def test_generated_file_changed_by_hand_fails(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            make(root)
            src = root / "src/a.rs"
            src.write_text(src.read_text().replace("/// # References", "/// # References\n/// x", 1))
            code, err = run(root)
        self.assertEqual(code, 1)
        self.assertIn("a.rs: differs", err)

    def test_made_files_are_written_but_not_compared(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            make(root)
            bib = root / "docs/bibliography/works.bib"
            self.assertTrue(bib.is_file())
            bib.write_text(bib.read_text() + "x\n")
            code, err = run(root)
        self.assertEqual((code, err), (0, ""))


if __name__ == "__main__":
    unittest.TextTestRunner().run(unittest.defaultTestLoader.loadTestsFromTestCase(Check))
