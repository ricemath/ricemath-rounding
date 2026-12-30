"""The method of the Rust crate on Python integers. Standard library only.

A value is a sign and a ratio ``num / den`` of its absolute size. A rounding finds the
integer quotient of two integers, applies the mode and builds the result in the type of the
input. No step uses the built-in ``round`` or the ``decimal`` module for a float.
"""

from __future__ import annotations

import math
import struct
from decimal import Decimal
from fractions import Fraction
from typing import Any

from ._errors import RoundingError, RoundingOverflowError

MAX_DECIMALS = 1100
MODES = {"half_even": 0, "half_up": 1, "half_down": 2, "up": 3, "down": 4, "ceiling": 5, "floor": 6}
READINGS = {"exact": 0, "shortest": 1}
I32 = (-(2**31), 2**31 - 1)
U32 = (0, 2**32 - 1)
I64 = (-(2**63), 2**63 - 1)
_EXPAND_LIMIT = 100_000  # a larger exponent of an exact value is refused, not expanded

# (mantissa bits, smallest exponent of the last bit, largest bit length plus exponent)
_F64 = (53, -1074, 1024)
_F32 = (24, -149, 128)

Ratio = tuple[int, int]


def bad(name: str, reason: str) -> RoundingError:
    return RoundingError("input", name, reason)


def overflow(function: str) -> RoundingOverflowError:
    return RoundingOverflowError("overflow", function, "the value does not fit")


# ---- argument checks (same order and texts as the package over the C library) ----------


def mode_of(value: Any) -> int:
    if not isinstance(value, str) or value not in MODES:
        raise bad("mode", "must be a mode name")
    return MODES[value]


def reading_of(value: Any) -> int:
    if not isinstance(value, str) or value not in READINGS:
        raise bad("reading", "must be exact or shortest")
    return READINGS[value]


def int_of(name: str, value: Any, bounds: tuple[int, int]) -> int:
    low, high = bounds
    if type(value) is not int and not (isinstance(value, int) and not isinstance(value, bool)):
        raise bad(name, f"must be an integer from {low} to {high}")
    if not low <= value <= high:
        raise bad(name, f"must be an integer from {low} to {high}")
    return value


def family(name: str, value: Any, f32: bool) -> str:
    """The kind of a number: float, int, fraction or decimal."""
    if isinstance(value, bool):
        raise bad(name, "must be a number")
    if isinstance(value, float):
        return "float"
    if isinstance(value, int):
        return "int"
    if not f32 and isinstance(value, Fraction):
        return "fraction"
    if not f32 and isinstance(value, Decimal):
        return "decimal"
    raise bad(name, "must be a number")


def combine(first: str, second: str) -> str | None:
    """The kind of the result for two inputs, or None when they cannot mix."""
    kinds = {first, second}
    if "float" in kinds:
        return "float" if kinds <= {"float", "int"} else None
    for kind in ("fraction", "decimal"):
        if kind in kinds:
            return kind if kinds <= {kind, "int"} else None
    return "int"


def as_float(name: str, value: Any, f32: bool) -> float:
    try:
        number = float(value)
    except OverflowError:
        raise bad(name, "must fit in a float") from None
    if f32:
        try:
            return float(struct.unpack("f", struct.pack("f", number))[0])
        except OverflowError:
            return math.copysign(math.inf, number)
    return number


# ---- integer helpers -----------------------------------------------------------------


def text_of(number: int) -> str:
    """Decimal text of an integer, also above the limit of ``str`` for big integers."""
    try:
        return str(number)
    except ValueError:
        high, low = divmod(number, 10**2000)
        return text_of(high) + text_of(low).zfill(2000)


def ge_pow10(num: int, den: int, exponent: int) -> bool:
    if exponent >= 0:
        return bool(num >= den * 10**exponent)
    return bool(num * 10**-exponent >= den)


def floor_log10(num: int, den: int) -> int:
    """The integer e with 10**e <= num/den < 10**(e+1), for num > 0."""
    e = ((num.bit_length() - den.bit_length()) * 30103) // 100000
    while not ge_pow10(num, den, e):
        e -= 1
    while ge_pow10(num, den, e + 1):
        e += 1
    return e


