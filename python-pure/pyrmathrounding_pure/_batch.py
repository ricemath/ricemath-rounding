"""Batch adapters for double buffers with caller-owned output."""

from __future__ import annotations

import struct
from typing import TYPE_CHECKING, Any

from ._buffers import doubles
from ._errors import RoundingError

if TYPE_CHECKING:
    from collections.abc import Callable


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
    for index, row in enumerate(rows):
        value, error = _evaluate(scalar, row)
        result.append(value)
        if error is not None and first is None:
            error.index = index
            first = error
    for index, value in enumerate(result):
        dest[index : index + 1].cast("B")[:] = struct.pack(dest.format, value)
    if first is not None:
        raise first


def _evaluate(
    scalar: Callable[..., Any], row: tuple[Any, Any, Any, Any]
) -> tuple[float, RoundingError | None]:
    """Keep the scalar result or its original exception for one row."""
    try:
        return scalar(*row), None
    except RoundingError as error:
        return float("nan"), error
