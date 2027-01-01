"""Number form coverage and checked scalar dispatch."""

import csv
import ctypes
import importlib
import importlib.util
import math
import sys
import unittest
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "python"))
import pyrmathrounding as r


class NumberForms(unittest.TestCase):
    def test_table_coverage_and_examples(self) -> None:
        page = (ROOT / "python/README.md").read_text()
        with (ROOT / "docs/number-forms.tsv").open() as source:
            rows = list(csv.DictReader(source, delimiter="\t"))
        for row in rows:
            name = row["function"]
            if row["f64"] == "-":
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
                            self.assertIn(f"`{name}`", page)
                        continue
                    fn = getattr(r, name + suffix)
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
                        self.assertEqual(
                            getattr(r, name)(Fraction(parts[0]), Fraction(parts[1]), mode, reading),
                            got,
                        )
                    else:
                        # Scale this table example to integral inputs.
                        scale = math.lcm(
                            Fraction(parts[0]).denominator, Fraction(parts[1]).denominator
                        )
                        a, b = int(Fraction(parts[0]) * scale), int(Fraction(parts[1]) * scale)
                        self.assertEqual(fn(a, b, mode, reading), Fraction(plain) * scale)
                        self.assertEqual(
                            getattr(r, name)(a, b, mode, reading), Fraction(plain) * scale
                        )

    def test_unrepresentable_integer(self) -> None:
        big = 2**53 + 1
        for name in ("round_to_multiple", "round_to_multiple_ratio", "round_to_multiple_i64"):
            fn = getattr(r, name)
            for x, step in ((big, 1), (1, big), (-big, 1)):
                with self.subTest(name=name, x=x, step=step), self.assertRaises(r.RoundingError):
                    fn(x, step)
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
        for step in (0, Fraction(0), Fraction(-1)):
            with self.assertRaises(r.RoundingError):
                r.round_to_multiple(Fraction(1), step)
        for value in (2**63, Fraction(1, 2**63)):
            with self.assertRaises(r.RoundingError):
                r.round_to_multiple_ratio(value, 1)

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
    unittest.main()