def increments(mode: int, negative: bool, odd: bool, half: int, zero: bool) -> bool:
    """The rule of ``Mode::increments`` in the Rust crate."""
    if mode == 0:
        return half > 0 or (half == 0 and odd)
    if mode == 1:
        return half >= 0
    if mode == 2:
        return half > 0
    if mode == 3:
        return not zero
    if mode == 4:
        return False
    if mode == 5:
        return not zero and not negative
    return not zero and negative


def divide(num: int, den: int, mode: int, negative: bool) -> int:
    """The quotient of two integers, rounded with the mode (the sign is given apart)."""
    quotient, rest = divmod(num, den)
    twice = 2 * rest
    half = (twice > den) - (twice < den)
    if increments(mode, negative, quotient & 1 == 1, half, rest == 0):
        quotient += 1
    return quotient


# ---- binary floats -------------------------------------------------------------------


def to_float(num: int, den: int, f32: bool) -> float | None:
    """The float nearest to num/den (ties to even), or None when it is too large."""
    if num == 0:
        return 0.0
    if not f32:
        try:
            return num / den  # the true division of integers is correctly rounded
        except OverflowError:
            return None
    bits, lowest, top = _F32
    e = max(num.bit_length() - den.bit_length() - bits, lowest)
    while True:
        divisor = den << e if e >= 0 else den
        quotient, rest = divmod(num if e >= 0 else num << -e, divisor)
        if quotient >> bits:
            e += 1
        elif quotient >> (bits - 1) == 0 and e > lowest:
            e -= 1
        else:
            break
    twice = 2 * rest
    if twice > divisor or (twice == divisor and quotient & 1):
        quotient += 1
    if quotient >> bits:
        quotient >>= 1
        e += 1
    if quotient.bit_length() + e > top:
        return None
    return math.ldexp(quotient, e)


def float_ratio(size: float, f32: bool, shortest: bool) -> Ratio:
    """The value of a positive finite float, or of its shortest decimal text."""
    if not shortest:
        return size.as_integer_ratio()
    if not f32:
        # The shortest text of a 64-bit float is its repr (also parsed by tests with our own search).
        mantissa_text, _, exponent_text = repr(size).partition("e")
        whole, _, fraction = mantissa_text.partition(".")
        power = int(exponent_text or "0") - len(fraction)
        digits = int(whole + fraction)
        x_num, x_den = size.as_integer_ratio()
        # repr takes the even digit on a tie; the Rust text takes the larger one when it also reads back.
        scale = 10**power if power >= 0 else 1
        low = 10**-power if power < 0 else 1
        if x_num * 2 * low == (2 * digits + 1) * scale * x_den:
            up = digits + 1
            if (up * scale / low if power < 0 else up * scale) == size:
                digits = up
        return (digits * 10**power, 1) if power >= 0 else (digits, 10**-power)
    bits, lowest, _ = _F32
    mantissa, exponent = math.frexp(size)
    m = int(math.ldexp(mantissa, bits))
    e = exponent - bits
    if e < lowest:
        m >>= lowest - e
        e = lowest
    digits, power = shortest_digits(m, e, bits, lowest)
    return (digits * 10**power, 1) if power >= 0 else (digits, 10**-power)


def shortest_digits(m: int, e: int, bits: int, lowest: int) -> tuple[int, int]:
    """The shortest decimal digits M, E that read back as m*2**e; the nearest of them."""
    value = Fraction(m) * Fraction(2) ** e
    unit = Fraction(2) ** e
    below = unit / 2
    if m == 1 << (bits - 1) and e > lowest:
        below = unit / 4
    low, high = value - below, value + unit / 2
    closed = m % 2 == 0
    top = floor_log10(value.numerator, value.denominator)

    def inside(c: Fraction) -> bool:
        return (low <= c <= high) if closed else (low < c < high)

    def best(n: int) -> int | None:
        power = top + 1 - n
        scale = Fraction(10) ** power
        floor_n = value // scale
        found = [c for c in (floor_n, floor_n + 1) if inside(c * scale)]
        if not found:
            return None
        return min(found, key=lambda c: (abs(c * scale - value), -c))

    first, last = 1, 18
    while first < last:  # the smallest count of digits that has a candidate
        middle = (first + last) // 2
        if best(middle) is None:
            first = middle + 1
        else:
            last = middle
    digits = best(first)
    assert digits is not None
    power = top + 1 - first
    while digits % 10 == 0:
        digits //= 10
        power += 1
    return digits, power


