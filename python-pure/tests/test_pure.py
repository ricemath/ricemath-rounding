"""Exact types, errors, the same names as python/pyrmathrounding, and the built packages."""

import ast
import inspect
import io
import math
import os
import shutil
import subprocess
import sys
import tarfile
import tempfile
import unittest
import zipfile
from decimal import Decimal
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PURE = ROOT / "python-pure"
sys.path.insert(0, str(PURE))
import pyrmathrounding_pure as r

MODES = ("half_even", "half_up", "half_down", "up", "down", "ceiling", "floor")


def reference(x: Fraction, step: Fraction, mode: str) -> Fraction:
    """Round x to a multiple of step with Fraction arithmetic and floor only."""
    q = x / step
    low = math.floor(q)
    rest = q - low
    if rest == 0:
        return low * step
    neg = x < 0
    away = low if neg else low + 1
    toward = low + 1 if neg else low
    ties = {"half_even": low if low % 2 == 0 else low + 1, "half_up": away, "half_down": toward}
    fixed = {"ceiling": low + 1, "floor": low, "up": away, "down": toward}
    if mode in fixed:
        return fixed[mode] * step
    if rest != Fraction(1, 2):
        return (low + 1 if rest > Fraction(1, 2) else low) * step
    return ties[mode] * step


SAMPLES = [Fraction(n, d) for n in (-17, -5, -3, -1, 0, 1, 3, 5, 7, 25, 1234567) for d in (1, 2, 3, 8, 40)]


__all__ = ["Built", "ExactTypes", "SamePackage"]


class ExactTypes(unittest.TestCase):
    def test_fraction_multiple(self) -> None:
        for x in SAMPLES:
            for step in (Fraction(1, 2), Fraction(3), Fraction(1, 7)):
                for mode in MODES:
                    got = r.round_to_multiple(x, step, mode)
                    self.assertIsInstance(got, Fraction)
                    self.assertEqual(got, reference(x, step, mode), (x, step, mode))

    def test_fraction_decimals_and_figures(self) -> None:
        for x in SAMPLES:
            for places in (-2, 0, 1, 3):
                for mode in MODES:
                    got = r.round_decimals(x, places, mode)
                    self.assertIsInstance(got, Fraction)
                    self.assertEqual(got, reference(x, Fraction(10) ** -places, mode))
            for mode in MODES:
                if x:
                    exponent = 0
                    while abs(x) >= 10 ** (exponent + 1):
                        exponent += 1
                    while abs(x) < 10**exponent:
                        exponent -= 1
                    got = r.round_significant(x, 2, mode)
                    self.assertEqual(got, reference(x, Fraction(10) ** (exponent - 1), mode))

    def test_int_gives_int(self) -> None:
        self.assertEqual(r.round_to_multiple(7, 5), 5)
        self.assertIs(type(r.round_to_multiple(7, 5)), int)
        self.assertIs(type(r.round_decimals(1234, -2)), int)
        self.assertEqual(r.round_decimals(1250, -2), 1200)
        self.assertEqual(r.round_decimals(1250, -2, "half_up"), 1300)
        self.assertIs(type(r.round_significant(123456, 2)), int)
        self.assertEqual(r.round_significant(123456, 2), 120000)
        self.assertEqual(r.round_decimals(-5, 2), -5)
        self.assertIsInstance(r.round_to_multiple(7, Fraction(1, 2)), Fraction)  # type: ignore[type-var]

    def test_decimal_gives_decimal(self) -> None:
        got = r.round_decimals(Decimal("2.675"), 2, "half_up")
        self.assertIsInstance(got, Decimal)
        self.assertEqual(got, Decimal("2.68"))
        self.assertEqual(r.round_decimals(Decimal("2.675"), 2), Decimal("2.68"))
        self.assertEqual(r.round_decimals(Decimal("2.665"), 2), Decimal("2.66"))
        self.assertEqual(r.round_significant(Decimal(123456), 2), Decimal(120000))
        self.assertEqual(r.round_to_multiple(Decimal("7.3"), Decimal("0.5")), Decimal("7.5"))
        digits = "9" * 60 + ".5"
        self.assertEqual(r.round_decimals(Decimal(digits), 0), Decimal(10**60))
        for x in (Decimal("-0.4"), Decimal("1E-30")):
            self.assertIsInstance(r.round_decimals(x, 0), Decimal)
        self.assertTrue(r.round_decimals(Decimal("-0.4"), 0).is_signed())

    def test_decimal_agrees_with_fraction(self) -> None:
        for text in ("0.125", "-0.125", "2.5", "-2.5", "99.995", "1E+3", "0.000123"):
            for mode in MODES:
                for places in (-1, 0, 2):
                    a = r.round_decimals(Decimal(text), places, mode)
                    b = r.round_decimals(Fraction(Decimal(text)), places, mode)
                    self.assertEqual(Fraction(a), b, (text, mode, places))

    def test_write_exact(self) -> None:
        self.assertEqual(r.write_fixed(Fraction(1, 3), 4), "0.3333")
        self.assertEqual(r.write_fixed(Decimal("-2.5"), 0), "-2")
        self.assertEqual(r.write_scientific(Decimal("999.5"), 2, "half_up"), "1.00e3")
        self.assertEqual(r.write_scientific(12, 1), "1.2e1")

    def test_rejected(self) -> None:
        for bad in (Decimal("NaN"), Decimal("Infinity"), Decimal("-Infinity"), Decimal("sNaN")):
            with self.assertRaises(r.RoundingError) as cm:
                r.round_decimals(bad, 1)
            self.assertEqual((cm.exception.kind, cm.exception.name), ("input", "x"))
            with self.assertRaises(r.RoundingError):
                r.round_to_multiple(Decimal(1), bad)
        for fn in (r.round_decimals, r.round_significant, r.write_fixed, r.write_scientific):
            with self.assertRaises(r.RoundingError):
                fn(True, 1)
        with self.assertRaises(r.RoundingError):
            r.round_to_multiple(1.5, True)
        with self.assertRaises(r.RoundingError):
            r.round_decimals(Fraction(1, 2), True)
        with self.assertRaises(r.RoundingError):
            r.round_to_multiple(Fraction(1), Decimal(1))  # type: ignore[type-var]
        for step in (0, -1, Fraction(0), Decimal(0), Decimal(-1)):
            with self.assertRaises(r.RoundingError) as cm:
                r.round_to_multiple(Fraction(3), step)  # type: ignore[type-var]
            self.assertEqual(cm.exception.name, "step")
        for fn32 in (r.round_decimals_f32, r.write_fixed_f32):
            for bad32 in (Fraction(1, 2), Decimal("1.5")):
                with self.assertRaises(r.RoundingError):
                    fn32(bad32, 1)  # type: ignore[arg-type]


