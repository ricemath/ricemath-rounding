"""Error classes of the package."""

from __future__ import annotations

KINDS = {1: "input", 2: "length", 3: "overflow", 4: "null", 5: "internal"}


class RoundingError(ValueError):
    """A rounding call failed.

    Fields: ``kind`` (input, length, overflow, null or internal), ``name`` (the
    argument or function) and ``reason``.
    """

    def __init__(self, kind: str, name: str, reason: str) -> None:
        super().__init__(f"{name}: {reason}")
        self.index: int | None = None
        self.kind = kind
        self.name = name
        self.reason = reason


class RoundingOverflowError(RoundingError, OverflowError):
    """The result does not fit. It is also an ``OverflowError``."""


def make_error(kind: str, name: str, reason: str) -> RoundingError:
    """Build the error class that fits the kind."""
    if kind == "overflow":
        return RoundingOverflowError(kind, name, reason)
    return RoundingError(kind, name, reason)
