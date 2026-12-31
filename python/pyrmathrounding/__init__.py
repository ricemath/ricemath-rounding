"""Decimal rounding of floats with a stated rule.

Modes: ``half_even``, ``half_up``, ``half_down``, ``up``, ``down``, ``ceiling``, ``floor``.
Readings: ``exact`` (the exact binary value) or ``shortest`` (the shortest decimal text).
Each function has the name of the Rust function. A ``_f32`` form works on 32-bit floats.
"""

from __future__ import annotations

import ctypes
from typing import TYPE_CHECKING, Any

from ._batch import DoubleSlice, IntSlice, UintSlice, bind_batch
from ._errors import KINDS, RoundingError, RoundingOverflowError, make_error
from ._lib import LIB, Detail

if TYPE_CHECKING:
    from collections.abc import Callable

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

_MODES = {
    "half_even": 0,
    "half_up": 1,
    "half_down": 2,
    "up": 3,
    "down": 4,
    "ceiling": 5,
    "floor": 6,
}
_READINGS = {"exact": 0, "shortest": 1}
_I32 = (-(2**31), 2**31 - 1)
_U32 = (0, 2**32 - 1)
_I64 = (-(2**63), 2**63 - 1)


def _bad(name: str, reason: str) -> RoundingError:
    return RoundingError("input", name, reason)


def _mode(value: str) -> int:
    if not isinstance(value, str) or value not in _MODES:
        raise _bad("mode", "must be a mode name")
    return _MODES[value]


def _reading(value: str) -> int:
    if not isinstance(value, str) or value not in _READINGS:
        raise _bad("reading", "must be exact or shortest")
    return _READINGS[value]


def _int(name: str, value: Any, bounds: tuple[int, int]) -> int:
    if isinstance(value, bool) or not isinstance(value, int) or not bounds[0] <= value <= bounds[1]:
        raise _bad(name, f"must be an integer from {bounds[0]} to {bounds[1]}")
    return value


def _float(name: str, value: Any) -> float:
    if isinstance(value, bool) or not isinstance(value, (int, float)):
        raise _bad(name, "must be a number")
    try:
        return float(value)
    except OverflowError:
        raise _bad(name, "must fit in a float") from None


def _check(status: int, info: Detail) -> None:
    if status == 0:
        return
    argument = bytes(info.argument).split(b"\0", 1)[0].decode("utf-8", "replace")
    reason = bytes(info.reason).split(b"\0", 1)[0].decode("utf-8", "replace")
    raise make_error(KINDS.get(info.kind, "internal"), argument, reason)


def _bind(symbol: str, argtypes: list[Any]) -> Any:
    function = getattr(LIB, symbol)
    function.restype = ctypes.c_int32
    function.argtypes = argtypes
    return function


def _rounder(
    symbol: str, ctype: Any, second: str, bounds: tuple[int, int] | None, ctype2: Any
) -> Callable[[float, Any, str, str], float]:
    function = _bind(
        symbol,
        [
            ctype,
            ctype2,
            ctypes.c_int32,
            ctypes.c_int32,
            ctypes.POINTER(ctype),
            ctypes.POINTER(Detail),
        ],
    )

    def call(x: float, a: Any, mode: str, reading: str) -> float:
        xv = _float("x", x)
        av = _int(second, a, bounds) if bounds else _float(second, a)
        m, r = _mode(mode), _reading(reading)
        out = ctype()
        info = Detail()
        _check(function(xv, av, m, r, ctypes.byref(out), ctypes.byref(info)), info)
        return float(out.value)

    return call