class Errors(unittest.TestCase):
    def test_each_error(self) -> None:
        def kind(call: object) -> tuple[str, str, str]:
            with self.assertRaises(r.RoundingError) as cm:
                call()  # type: ignore[operator]
            e = cm.exception
            return e.kind, e.name, e.reason

        self.assertEqual(kind(lambda: r.round_decimals(math.nan, 1)), ("input", "x", "must be finite"))
        self.assertEqual(kind(lambda: r.round_decimals(math.inf, 1)), ("input", "x", "must be finite"))
        self.assertEqual(kind(lambda: r.round_decimals(1.5, 1101)), ("input", "decimals", "must be from -1100 to 1100"))
        self.assertEqual(kind(lambda: r.round_decimals(1.5, 2**31)), ("input", "decimals", "must be an integer from -2147483648 to 2147483647"))
        self.assertEqual(kind(lambda: r.round_decimals(1.5, 1, "nope")), ("input", "mode", "must be a mode name"))
        self.assertEqual(kind(lambda: r.round_decimals(1.5, 1, "up", "x")), ("input", "reading", "must be exact or shortest"))
        self.assertEqual(kind(lambda: r.round_decimals("1", 1)), ("input", "x", "must be a number"))  # type: ignore[type-var]
        self.assertEqual(kind(lambda: r.round_significant(1.5, 0)), ("input", "figures", "must be positive"))
        self.assertEqual(kind(lambda: r.round_to_multiple(1.5, 0.0)), ("input", "step", "must be finite and greater than zero"))
        self.assertEqual(kind(lambda: r.write_fixed(1.5, 1101)), ("input", "decimals", "must be at most 1100"))
        self.assertEqual(kind(lambda: r.divide_rounded(1, 0)), ("input", "b", "must not be zero"))
        self.assertEqual(kind(lambda: r.round_decimals(0.5, -309, "up")), ("overflow", "round_decimals", "the value does not fit"))
        self.assertEqual(kind(lambda: r.round_decimals_f32(1e300, 1)), ("input", "x", "must be finite"))
        self.assertEqual(kind(lambda: r.divide_rounded(-(2**63), -1)), ("overflow", "divide_rounded", "the value does not fit"))
        self.assertEqual(kind(lambda: r.round_to_multiple(1.7e308, 1.0e308, "up")), ("overflow", "round_to_multiple", "the value does not fit"))
        self.assertTrue(issubclass(r.RoundingOverflowError, OverflowError))
        self.assertTrue(issubclass(r.RoundingError, ValueError))

    def test_f32(self) -> None:
        self.assertEqual(r.round_decimals_f32(0.1, 1, "half_even", "shortest"), 0.10000000149011612)
        self.assertEqual(r.write_fixed_f32(0.1, 10, "half_even", "exact"), "0.1000000015")
        self.assertEqual(r.write_scientific_f32(0.1, 3, "half_even", "shortest"), "1.000e-1")
        self.assertEqual(r.round_to_multiple_f32(7.0, 5.0), 5.0)

    def test_shortest_tie_takes_the_larger_digit(self) -> None:
        self.assertEqual(r.write_fixed(-1025087167514585.2, 2, "down", "shortest"), "-1025087167514585.30")
        self.assertEqual(r.write_fixed(1025087167514585.2, 2, "up", "shortest"), "1025087167514585.30")

    def test_shortest_digits_equal_repr(self) -> None:
        import random
        import struct

        from pyrmathrounding_pure._core import float_ratio, shortest_digits

        rng = random.Random(7)
        for _ in range(3000):
            x = abs(struct.unpack("<d", struct.pack("<Q", rng.getrandbits(63)))[0])
            if not math.isfinite(x) or x == 0.0:
                continue
            num, den = float_ratio(x, False, True)
            self.assertEqual(num / den, x)
            mantissa, exponent = math.frexp(abs(x))
            m, e = int(math.ldexp(mantissa, 53)), exponent - 53
            if e < -1074:
                m, e = m >> (-1074 - e), -1074
            digits, power = shortest_digits(m, e, 53, -1074)
            own = Fraction(digits) * Fraction(10) ** power
            self.assertEqual(Fraction(num, den), own, x)


