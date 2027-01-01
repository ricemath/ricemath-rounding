"""Shared validation for double buffers in both Python packages."""

from typing import Any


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