def _writer(symbol: str, ctype: Any) -> Callable[[float, int, str, str], str]:
    function = _bind(
        symbol,
        [
            ctype,
            ctypes.c_uint32,
            ctypes.c_int32,
            ctypes.c_int32,
            ctypes.c_void_p,
            ctypes.c_size_t,
            ctypes.POINTER(ctypes.c_size_t),
            ctypes.POINTER(Detail),
        ],
    )

    def call(x: float, decimals: int, mode: str, reading: str) -> str:
        xv = _float("x", x)
        d = _int("decimals", decimals, _U32)
        m, r = _mode(mode), _reading(reading)
        info = Detail()
        needed = ctypes.c_size_t(0)
        _check(function(xv, d, m, r, None, 0, ctypes.byref(needed), ctypes.byref(info)), info)
        size = needed.value
        buffer = ctypes.create_string_buffer(size + 1)
        _check(
            function(xv, d, m, r, buffer, size + 1, ctypes.byref(needed), ctypes.byref(info)), info
        )
        return buffer.raw[: needed.value].decode("ascii")

    return call


_rd = _rounder("rm_rounding_round_decimals", ctypes.c_double, "decimals", _I32, ctypes.c_int32)
_rd32 = _rounder("rm_rounding_round_decimals_f32", ctypes.c_float, "decimals", _I32, ctypes.c_int32)
_rs = _rounder("rm_rounding_round_significant", ctypes.c_double, "figures", _U32, ctypes.c_uint32)
_rs32 = _rounder(
    "rm_rounding_round_significant_f32", ctypes.c_float, "figures", _U32, ctypes.c_uint32
)
_rm = _rounder("rm_rounding_round_to_multiple", ctypes.c_double, "step", None, ctypes.c_double)
_rm32 = _rounder("rm_rounding_round_to_multiple_f32", ctypes.c_float, "step", None, ctypes.c_float)
_wf = _writer("rm_rounding_write_fixed", ctypes.c_double)
_wf32 = _writer("rm_rounding_write_fixed_f32", ctypes.c_float)
_ws = _writer("rm_rounding_write_scientific", ctypes.c_double)
_ws32 = _writer("rm_rounding_write_scientific_f32", ctypes.c_float)
_divide = _bind(
    "rm_rounding_divide_rounded",
    [
        ctypes.c_int64,
        ctypes.c_int64,
        ctypes.c_int32,
        ctypes.POINTER(ctypes.c_int64),
        ctypes.POINTER(Detail),
    ],
)


def round_decimals(
    x: float, decimals: int, mode: str = "half_even", reading: str = "exact"
) -> float:
    """Round ``x`` to ``decimals`` decimal places (a negative count rounds left of the point).

    Units: ``decimals`` is a count of digits. Example: ``round_decimals(2.675, 2, "half_even", "shortest")`` gives ``2.68``.
    Raises ``RoundingError`` for bad input and ``RoundingOverflowError`` when the result does not fit.
    """
    return _rd(x, decimals, mode, reading)


def round_decimals_f32(
    x: float, decimals: int, mode: str = "half_even", reading: str = "exact"
) -> float:
    """The 32-bit form of ``round_decimals``. Units: digits. Example: ``round_decimals_f32(0.5, 0)`` gives ``0.0``."""
    return _rd32(x, decimals, mode, reading)


def round_significant(
    x: float, figures: int, mode: str = "half_even", reading: str = "exact"
) -> float:
    """Round ``x`` to ``figures`` significant figures.

    Units: ``figures`` is a count of digits. Example: ``round_significant(1234.5, 2)`` gives ``1200.0``.
    """
    return _rs(x, figures, mode, reading)


def round_significant_f32(
    x: float, figures: int, mode: str = "half_even", reading: str = "exact"
) -> float:
    """The 32-bit form of ``round_significant``. Example: ``round_significant_f32(1234.5, 2)`` gives ``1200.0``."""
    return _rs32(x, figures, mode, reading)


def round_to_multiple(
    x: float, step: float, mode: str = "half_even", reading: str = "exact"
) -> float:
    """Round ``x`` to a multiple of ``step`` (same unit as ``x``).

    Example: ``round_to_multiple(7.0, 5.0)`` gives ``5.0``.
    """
    return _rm(x, step, mode, reading)


