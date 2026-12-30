"""Replay tests/fixtures/values.tsv, check coverage and call from 4 threads."""

import ast
import inspect
import math
import os
import re
import struct
import sys
import threading
import unittest
from functools import partial
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable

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


# Marker with a reason: Pyodide in the browser has no threads, no processes and no compiler.
needs_threads = unittest.skipIf(sys.platform == "emscripten", "needs threads: Pyodide has none")


class Tests(unittest.TestCase):
    def test_replay(self) -> None:
        for row in ROWS:
            replay(row)

    def test_fresh_points(self) -> None:
        rows = (ROOT / "tests/sverif/generated/fresh_points.tsv").read_text().splitlines()[2:]
        self.assertTrue(rows)
        counts: dict[tuple[str, str], int] = {}
        for line in rows:
            fn, ty, x, param, mode, reading, oracle, _ = line.split("\t")
            counts[fn, ty] = counts.get((fn, ty), 0) + 1
            name = fn + ("_f32" if ty == "f32" else "")
            arg = float(param) if fn == "round_to_multiple" else int(param)
            call = (partial(r.divide_rounded, int(x), int(param), mode)
                    if fn == "divide_rounded" else
                    partial(getattr(r, name), float(x), arg, mode, reading))
            if oracle == "overflow":
                with self.assertRaises(r.RoundingError) as cm:
                    call()
                self.assertEqual((cm.exception.kind, cm.exception.name), ("overflow", fn))
            else:
                got = call()
                if fn.startswith("write_"):
                    self.assertEqual(got, oracle, line)
                elif ty == "i64":
                    self.assertEqual(got, int(oracle), line)
                else:
                    fmt = "f" if ty == "f32" else "d"
                    self.assertEqual(struct.pack(fmt, got), struct.pack(fmt, float(oracle)), line)
        self.assertEqual(len(counts), 11)

    def test_rust_input_errors(self) -> None:
        for suffix in ("", "_f32"):
            calls: list[tuple[str, Callable[[], object]]] = []
            for fn in (*ROUND, "write_fixed", "write_scientific"):
                f = getattr(r, fn + suffix)
                calls.extend(("x", partial(f, x, 1)) for x in (math.nan, math.inf, -math.inf))
            calls.extend(("decimals", partial(getattr(r, "round_decimals" + suffix), 1.5, d))
                         for d in (1101, -1101, -(2**31), 2**31 - 1))
            calls.append(("figures", partial(getattr(r, "round_significant" + suffix), 1.5, 0)))
            calls.extend(("step", partial(getattr(r, "round_to_multiple" + suffix), 1.5, step))
                         for step in (0.0, -1.0, math.nan, math.inf, -math.inf))
            calls.extend(("decimals", partial(getattr(r, fn + suffix), 1.5, 1101))
                         for fn in ("write_fixed", "write_scientific"))
            for name, call in calls:
                with self.assertRaises(r.RoundingError) as cm:
                    call()
                self.assertEqual((cm.exception.kind, cm.exception.name), ("input", name))
        with self.assertRaises(r.RoundingError) as cm:
            r.divide_rounded(7, 0)
        self.assertEqual((cm.exception.kind, cm.exception.name), ("input", "b"))

    @needs_threads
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
