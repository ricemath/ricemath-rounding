"""Number form coverage and checked scalar dispatch."""

import csv
import ctypes
import importlib
import importlib.util
import math
import subprocess
import sys
import unittest
from array import array
from fractions import Fraction
from pathlib import Path

RUN = subprocess.run
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "python"))
import pyrmathrounding as r


class NumberForms(unittest.TestCase):
    def test_table_coverage_and_examples(self) -> None:
        page = (ROOT / "python/README.md").read_text()
        types_page = page.split("## Number types\n", 1)[1].split("\n## ", 1)[0]
        with (ROOT / "docs/number-forms.tsv").open() as source:
            rows = list(csv.DictReader(source, delimiter="\t"))
        for row in rows:
            name = row["function"]
            if row["f64"] == "-":
                continue
            if row["module"] == "batch":
                with self.subTest(name=name):
                    self.assertIn(name, r.__all__)
                    self.assertTrue(all(row[form] == "-" for form in ("f32", "ratio", "integer")))
                    values, out = array("d", [1.25]), array("d", [42.0])
                    scalar = name.removesuffix("_batch")
                    second = array("d", [0.5]) if scalar == "round_to_multiple" else [1]
                    getattr(r, name)(values, second, ["half_even"], ["exact"], out)
                    expected = getattr(r, scalar)(values[0], second[0], "half_even", "exact")
                    self.assertEqual(out.tobytes(), array("d", [expected]).tobytes())
                continue
            # Examples have only scalar arguments; the writer buffer belongs to Rust.
            parts = row["example"].split(", ")[:4]
            mode = parts[2].split("::")[1]
            mode = {"HalfUp": "half_up", "HalfEven": "half_even", "Floor": "floor"}[mode]
            reading = parts[3].split("::")[1].lower()
            x = float(parts[0])
            param = float(parts[1]) if name == "round_to_multiple" else int(parts[1])
            plain = getattr(r, name)(x, param, mode, reading)
            for form, suffix in (("f32", "_f32"), ("ratio", "_ratio"), ("integer", "_i64")):
                with self.subTest(name=name, form=form):
                    if row[form] == "-":
                        self.assertFalse(hasattr(r, name + suffix))
                        if form != "f32":
                            self.assertIn(f"`{name}`", types_page)
                            self.assertIn("no ratio or integer form", types_page)
                            self.assertIn("accept only floating point real inputs", types_page)
                        continue
                    fn = getattr(r, name + suffix) if form == "f32" else getattr(r, name)
                    if form == "f32":
                        single_x = ctypes.c_float(x).value
                        single_param = (
                            ctypes.c_float(param).value if name == "round_to_multiple" else param
                        )
                        expected = getattr(r, name)(single_x, single_param, mode, reading)
                        if not isinstance(expected, str):
                            expected = ctypes.c_float(expected).value
                        self.assertEqual(fn(x, param, mode, reading), expected)
                    elif form == "ratio":
                        got = fn(Fraction(parts[0]), Fraction(parts[1]), mode, reading)
                        self.assertIsInstance(got, Fraction)
                        self.assertEqual(got, Fraction(plain))
                    else:
                        # Scale this table example to integral inputs.
                        scale = math.lcm(
                            Fraction(parts[0]).denominator, Fraction(parts[1]).denominator
                        )
                        a, b = int(Fraction(parts[0]) * scale), int(Fraction(parts[1]) * scale)
                        self.assertEqual(fn(a, b, mode, reading), Fraction(plain) * scale)

    def test_unrepresentable_integer(self) -> None:
        big = 2**53 + 1
        for x, step in ((big, 1), (1, big), (-big, 1)):
            with self.subTest(x=x, step=step), self.assertRaises(r.RoundingError):
                r.round_to_multiple(x, step)
        for args in ((big, 1.0), (1.0, big), (Fraction(big), 1.0)):
            with self.assertRaises(r.RoundingError):
                r.round_to_multiple(*args)

    def test_invalid_ratio_and_scalar_inputs(self) -> None:
        with self.assertRaises(ZeroDivisionError):
            Fraction(1, 0)
        for value in (True, False, "1", object()):
            for name in (
                "round_decimals",
                "round_significant",
                "round_to_multiple",
                "write_fixed",
                "write_scientific",
            ):
                with self.subTest(name=name), self.assertRaises(r.RoundingError):
                    getattr(r, name)(value, 1)
        with self.assertRaises(r.RoundingOverflowError):
            r.round_to_multiple(Fraction(1, 2**63 - 1), Fraction(1, 2**63 - 1))
        for step in (0, Fraction(0), Fraction(-1)):
            with self.assertRaises(r.RoundingError):
                r.round_to_multiple(Fraction(1), step)
        for value in (2**63, Fraction(1, 2**63)):
            with self.assertRaises(r.RoundingError):
                r.round_to_multiple(value, 1)

    def test_mixed_types_and_missing_forms(self) -> None:
        self.assertIsInstance(r.round_to_multiple(3, 0.5), float)
        self.assertIsInstance(r.round_to_multiple(Fraction(3, 2), 0.5), float)
        self.assertIsInstance(r.round_to_multiple(3, Fraction(1, 2)), Fraction)
        for name in ("round_decimals", "round_significant", "write_fixed", "write_scientific"):
            with self.assertRaises(r.RoundingError):
                getattr(r, name)(Fraction(1, 2), 2)
            self.assertEqual(getattr(r, name)(2, 2), getattr(r, name)(2.0, 2))
            with self.assertRaises(r.RoundingError):
                getattr(r, name)(2**53 + 1, 2)

    def test_rounded_ratio_contract(self) -> None:
        for mode in ("half_even", "half_up", "half_down", "up", "down", "ceiling", "floor"):
            for reading in ("exact", "shortest"):
                x, step = Fraction(1, 3), Fraction(1, 10)
                got = r.round_to_multiple(x, step, mode, reading)
                self.assertEqual(
                    got, Fraction(r.round_to_multiple(float(x), float(step), mode, reading))
                )
                self.assertIsInstance(got, Fraction)
        for large_x, large_step in ((Fraction(2**53 + 1), 1), (1, Fraction(2**53 + 1))):
            with self.assertRaises(r.RoundingError):
                r.round_to_multiple(large_x, large_step)
        for zero in (-0.0, 0.0):
            self.assertEqual(math.copysign(1, r.round_to_multiple(zero, 1.0)), math.copysign(1, zero))

    def test_no_numpy_import(self) -> None:
        script = """
import builtins
import sys
sys.path.insert(0, "python")
original = builtins.__import__
def guarded(name, *args, **kwargs):
    if name.split(".")[0] == "numpy":
        raise AssertionError("numpy must not be imported")
    return original(name, *args, **kwargs)
builtins.__import__ = guarded
import pyrmathrounding as r
assert r.round_to_multiple(7.5, 0.5) == 7.5
assert r.round_to_multiple(7, 2) == 8
assert "numpy" not in sys.modules
"""
        result = RUN(
            [sys.executable, "-I", "-c", script],
            cwd=ROOT,
            capture_output=True,
            text=True,
            check=False,
            timeout=10,
        )
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_f32_range(self) -> None:
        for name in (
            "round_decimals",
            "round_significant",
            "round_to_multiple",
            "write_fixed",
            "write_scientific",
        ):
            with self.subTest(name=name), self.assertRaises(r.RoundingError):
                getattr(r, name + "_f32")(float(2**128), 1)

    @unittest.skipUnless(importlib.util.find_spec("numpy"), "numpy is optional")
    def test_numpy_dispatch(self) -> None:
        np = importlib.import_module("numpy")

        for name in (
            "round_decimals",
            "round_significant",
            "round_to_multiple",
            "write_fixed",
            "write_scientific",
        ):
            x = np.float32(2.675)
            second = np.float32(0.5) if name == "round_to_multiple" else 2
            self.assertEqual(
                getattr(r, name)(x, second),
                getattr(r, name + "_f32")(
                    float(x), float(second) if name == "round_to_multiple" else second
                ),
            )
        with self.assertRaises(r.RoundingError):
            r.round_to_multiple(np.float32(1), 0.5)


if __name__ == "__main__":
    unittest.main(defaultTest=NumberForms.__name__)