def parse_api(path: Path) -> dict[str, tuple[list[str], list[str | None], list[str]]]:
    tree = ast.parse(path.read_text(encoding="utf-8"))
    api: dict[str, tuple[list[str], list[str | None], list[str]]] = {}
    for node in tree.body:
        if isinstance(node, ast.FunctionDef) and not node.name.startswith("_"):
            args = node.args
            defaults = [None] * (len(args.args) - len(args.defaults)) + [ast.unparse(d) for d in args.defaults]
            api[node.name] = ([a.arg for a in args.args], defaults, [a.arg for a in args.kwonlyargs])
    return api


class SamePackage(unittest.TestCase):
    def test_names_arguments_defaults(self) -> None:
        theirs = parse_api(ROOT / "python/pyrmathrounding/__init__.py")
        ours = parse_api(PURE / "pyrmathrounding_pure/__init__.py")
        self.assertEqual(ours, theirs)
        self.assertEqual(len(ours), 14)
        original = ast.parse((ROOT / "python/pyrmathrounding/__init__.py").read_text(encoding="utf-8"))
        names = next(
            ast.literal_eval(n.value) for n in original.body
            if isinstance(n, ast.Assign) and getattr(n.targets[0], "id", "") == "__all__"
        )
        self.assertEqual(sorted(r.__all__), sorted(names))
        for name in names:
            self.assertTrue(hasattr(r, name), name)
        for name in names:
            if name in ours:
                signature = inspect.signature(getattr(r, name))
                self.assertEqual(list(signature.parameters), theirs[name][0])

    def test_error_classes(self) -> None:
        e = r.RoundingOverflowError("overflow", "f", "why")
        self.assertEqual((e.kind, e.name, e.reason, str(e)), ("overflow", "f", "why", "f: why"))
        classes = [
            [(n.name, [ast.unparse(b) for b in n.bases]) for n in ast.parse(f.read_text(encoding="utf-8")).body
             if isinstance(n, ast.ClassDef)]
            for f in (ROOT / "python/pyrmathrounding/_errors.py", PURE / "pyrmathrounding_pure/_errors.py")
        ]
        self.assertEqual(classes[0], classes[1])


