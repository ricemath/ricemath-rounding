"""Check batch buffers through the C ABI against scalar result bits."""

import math
import struct
import sys
import unittest
from array import array
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "python"))
import ctypes

import pyrmathrounding as r
from pyrmathrounding._batch import DoubleSlice, IntSlice
from pyrmathrounding._lib import LIB, Detail


class BatchTests(unittest.TestCase):
    def test_bits_all_lengths(self) -> None:
        for n in (0, 1, 63, 64, 65, 200):
            x = array("d", ((i - 12) / 8 for i in range(n)))
            for name, arg in (
                ("round_decimals", [1] * n),
                ("round_significant", [2] * n),
                ("round_to_multiple", array("d", [0.25] * n)),
            ):
                for reading in ("exact", "shortest"):
                    out = array("d", [0.0] * n)
                    getattr(r, name + "_batch")(
                        memoryview(x).toreadonly(), arg, ["half_even"] * n, [reading] * n, out
                    )
                    expected = array(
                        "d",
                        (
                            getattr(r, name)(v, a, "half_even", reading)
                            for v, a in zip(x, arg, strict=True)
                        ),
                    )
                    self.assertEqual(out.tobytes(), expected.tobytes())

    def test_errors_and_lengths(self) -> None:
        for name, good, bad in (
            ("round_decimals", 1, 1101),
            ("round_significant", 2, 0),
            ("round_to_multiple", 0.5, 0.0),
        ):
            batch = getattr(r, name + "_batch")
            for value, arg in ((math.nan, good), (math.inf, good), (1.25, bad)):
                out = array("d", [42.0] * 3)
                args: list[int | float] | array[float] = [good, arg, good]
                if name == "round_to_multiple":
                    args = array("d", args)
                with self.assertRaises(r.RoundingError) as caught:
                    batch(
                        array("d", [1.25, value, -0.0]), args, ["half_even"] * 3, ["exact"] * 3, out
                    )
                self.assertEqual(caught.exception.index, 1)
                self.assertEqual(struct.pack("d", out[1]), struct.pack("d", math.nan))
                self.assertEqual(struct.pack("d", out[2]), struct.pack("d", -0.0))
                with self.assertRaises(r.RoundingError) as scalar:
                    getattr(r, name)(value, arg)
                self.assertEqual(
                    (caught.exception.kind, caught.exception.name, caught.exception.reason),
                    (scalar.exception.kind, scalar.exception.name, scalar.exception.reason),
                )
            for at in range(4):
                out = array("d", [42.0] * (1 if at == 3 else 2))
                args = [good] * (1 if at == 0 else 2)
                if name == "round_to_multiple":
                    args = array("d", args)
                with self.assertRaises(ValueError):
                    batch(
                        array("d", [1.25] * 2),
                        args,
                        ["half_even"] * (1 if at == 1 else 2),
                        ["exact"] * (1 if at == 2 else 2),
                        out,
                    )
                self.assertEqual(out.tolist(), [42.0] * len(out))

    def test_strided_aliases_and_bad_buffers(self) -> None:
        values = array("d", [1.25, 42.0, 2.5, 42.0])
        r.round_decimals_batch(
            memoryview(values)[::2],
            [1, 0],
            ["half_even"] * 2,
            ["exact"] * 2,
            memoryview(values)[1::2],
        )
        self.assertEqual(values.tolist(), [1.25, 1.2, 2.5, 2.0])
        native = (ctypes.c_double * 2)(1.25, -0.0)
        native_out = (ctypes.c_double * 2)()
        r.round_decimals_batch(native, [1, 0], ["half_even"] * 2, ["exact"] * 2, native_out)
        self.assertEqual(bytes(native_out), array("d", [1.2, -0.0]).tobytes())
        out = array("d", [42.0])
        for value in (array("f", [1.25]), b"12345678"):
            with self.assertRaises(TypeError):
                r.round_decimals_batch(value, [1], ["half_even"], ["exact"], out)
            self.assertEqual(out.tolist(), [42.0])

    def test_c_null_length_and_invalid_codes(self) -> None:
        function = LIB.rm_rounding_round_decimals_batch
        values = (ctypes.c_double * 3)(1.25, 2.5, -0.0)
        out = (ctypes.c_double * 3)(42.0, 42.0, 42.0)
        args = (ctypes.c_int32 * 3)(1, 1, 1)
        modes = (ctypes.c_int32 * 3)(0, 99, 0)
        readings = (ctypes.c_int32 * 3)(0, 0, 0)
        failed, info = ctypes.c_size_t(), Detail()
        status = function(
            DoubleSlice(values, 3),
            IntSlice(args, 3),
            IntSlice(modes, 3),
            IntSlice(readings, 3),
            DoubleSlice(out, 3),
            ctypes.byref(failed),
            ctypes.byref(info),
        )
        self.assertEqual((status, failed.value), (1, 1))
        self.assertTrue(math.isnan(out[1]))
        self.assertEqual(bytes(info.argument).split(b"\0")[0], b"mode")
        for x, length, status in ((None, 3, 4), (values, 2, 2), (None, 0, 0)):
            n = 0 if length == 0 else 3
            result = function(
                DoubleSlice(x, length),
                IntSlice(args, n),
                IntSlice(modes, n),
                IntSlice(readings, n),
                DoubleSlice(out, n),
                ctypes.byref(failed),
                ctypes.byref(info),
            )
            self.assertEqual(result, status)
            self.assertEqual(failed.value, ctypes.c_size_t(-1).value)


if __name__ == "__main__":
    unittest.main()
