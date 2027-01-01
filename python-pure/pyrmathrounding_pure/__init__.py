"""Decimal rounding of floats with a stated rule, in Python source only.

Modes: ``half_even``, ``half_up``, ``half_down``, ``up``, ``down``, ``ceiling``, ``floor``.
Readings: ``exact`` (the exact binary value) or ``shortest`` (the shortest decimal text).
Each function has the name of the Rust function. A ``_f32`` form works on 32-bit floats.
The functions also take ``int``, ``Fraction`` and ``Decimal`` and give the same type.
"""

from __future__ import annotations

from decimal import Decimal
from fractions import Fraction
from typing import Any, TypeVar, cast

from ._batch import run as _run_batch
from ._batch import values as _batch_values
from ._core import do_decimals, do_divide, do_multiple, do_significant, do_write
from ._errors import RoundingError, RoundingOverflowError

__all__ = [
    "RoundingError",
    "RoundingOverflowError",
    "divide_rounded",
    "round_decimals",
    "round_decimals_batch",
    "round_decimals_f32",
    "round_significant",
    "round_significant_batch",
    "round_significant_f32",
    "round_to_multiple",
    "round_to_multiple_batch",
    "round_to_multiple_f32",
    "write_fixed",
    "write_fixed_f32",
    "write_scientific",
    "write_scientific_f32",
]

_N = TypeVar("_N", int, float, Fraction, Decimal)


def round_decimals(x: _N, decimals: int, mode: str = "half_even", reading: str = "exact") -> _N:
    """Round ``x`` to ``decimals`` decimal places (a negative count rounds left of the point).

    Units: ``decimals`` is a count of digits. Example: ``round_decimals(2.675, 2, "half_even", "shortest")`` gives ``2.68``.
    Raises ``RoundingError`` for bad input and ``RoundingOverflowError`` when the result does not fit.
    """
    return cast("_N", do_decimals(x, decimals, mode, reading, False))


def round_decimals_f32(x: float, decimals: int, mode: str = "half_even", reading: str = "exact") -> float:
    """The 32-bit form of ``round_decimals``. Units: digits. Example: ``round_decimals_f32(0.5, 0)`` gives ``0.0``."""
    return cast("float", do_decimals(x, decimals, mode, reading, True))


def round_significant(x: _N, figures: int, mode: str = "half_even", reading: str = "exact") -> _N:
    """Round ``x`` to ``figures`` significant figures.

    Units: ``figures`` is a count of digits. Example: ``round_significant(1234.5, 2)`` gives ``1200.0``.
    """
    return cast("_N", do_significant(x, figures, mode, reading, False))


def round_significant_f32(x: float, figures: int, mode: str = "half_even", reading: str = "exact") -> float:
    """The 32-bit form of ``round_significant``. Example: ``round_significant_f32(1234.5, 2)`` gives ``1200.0``."""
    return cast("float", do_significant(x, figures, mode, reading, True))


def round_to_multiple(x: _N, step: _N, mode: str = "half_even", reading: str = "exact") -> _N:
    """Round ``x`` to a multiple of ``step`` (same unit as ``x``).

    Example: ``round_to_multiple(7.0, 5.0)`` gives ``5.0``.
    """
    return cast("_N", do_multiple(x, step, mode, reading, False))


def round_to_multiple_f32(x: float, step: float, mode: str = "half_even", reading: str = "exact") -> float:
    """The 32-bit form of ``round_to_multiple``. Example: ``round_to_multiple_f32(7.0, 5.0)`` gives ``5.0``."""
    return cast("float", do_multiple(x, step, mode, reading, True))


def write_fixed(x: _N, decimals: int, mode: str = "half_even", reading: str = "exact") -> str:
    """Write ``x`` as fixed decimal text with ``decimals`` places (digits).

    Example: ``write_fixed(2.5, 0)`` gives ``"2"``.
    """
    return do_write(x, decimals, mode, reading, False, False)


def write_fixed_f32(x: float, decimals: int, mode: str = "half_even", reading: str = "exact") -> str:
    """The 32-bit form of ``write_fixed``. Example: ``write_fixed_f32(2.5, 0)`` gives ``"2"``."""
    return do_write(x, decimals, mode, reading, True, False)


def write_scientific(x: _N, decimals: int, mode: str = "half_even", reading: str = "exact") -> str:
    """Write ``x`` as scientific decimal text with ``decimals`` places (digits).

    Example: ``write_scientific(0.5, 0)`` gives ``"5e-1"``.
    """
    return do_write(x, decimals, mode, reading, False, True)


def write_scientific_f32(x: float, decimals: int, mode: str = "half_even", reading: str = "exact") -> str:
    """The 32-bit form of ``write_scientific``. Example: ``write_scientific_f32(0.5, 0)`` gives ``"5e-1"``."""
    return do_write(x, decimals, mode, reading, True, True)


def divide_rounded(a: int, b: int, mode: str = "half_even") -> int:
    """Divide ``a`` by ``b`` (64-bit integers) and round the quotient with ``mode``.

    Example: ``divide_rounded(7, 2, "half_even")`` gives ``4``.
    """
    return do_divide(a, b, mode)


def round_decimals_batch(x: Any, decimals: Any, mode: Any, reading: Any, out: Any) -> None:
    """Round double-buffer rows into writable double storage, with equal lengths.

    Invalid rows get NaN. After all writes, raise the first scalar error with its
    ``index``. Length and buffer errors leave output unchanged. Views may overlap.
    Example: x = array('d', [1.25]), decimals = [1], mode = ['half_even'],
    reading = ['exact'], out = array('d', [0.0]); the output becomes [1.2].
    """
    _run_batch(x, decimals, mode, reading, out, round_decimals)


def round_significant_batch(x: Any, figures: Any, mode: Any, reading: Any, out: Any) -> None:
    """Round significant figures with the buffer and error rules of round_decimals_batch.

    Example: x = array('d', [1.25]), figures = [2], mode = ['half_even'],
    reading = ['exact'], out = array('d', [0.0]); the output becomes [1.2].
    """
    _run_batch(x, figures, mode, reading, out, round_significant)


def round_to_multiple_batch(x: Any, step: Any, mode: Any, reading: Any, out: Any) -> None:
    """Round multiples with the buffer and error rules of round_decimals_batch.

    The step is a double buffer. Example: x = array('d', [1.25]),
    step = array('d', [0.5]), mode = ['half_even'], reading = ['exact'],
    out = array('d', [0.0]); the output becomes [1.0].
    """
    _run_batch(x, _batch_values(step), mode, reading, out, round_to_multiple)