# ---- values in and out ---------------------------------------------------------------


class Value:
    """The absolute size as a ratio, the sign, and what the result must look like."""

    __slots__ = ("den", "kind", "negative", "num", "original")

    def __init__(self, kind: str, negative: bool, num: int, den: int, original: Any) -> None:
        self.kind = kind
        self.negative = negative
        self.num = num
        self.den = den
        self.original = original


def read_exact(name: str, kind: str, value: Any, function: str) -> Value:
    """Read an int, Fraction or Decimal. A bad Decimal is an input error."""
    if kind == "int":
        return Value(kind, value < 0, abs(value), 1, value)
    if kind == "fraction":
        return Value(kind, value < 0, abs(value.numerator), value.denominator, value)
    if not value.is_finite():
        raise bad(name, "must be finite")
    if abs(value.adjusted()) > _EXPAND_LIMIT or abs(value.as_tuple().exponent) > _EXPAND_LIMIT:
        raise overflow(function)
    num, den = abs(value).as_integer_ratio()
    return Value(kind, value.is_signed(), num, den, value)


def read_float(name: str, value: float, f32: bool, shortest: bool) -> Value:
    if not math.isfinite(value):
        raise bad(name, "must be finite")
    if value == 0.0:
        return Value("float", math.copysign(1.0, value) < 0, 0, 1, value)
    num, den = float_ratio(abs(value), f32, shortest)
    return Value("float", value < 0, num, den, value)


def decimal_of(negative: bool, num: int, den: int) -> Decimal:
    """The exact Decimal of a ratio whose denominator divides a power of ten."""
    divisor = den // math.gcd(num, den)
    twos = fives = 0
    while divisor % 2 == 0:
        divisor //= 2
        twos += 1
    while divisor % 5 == 0:
        divisor //= 5
        fives += 1
    places = max(twos, fives)
    digits = num * 10**places // den
    return Decimal((int(negative), tuple(int(c) for c in text_of(digits)), -places))


def emit(value: Value, num: int, den: int, f32: bool, function: str) -> Any:
    """Build the result in the type of the input from the absolute size num/den."""
    negative = value.negative
    kind = value.kind
    if kind == "float":
        size = to_float(num, den, f32)
        if size is None:
            raise overflow(function)
        return -size if negative else size
    if kind == "int":
        size_int = num // den
        return -size_int if negative else size_int
    if kind == "fraction":
        return Fraction(-num if negative else num, den)
    return decimal_of(negative, num, den)


def unit_ratio(units: int, exponent: int) -> Ratio:
    """The ratio of units * 10**exponent."""
    return (units * 10**exponent, 1) if exponent >= 0 else (units, 10**-exponent)


def round_at(value: Value, exponent: int, mode: int) -> Ratio:
    """Round the size to a multiple of 10**exponent."""
    num, den = value.num, value.den
    if exponent >= 0:
        den *= 10**exponent
    else:
        num *= 10**-exponent
    return unit_ratio(divide(num, den, mode, value.negative), exponent)


def unchanged_exact(value: Value, exponent: int) -> bool:
    """True when an int or Decimal has no digit right of 10**exponent (nothing to round)."""
    if value.kind == "int":
        return exponent <= 0
    if value.kind == "decimal":
        return bool(exponent <= value.original.as_tuple().exponent)
    return False


# ---- the functions -------------------------------------------------------------------


def one_value(name: str, x: Any, f32: bool, shortest: bool, function: str) -> Value:
    kind = family(name, x, f32)
    if kind == "float" or (f32 and kind == "int"):
        return read_float(name, as_float(name, x, f32), f32, shortest)
    return read_exact(name, kind, x, function)


def pair(x: Any, step: Any, f32: bool) -> str:
    """The kind of the result of two numbers (x is checked first)."""
    kx, ks = family("x", x, f32), family("step", step, f32)
    kind = combine(kx, ks)
    if kind is None:
        raise bad("step", "must be a number of the same kind as x")
    return kind


