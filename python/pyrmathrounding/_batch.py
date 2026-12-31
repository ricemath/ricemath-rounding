"""Batch calls over double buffers, including read-only and strided inputs."""

from __future__ import annotations

import ctypes
import struct
from typing import TYPE_CHECKING, Any

from ._errors import RoundingError
from ._lib import Detail

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence


class DoubleSlice(ctypes.Structure):
    """C double input or output region."""

    _fields_ = [("data", ctypes.POINTER(ctypes.c_double)), ("len", ctypes.c_size_t)]


class IntSlice(ctypes.Structure):
    """C signed code region."""

    _fields_ = [("data", ctypes.POINTER(ctypes.c_int32)), ("len", ctypes.c_size_t)]


class UintSlice(ctypes.Structure):
    """C precision region."""

    _fields_ = [("data", ctypes.POINTER(ctypes.c_uint32)), ("len", ctypes.c_size_t)]


def doubles(value: Any, *, writable: bool = False) -> memoryview:
    """Validate a one-dimensional double buffer without requiring NumPy."""
    view = memoryview(value)
    if (
        view.ndim != 1
        or view.format not in ("d", "@d", "=d", "<d", ">d", "!d")
        or view.itemsize != 8
    ):
        raise TypeError("expected a one-dimensional buffer of doubles")
    if writable and view.readonly:
        raise TypeError("output buffer must be writable")
    return view


def bind_batch(
    name: str,
    types: tuple[Any, Any],
    callbacks: tuple[
        Callable[..., Any],
        Callable[..., Any],
        Callable[..., Any],
        Callable[..., Any],
        Callable[..., Any],
    ],
) -> Callable[..., None]:
    """Bind a batch ABI entry and retain each buffer for the duration of its call."""
    second_type, second_slice = types
    bind, convert, mode_code, reading_code, check = callbacks
    function = bind(
        name,
        [
            DoubleSlice,
            second_slice,
            IntSlice,
            IntSlice,
            DoubleSlice,
            ctypes.POINTER(ctypes.c_size_t),
            ctypes.POINTER(Detail),
        ],
    )

    def call(x: Any, second: Any, modes: Sequence[str], readings: Sequence[str], out: Any) -> None:
        values = doubles(x)
        dest = doubles(out, writable=True)
        n = len(values)
        if any(len(v) != n for v in (second, modes, readings, dest)):
            raise ValueError("all batch slices must have the same length")
        xs = (ctypes.c_double * n)(
            *(v[0] for v in struct.iter_unpack(values.format, values.tobytes()))
        )
        if second_type is ctypes.c_double:
            steps = doubles(second)
            args = (second_type * n)(
                *(v[0] for v in struct.iter_unpack(steps.format, steps.tobytes()))
            )
        else:
            args = (second_type * n)(*(convert(v) for v in second))
        ms = (ctypes.c_int32 * n)(*(mode_code(v) for v in modes))
        rs = (ctypes.c_int32 * n)(*(reading_code(v) for v in readings))
        result = (ctypes.c_double * n)()
        failed, info = ctypes.c_size_t(), Detail()
        status = function(
            DoubleSlice(xs, n),
            second_slice(args, n),
            IntSlice(ms, n),
            IntSlice(rs, n),
            DoubleSlice(result, n),
            ctypes.byref(failed),
            ctypes.byref(info),
        )
        for index, value in enumerate(result):
            dest[index : index + 1].cast("B")[:] = struct.pack(dest.format, value)
        try:
            check(status, info)
        except RoundingError as error:
            error.index = failed.value
            raise

    return call
