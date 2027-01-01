"""Buffer contract tests shared by the native and pure Python adapters."""

import ctypes
from array import array
from collections.abc import Callable
from typing import Any, ClassVar


class BufferCases:
    """Run the same buffer cases with the supplied package callable."""

    batch: ClassVar[Callable[..., Any]]

    def check_strided_aliases_and_bad_buffers(self) -> None:
        """Check strided, ctypes, and rejected input buffers with both adapters."""
        values = array("d", [1.25, 42.0, 2.5, 42.0])
        self.batch(
            memoryview(values)[::2],
            [1, 0],
            ["half_even"] * 2,
            ["exact"] * 2,
            memoryview(values)[1::2],
        )
        assert values.tolist() == [1.25, 1.2, 2.5, 2.0]
        native = (ctypes.c_double * 2)(1.25, -0.0)
        native_out = (ctypes.c_double * 2)()
        self.batch(native, [1, 0], ["half_even"] * 2, ["exact"] * 2, native_out)
        assert bytes(native_out) == array("d", [1.2, -0.0]).tobytes()
        out = array("d", [42.0])
        for value in (array("f", [1.25]), b"12345678"):
            assert _rejects_buffer(self.batch, value, out)
            assert out.tolist() == [42.0]


def _rejects_buffer(batch: Callable[..., Any], value: object, out: array[float]) -> bool:
    """Check rejection without changing the output buffer."""
    try:
        batch(value, [1], ["half_even"], ["exact"], out)
    except TypeError:
        return True
    return False
