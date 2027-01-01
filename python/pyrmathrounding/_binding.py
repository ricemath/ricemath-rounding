"""Decimal rounding of floats with a stated rule.

Modes: ``half_even``, ``half_up``, ``half_down``, ``up``, ``down``, ``ceiling``, ``floor``.
Readings: ``exact`` (the exact binary value) or ``shortest`` (the shortest decimal text).
Each function has the name of the Rust function. A ``_f32`` form works on 32-bit floats.
"""

from __future__ import annotations

import ctypes
import math
import sys
from fractions import Fraction
from itertools import starmap
from typing import TYPE_CHECKING, Any, Protocol

from ._batch import DoubleSlice, IntSlice, UintSlice, bind_batch
from ._errors import KINDS, RoundingError, make_error
from ._lib import LIB, Detail

if TYPE_CHECKING:
    from collections.abc import Callable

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
        result = float(value)
        if isinstance(value, int) and int(result) != value:
            raise _bad(name, "integer must fit in a float without rounding")
    except OverflowError:
        raise _bad(name, "must fit in a float") from None
    else:
        return result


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
        xv = _scalar("x", x, ctype)
        av = _int(second, a, bounds) if bounds else _scalar(second, a, ctype)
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
        xv = _scalar("x", x, ctype)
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


def _divide_rounded(a: int, b: int, mode: str = "half_even") -> int:
    """Divide ``a`` by ``b`` (64-bit integers) and round the quotient with ``mode``.

    Example: ``divide_rounded(7, 2, "half_even")`` gives ``4``.
    """
    av, bv, m = _int("a", a, _I64), _int("b", b, _I64), _mode(mode)
    out = ctypes.c_int64()
    info = Detail()
    _check(_divide(av, bv, m, ctypes.byref(out), ctypes.byref(info)), info)
    return int(out.value)


class _Float32(Protocol):
    """A scalar float32 protocol for type checking without a numpy import."""

    @property
    def itemsize(self) -> int:
        """Return the scalar size in bytes."""
        ...

    def __float__(self) -> float:
        """Return the scalar as a Python float."""
        ...


_Real = float | int | _Float32
_Number = _Real | Fraction


def _is_float32(value: object) -> bool:
    numpy = sys.modules.get("numpy")
    scalar = getattr(numpy, "float32", None)
    return scalar is not None and isinstance(value, scalar)


def _scalar(name: str, value: Any, ctype: Any) -> float:
    result = _float(name, float(value) if _is_float32(value) else value)
    if ctype is ctypes.c_float and math.isfinite(result) and not math.isfinite(ctype(result).value):
        raise _bad(name, "must fit in a 32-bit float")
    return result


class _Ratio(ctypes.Structure):
    """The C ratio structure with signed 64-bit fields."""

    _fields_ = [("num", ctypes.c_int64), ("den", ctypes.c_int64)]


_ratio = _bind(
    "rm_rounding_round_to_multiple_ratio",
    [
        _Ratio,
        _Ratio,
        ctypes.c_int32,
        ctypes.c_int32,
        ctypes.POINTER(_Ratio),
        ctypes.POINTER(Detail),
    ],
)
_integer = _bind(
    "rm_rounding_round_to_multiple_i64",
    [
        ctypes.c_int64,
        ctypes.c_int64,
        ctypes.c_int32,
        ctypes.c_int32,
        ctypes.POINTER(_Ratio),
        ctypes.POINTER(Detail),
    ],
)
_FUNCTIONS = {
    "round_decimals": (_rd, _rd32),
    "round_significant": (_rs, _rs32),
    "round_to_multiple": (_rm, _rm32),
    "write_fixed": (_wf, _wf32),
    "write_scientific": (_ws, _ws32),
}


def _as_ratio(name: str, value: Any) -> _Ratio:
    if isinstance(value, bool) or not isinstance(value, (int, Fraction)):
        raise _bad(name, "must be an integer or Fraction")
    fraction = Fraction(value)
    return _Ratio(
        _int(name, fraction.numerator, _I64), _int(name, fraction.denominator, (1, _I64[1]))
    )


def _exact_call(values: tuple[Any, ...], mode: str, reading: str, form: str) -> Fraction:
    info, out = Detail(), _Ratio()
    args: list[Any]
    if form == "integer":
        args = [_int(name, value, _I64) for name, value in zip(("x", "step"), values, strict=True)]
        function = _integer
    else:
        args = list(starmap(_as_ratio, zip(("x", "step"), values, strict=True)))
        function = _ratio
    _check(
        function(*args, _mode(mode), _reading(reading), ctypes.byref(out), ctypes.byref(info)), info
    )
    return Fraction(out.num, out.den)


def _call(
    selection: tuple[str, str, str],
    values: tuple[Any, ...],
    parameter: Any,
    mode: str,
    reading: str,
) -> Any:
    name, form, ratio = selection
    if any(isinstance(value, bool) for value in values):
        raise _bad("x", "bool is not a real number")
    single = [_is_float32(value) for value in values]
    if form == "auto" and any(single) and not all(single):
        raise _bad("x", "all real arguments must be float32 together")
    if form == "auto" and ratio != "-" and all(isinstance(v, (int, Fraction)) for v in values):
        return _exact_call(
            values, mode, reading, "integer" if all(isinstance(v, int) for v in values) else "ratio"
        )
    converted = []
    for argument, original in zip(("x", "step"), values, strict=False):
        value = original
        if isinstance(value, Fraction):
            if form != "auto" or ratio == "-":
                raise _bad(argument, "this function has no ratio form")
            value = value.numerator if value.denominator == 1 else float(value)
        converted.append(
            _scalar(
                argument, value, ctypes.c_float if form == "f32" or all(single) else ctypes.c_double
            )
        )
    function = _FUNCTIONS[name][int(form == "f32" or all(single))]
    return function(converted[0], converted[1] if len(values) == 2 else parameter, mode, reading)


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