def with_kind(name: str, x: Any, kind: str, f32: bool, shortest: bool, function: str) -> Value:
    if kind == "float":
        return read_float(name, as_float(name, x, f32), f32, shortest)
    value = read_exact(name, family(name, x, f32), x, function)
    value.kind = kind
    return value


def do_decimals(x: Any, decimals: Any, mode: Any, reading: Any, f32: bool) -> Any:
    function = "round_decimals"
    family("x", x, f32)
    places = int_of("decimals", decimals, I32)
    m, r = mode_of(mode), reading_of(reading)
    v = one_value("x", x, f32, r == 1, function)
    if not -MAX_DECIMALS <= places <= MAX_DECIMALS:
        raise bad("decimals", "must be from -1100 to 1100")
    if v.num == 0 or unchanged_exact(v, -places):
        return v.original
    num, den = round_at(v, -places, m)
    return emit(v, num, den, f32, function)


def do_significant(x: Any, figures: Any, mode: Any, reading: Any, f32: bool) -> Any:
    function = "round_significant"
    family("x", x, f32)
    count = int_of("figures", figures, U32)
    m, r = mode_of(mode), reading_of(reading)
    v = one_value("x", x, f32, r == 1, function)
    if count == 0:
        raise bad("figures", "must be positive")
    if v.num == 0:
        return v.original
    exponent = floor_log10(v.num, v.den) - count + 1
    if unchanged_exact(v, exponent) or (count > 1500 and v.kind == "float"):
        return v.original
    if count > _EXPAND_LIMIT and not (v.den == 1 and exponent >= 0):
        raise overflow(function)
    num, den = round_at(v, exponent, m)
    return emit(v, num, den, f32, function)


def do_multiple(x: Any, step: Any, mode: Any, reading: Any, f32: bool) -> Any:
    function = "round_to_multiple"
    kind = pair(x, step, f32)
    kind = "float" if f32 else kind
    m, r = mode_of(mode), reading_of(reading)
    v = with_kind("x", x, kind, f32, r == 1, function)
    if kind == "float":
        s = as_float("step", step, f32)
        if not math.isfinite(s) or s <= 0.0:
            raise bad("step", "must be finite and greater than zero")
        sv = read_float("step", s, f32, r == 1)
    else:
        sv = read_exact("step", family("step", step, f32), step, function)
        if sv.num == 0 or sv.negative:
            raise bad("step", "must be finite and greater than zero")
    if v.num == 0:
        return emit(v, 0, 1, f32, function)
    quotient = divide(v.num * sv.den, v.den * sv.num, m, v.negative)
    return emit(v, quotient * sv.num, sv.den, f32, function)


def digits_of(num: int, places: int) -> str:
    text = text_of(num).rjust(places + 1, "0")
    return text[: len(text) - places] + ("." + text[len(text) - places :] if places else "")


def do_write(x: Any, decimals: Any, mode: Any, reading: Any, f32: bool, scientific: bool) -> str:
    function = "write_scientific" if scientific else "write_fixed"
    family("x", x, f32)
    places = int_of("decimals", decimals, U32)
    m, r = mode_of(mode), reading_of(reading)
    v = one_value("x", x, f32, r == 1, function)
    if places > MAX_DECIMALS:
        raise bad("decimals", "must be at most 1100")
    sign = "-" if v.negative else ""
    if not scientific:
        num, den = round_at(v, -places, m)
        units = num * 10**places // den
        return sign + digits_of(units, places)
    if v.num == 0:
        return sign + digits_of(0, places) + "e0"
    top = floor_log10(v.num, v.den)
    num, den = round_at(v, top - places, m)
    units = num * 10 ** (places - top) // den if places - top >= 0 else num // (den * 10 ** (top - places))
    if units >= 10 ** (places + 1):
        units = 10**places
        top += 1
    text = text_of(units)
    return sign + text[0] + ("." + text[1:] if places else "") + f"e{top}"


def do_divide(a: Any, b: Any, mode: Any) -> int:
    av, bv, m = int_of("a", a, I64), int_of("b", b, I64), mode_of(mode)
    if bv == 0:
        raise bad("b", "must not be zero")
    negative = (av < 0) != (bv < 0)
    quotient = divide(abs(av), abs(bv), m, negative)
    result = -quotient if negative else quotient
    if not I64[0] <= result <= I64[1]:
        raise overflow("divide_rounded")
    return result