class Built(unittest.TestCase):
    def test_wheel_and_source_package(self) -> None:
        from setuptools import build_meta  # type: ignore[import-untyped]

        with tempfile.TemporaryDirectory() as out, tempfile.TemporaryDirectory() as work:
            tree = Path(work) / "tree/python-pure"
            shutil.copytree(PURE, tree, ignore=shutil.ignore_patterns("build", "dist", "*.egg-info", "__pycache__"))
            canonical = tree.parent / "python/pyrmathrounding/_buffers.py"
            canonical.parent.mkdir(parents=True)
            shutil.copyfile(ROOT / "python/pyrmathrounding/_buffers.py", canonical)
            old = Path.cwd()
            os.chdir(tree)
            try:
                wheel_name = build_meta.build_wheel(out)
                sdist_name = build_meta.build_sdist(out)
            finally:
                os.chdir(old)
            self.assertTrue(wheel_name.endswith("-py3-none-any.whl"), wheel_name)
            names: list[tuple[str, bytes]] = []
            with zipfile.ZipFile(Path(out) / wheel_name) as z:
                names += [(n, z.read(n)) for n in z.namelist() if not n.endswith("/")]
                tag = next(z.read(n) for n in z.namelist() if n.endswith("/WHEEL")).decode()
            self.assertIn("Tag: py3-none-any", tag)
            self.assertIn("Root-Is-Purelib: true", tag)
            with tarfile.open(Path(out) / sdist_name) as t:
                for m in t.getmembers():
                    if m.isfile():
                        names.append((m.name, t.extractfile(m).read()))  # type: ignore[union-attr]
            self.assertTrue(any(n.endswith("pyrmathrounding_pure/_core.py") for n, _ in names))
            # Build again using only the source archive, outside the source checkout.
            extracted = Path(out) / "source"
            with tarfile.open(Path(out) / sdist_name) as archive:
                archive.extractall(extracted, filter="data")
            source = next(extracted.iterdir())
            rebuilt = Path(out) / "rebuilt"
            rebuilt.mkdir()
            command = (
                "from setuptools.build_meta import build_wheel; "
                f"build_wheel({str(rebuilt)!r})"
            )
            result = subprocess.run(
                [sys.executable, "-I", "-c", command], cwd=source,
                capture_output=True, text=True, check=False, timeout=20,
            )
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            installed = Path(out) / "installed"
            with zipfile.ZipFile(next(rebuilt.glob("*.whl"))) as wheel:
                wheel.extractall(installed)
            command = (
                f"import sys; sys.path.insert(0, {str(installed)!r}); "
                "from array import array; import pyrmathrounding_pure as r; "
                "x = array('d', [1.25, -0.0]); out = array('d', [42., 42.]); "
                "r.round_decimals_batch(x, [1, 0], ['half_even'] * 2, ['exact'] * 2, out); "
                "assert out.tobytes() == array('d', [1.2, -0.0]).tobytes()"
            )
            result = subprocess.run(
                [sys.executable, "-I", "-c", command], cwd=installed,
                capture_output=True, text=True, check=False, timeout=10,
            )
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            allowed = {".py", ".md", ".toml", ".typed", ".txt", ".cfg", ".in", ""}
            stdlib = set(sys.stdlib_module_names)
            for name, data in names:
                base = name.rsplit("/", 1)[-1]
                suffix = "." + base.rsplit(".", 1)[-1] if "." in base else ""
                if base in ("LICENSE-MIT", "LICENSE-APACHE", "WHEEL", "RECORD", "METADATA", "PKG-INFO", "top_level.txt"):
                    suffix = ""
                self.assertIn(suffix, allowed | {".egg-info"}, name)
                text = data.decode("utf-8")  # a binary file fails here
                self.assertNotIn("\0", text, name)
                if name.endswith(".py"):
                    for node in ast.walk(ast.parse(text)):
                        modules: list[str] = []
                        if isinstance(node, ast.Import):
                            modules = [a.name for a in node.names]
                        elif isinstance(node, ast.ImportFrom) and node.level == 0 and node.module:
                            modules = [node.module]
                        for module in modules:
                            top = module.split(".")[0]
                            build_import = base == "setup.py" and top == "setuptools"
                            self.assertTrue(top in stdlib or top == "pyrmathrounding_pure" or build_import, (name, module))
                            self.assertNotIn(top, {"ctypes", "cffi", "subprocess", "urllib", "socket"}, name)


class Example(unittest.TestCase):
    def test_readme_has_times_of_both(self) -> None:
        text = (PURE / "README.md").read_text(encoding="utf-8")
        rows = [line for line in text.splitlines() if line.startswith(("| `round_", "| `divide_"))]
        self.assertGreaterEqual(len(rows), 5)
        for row in rows:
            cells = [c.strip() for c in row.strip("|").split("|")]
            self.assertEqual(len(cells), 3)
            self.assertGreater(float(cells[1]), 0.0)
            self.assertGreater(float(cells[2]), 0.0)
        self.assertIn("100,000 calls", text)
        self.assertIn("benches/python_pure.py", text)
        self.assertIn("pyrmathrounding-pure", (ROOT / "python/README.md").read_text(encoding="utf-8"))

    def test_readme_example(self) -> None:
        text = (PURE / "README.md").read_text(encoding="utf-8")
        source = text.split("```python\n", 1)[1].split("```", 1)[0]
        expected = text.rsplit("```text\n", 1)[1].split("```", 1)[0]
        buffer = io.StringIO()
        old, sys.stdout = sys.stdout, buffer
        try:
            exec(compile(source, "README.md", "exec"), {})
        finally:
            sys.stdout = old
        self.assertEqual(buffer.getvalue(), expected)


if __name__ == "__main__":
    unittest.main()
