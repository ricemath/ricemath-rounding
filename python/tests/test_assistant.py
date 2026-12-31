"""The package holds assistant.json, equal to docs/assistant/functions.json."""

from __future__ import annotations

import json
import unittest
from importlib.resources import files
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


class AssistantFile(unittest.TestCase):
    """Open the file through the package, as an installed wheel does."""

    def test_package_file_equals_source(self) -> None:
        packaged = files("pyrmathrounding").joinpath("assistant.json").read_bytes()
        self.assertEqual(packaged, (ROOT / "docs/assistant/functions.json").read_bytes())

    def test_package_file_names_the_functions(self) -> None:
        text = files("pyrmathrounding").joinpath("assistant.json").read_text(encoding="utf-8")
        names = [entry["function"] for entry in json.loads(text)["functions"]]
        self.assertEqual(names, sorted(names))
        self.assertIn("round_decimals", names)


if __name__ == "__main__":
    unittest.TextTestRunner().run(unittest.defaultTestLoader.loadTestsFromTestCase(AssistantFile))
