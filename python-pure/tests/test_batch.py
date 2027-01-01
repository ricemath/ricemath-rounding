"""Check pure Python batch buffers against scalar result bits."""

import math
import struct
import sys
import unittest
from array import array
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "python-pure"))
import ctypes

import pyrmathrounding_pure as r


class BatchTests(unittest.TestCase):
    def test_bits_all_lengths(self) -> None:
        for n in (0, 1, 63, 64, 65, 200):
            x = array("d", ((i - 12) / 8 for i in range(n)))
            for name, arg in (
                ("round_decimals", [1] * n),
                ("round_significant", [2] * n),
                ("round_to_multiple", array("d", [0.25] * n)),
            ):
                modes = ["half_even", "half_up", "half_down", "up", "down", "ceiling", "floor"]
                rules = [modes[i % len(modes)] for i in range(n)]
                for reading in ("exact", "shortest"):
                    out = array("d", [0.0] * n)
                    getattr(r, name + "_batch")(
                        memoryview(x).toreadonly(), arg, rules, [reading] * n, out
                    )
                    expected = array(
                        "d",
                        (
                            getattr(r, name)(v, a, mode, reading)
                            for v, a, mode in zip(x, arg, rules, strict=True)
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
            for at, length in ((at, length) for at in range(4) for length in (1, 3)):
                out = array("d", [42.0] * (length if at == 3 else 2))
                args = [good] * (length if at == 0 else 2)
                if name == "round_to_multiple":
                    args = array("d", args)
                with self.assertRaises(ValueError):
                    batch(
                        array("d", [1.25] * 2),
                        args,
                        ["half_even"] * (length if at == 1 else 2),
                        ["exact"] * (length if at == 2 else 2),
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


    def test_first_error_and_overflow(self) -> None:
        for name, args, x, modes in (
            ("round_decimals", [1, 1101, 1, 1], [1.25, 1.25, -0.0, math.inf], ["half_even"] * 4),
            ("round_significant", [2, 0, 2, 2], [1.25, 1.25, -0.0, math.inf], ["half_even"] * 4),
            ("round_to_multiple", array("d", [0.5, 0.0, 0.5, 0.5]), [1.25, 1.25, -0.0, math.inf], ["half_even"] * 4),
            ("round_significant", [1, 1, 1, 1], [1.25, sys.float_info.max, -0.0, math.inf], ["up"] * 4),
        ):
            out = array("d", [42.0] * 4)
            with self.assertRaises(r.RoundingError) as caught:
                getattr(r, name + "_batch")(array("d", x), args, modes, ["exact"] * 4, out)
            self.assertEqual(caught.exception.index, 1)
            with self.assertRaises(r.RoundingError) as scalar:
                getattr(r, name)(x[1], args[1], modes[1], "exact")
            self.assertIs(type(caught.exception), type(scalar.exception))
            self.assertEqual(
                (caught.exception.kind, caught.exception.name, caught.exception.reason),
                (scalar.exception.kind, scalar.exception.name, scalar.exception.reason),
            )
            self.assertTrue(math.isnan(out[1]))
            self.assertTrue(math.isnan(out[3]))
            self.assertEqual(struct.pack("d", out[2]), struct.pack("d", -0.0))
            self.assertEqual(out[0], getattr(r, name)(x[0], args[0], modes[0], "exact"))

    def test_overlapping_views_and_readonly_output(self) -> None:
        data = array("d", [1.25, 2.5, 99.0])
        r.round_decimals_batch(
            memoryview(data)[:2], [1, 0], ["half_even"] * 2, ["exact"] * 2, memoryview(data)[1:]
        )
        self.assertEqual(data.tolist(), [1.25, 1.2, 2.0])
        with self.assertRaises(TypeError):
            r.round_decimals_batch(
                array("d", [1.25]), [1], ["half_even"], ["exact"], memoryview(data)[:1].toreadonly()
            )
        self.assertEqual(data.tolist(), [1.25, 1.2, 2.0])


if __name__ == "__main__":
    unittest.main()
