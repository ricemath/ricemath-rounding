"""Batch adapters for double buffers with caller-owned output."""

from __future__ import annotations

import struct
from typing import TYPE_CHECKING, Any

from ._errors import RoundingError

if TYPE_CHECKING:
    from collections.abc import Callable


def doubles(value: Any, *, writable: bool = False) -> memoryview:
    """Validate one-dimensional double storage, including strided views."""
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


def values(value: Any) -> list[float]:
    """Copy a double buffer in its stated byte order."""
    view = doubles(value)
    return [v[0] for v in struct.iter_unpack(view.format, view.tobytes())]


def run(
    x: Any,
    second: Any,
    mode: Any,
    reading: Any,
    out: Any,
    scalar: Callable[..., Any],
) -> None:
    """Snapshot inputs, call the scalar for each row, and report the first error."""
    xs = values(x)
    dest = doubles(out, writable=True)
    n = len(xs)
    if any(len(v) != n for v in (second, mode, reading, dest)):
        raise ValueError("all batch slices must have the same length")
    rows = list(zip(xs, second, mode, reading, strict=True))
    result = []
    first = None
    for index, (value, arg, rule, source) in enumerate(rows):
        try:
            result.append(scalar(value, arg, rule, source))
        except RoundingError as error:
            result.append(float("nan"))
            if first is None:
                error.index = index
                first = error
    for index, value in enumerate(result):
        dest[index : index + 1].cast("B")[:] = struct.pack(dest.format, value)
    if first is not None:
        raise first
