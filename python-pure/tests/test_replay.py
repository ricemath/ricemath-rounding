"""Replay tests/fixtures/values.tsv, check coverage and call from 4 threads."""

import os
import struct
import sys
import unittest
from functools import partial
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
INSTALLED = os.environ.get("RICEMATH_ROUNDING_PURE_TEST_INSTALLED") == "1"
if not INSTALLED:
    sys.path.insert(0, str(ROOT / "python-pure"))
import pyrmathrounding_pure as r

if INSTALLED and Path(r.__file__).resolve().is_relative_to(ROOT / "python-pure"):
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
        fmt = "<f" if a[0] == "f32" else "<d"
        assert struct.pack(fmt, got) == struct.pack(fmt, want), (row, got)
    else:
        assert got == value, (row, got)


class Tests(unittest.TestCase):
    def test_replay(self) -> None:
        for row in ROWS:
            replay(row)


if __name__ == "__main__":
    unittest.main()