def round_to_multiple_f32(
    x: float, step: float, mode: str = "half_even", reading: str = "exact"
) -> float:
    """The 32-bit form of ``round_to_multiple``. Example: ``round_to_multiple_f32(7.0, 5.0)`` gives ``5.0``."""
    return _rm32(x, step, mode, reading)


def write_fixed(x: float, decimals: int, mode: str = "half_even", reading: str = "exact") -> str:
    """Write ``x`` as fixed decimal text with ``decimals`` places (digits).

    Example: ``write_fixed(2.5, 0)`` gives ``"2"``.
    """
    return _wf(x, decimals, mode, reading)


def write_fixed_f32(
    x: float, decimals: int, mode: str = "half_even", reading: str = "exact"
) -> str:
    """The 32-bit form of ``write_fixed``. Example: ``write_fixed_f32(2.5, 0)`` gives ``"2"``."""
    return _wf32(x, decimals, mode, reading)


def write_scientific(
    x: float, decimals: int, mode: str = "half_even", reading: str = "exact"
) -> str:
    """Write ``x`` as scientific decimal text with ``decimals`` places (digits).

    Example: ``write_scientific(0.5, 0)`` gives ``"5e-1"``.
    """
    return _ws(x, decimals, mode, reading)


def write_scientific_f32(
    x: float, decimals: int, mode: str = "half_even", reading: str = "exact"
) -> str:
    """The 32-bit form of ``write_scientific``. Example: ``write_scientific_f32(0.5, 0)`` gives ``"5e-1"``."""
    return _ws32(x, decimals, mode, reading)


def divide_rounded(a: int, b: int, mode: str = "half_even") -> int:
    """Divide ``a`` by ``b`` (64-bit integers) and round the quotient with ``mode``.

    Example: ``divide_rounded(7, 2, "half_even")`` gives ``4``.
    """
    av, bv, m = _int("a", a, _I64), _int("b", b, _I64), _mode(mode)
    out = ctypes.c_int64()
    info = Detail()
    _check(_divide(av, bv, m, ctypes.byref(out), ctypes.byref(info)), info)
    return int(out.value)


_rd_batch = bind_batch(
    "rm_rounding_round_decimals_batch",
    (ctypes.c_int32, IntSlice),
    (_bind, lambda v: _int("decimals", v, _I32), _mode, _reading, _check),
)
_rs_batch = bind_batch(
    "rm_rounding_round_significant_batch",
    (ctypes.c_uint32, UintSlice),
    (_bind, lambda v: _int("figures", v, _U32), _mode, _reading, _check),
)
_rm_batch = bind_batch(
    "rm_rounding_round_to_multiple_batch",
    (ctypes.c_double, DoubleSlice),
    (_bind, lambda v: v, _mode, _reading, _check),
)


def round_decimals_batch(x: Any, decimals: Any, mode: Any, reading: Any, out: Any) -> None:
    """Round rows from a double buffer into a writable double buffer.

    All arguments have equal lengths. Mode and reading are sequences of names.
    Precision counts are integer sequences. Double buffers may be strided and may state their byte order.
    Invalid rows get NaN. All rows are processed before RoundingError is raised.
    The exception has the first failing ``index`` and the scalar error fields.
    Length errors leave output unchanged. Example: use array('d', [1.25]) for x.
    """
    _rd_batch(x, decimals, mode, reading, out)


def round_significant_batch(x: Any, figures: Any, mode: Any, reading: Any, out: Any) -> None:
    """Batch form of round_significant; buffer and error rules match round_decimals_batch."""
    _rs_batch(x, figures, mode, reading, out)


def round_to_multiple_batch(x: Any, step: Any, mode: Any, reading: Any, out: Any) -> None:
    """Batch form of round_to_multiple; x, step, and out are double buffers."""
    _rm_batch(x, step, mode, reading, out)
