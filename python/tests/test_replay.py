"""Replay tests/fixtures/values.tsv, check coverage and call from 4 threads."""

import ast
import inspect
import os
import re
import struct
import sys
import threading
import unittest
from functools import partial
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
INSTALLED = os.environ.get("RICEMATH_ROUNDING_TEST_INSTALLED") == "1"
if not INSTALLED:
    sys.path.insert(0, str(ROOT / "python"))
import pyrmathrounding as r

if INSTALLED and Path(r.__file__).resolve().is_relative_to(ROOT / "python"):
    raise AssertionError("replay must use the installed wheel")

ROWS = [
    line.split("\t")
    for line in (ROOT / "tests/fixtures/values.tsv").read_text(encoding="utf-8").split("\n")[2:]
    if line
]
ROUND = ("round_decimals", "round_significant", "round_to_multiple")


def f32(v: float) -> float:
    return struct.unpack("f", struct.pack("f", v))[0]  # type: ignore[no-any-return]


def replay(row: list[str]) -> None:
    fn, arg_text, error, value = row[:4]
    a = arg_text.split(";")
    if fn in ROUND:
        name = fn + ("_f32" if a[0] == "f32" else "")
        arg = float(a[2]) if fn == "round_to_multiple" else int(a[2])
        call = partial(getattr(r, name), float(a[1]), arg, a[3], a[4])
    elif fn == "divide_rounded":
        call = partial(r.divide_rounded, int(a[0]), int(a[1]), a[2])
    else:
        name = "write_fixed" if fn == "format_fixed" else "write_scientific"
        call = partial(getattr(r, name), float(a[0]), int(a[1]), a[2], a[3])
    if error:
        try:
            call()
        except r.RoundingError as e:
            assert e.kind == error and e.name and e.reason, row
            assert isinstance(e, ValueError)
            return
        raise AssertionError(f"no error: {row}")
    got = call()
    if fn == "divide_rounded":
        assert got == int(value), row
    elif fn in ROUND:
        want = f32(float(value)) if a[0] == "f32" else float(value)
        assert got == want, (row, got)
    else:
        assert got == value, (row, got)


class Tests(unittest.TestCase):
    def test_replay(self) -> None:
        for row in ROWS:
            replay(row)

    def test_threads(self) -> None:
        failures: list[BaseException] = []
        sample = ROWS[:: max(1, len(ROWS) // 800)]

        def work() -> None:
            try:
                for row in sample:
                    replay(row)
            except BaseException as e:
                failures.append(e)

        threads = [threading.Thread(target=work) for _ in range(4)]
        for t in threads:
            t.start()
        for t in threads:
            t.join()
        self.assertEqual(failures, [])

    def test_error_fields(self) -> None:
        with self.assertRaises(r.RoundingError) as cm:
            r.round_decimals(1.5, 2, "nope", "exact")
        self.assertEqual((cm.exception.kind, cm.exception.name), ("input", "mode"))
        with self.assertRaises(ValueError):
            r.round_significant(1.5, -1)
        with self.assertRaises(OverflowError) as cm2:
            r.round_decimals(0.5, -309, "up", "exact")
        self.assertEqual(getattr(cm2.exception, "kind", None), "overflow")

    def test_coverage(self) -> None:
        names: list[str] = []
        for f in ("decimals", "figures", "multiple", "format"):
            names += re.findall(r"^pub fn (\w+)", (ROOT / "src" / f"{f}.rs").read_text(), re.MULTILINE)
        self.assertEqual(len(names), 6)
        for n in names:
            for variant in [n] if n == "divide_rounded" else [n, n + "_f32"]:
                fn = getattr(r, variant)
                self.assertTrue(inspect.getdoc(fn), variant)
                node = ast.parse(inspect.getsource(fn)).body[0]
                assert isinstance(node, ast.FunctionDef)
                self.assertIsNotNone(node.returns, variant)
                self.assertTrue(all(x.annotation for x in node.args.args), variant)


if __name__ == "__main__":
    unittest.main()
