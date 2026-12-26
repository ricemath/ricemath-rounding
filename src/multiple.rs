//! Rounding to a multiple of a step, and integer division with a rounding mode.

use core::cmp::Ordering;
use core::fmt::{self, Write};

use crate::{Error, Float, Mode, Reading};

/// Number of 32-bit limbs of the fixed integer.
const LIMBS: usize = 192;
/// Room for the decimal digits of the fixed integer.
const DIGITS: usize = 1900;

/// An unsigned integer of 6144 bits in a fixed buffer. An operation that needs more bits gives `None`.
#[derive(Clone)]
struct Big {
    limbs: [u32; LIMBS],
}

impl Big {
    fn from_u64(value: u64) -> Self {
        let mut big = Self { limbs: [0; LIMBS] };
        for (i, limb) in big.limbs.iter_mut().take(2).enumerate() {
            *limb = u32::try_from((value >> (32 * i)) & 0xFFFF_FFFF).unwrap_or(0);
        }
        big
    }

    fn is_zero(&self) -> bool {
        self.limbs.iter().all(|&l| l == 0)
    }

    /// The number of limbs up to the highest nonzero one.
    fn top(&self) -> usize {
        self.limbs
            .iter()
            .rposition(|&l| l != 0)
            .map_or(0, |i| i + 1)
    }

    fn bit_len(&self) -> usize {
        let top = self.top();
        let high = top
            .checked_sub(1)
            .and_then(|i| self.limbs.get(i))
            .map_or(0, |l| 32 - l.leading_zeros() as usize);
        top.saturating_sub(1) * 32 + high
    }

    fn bit(&self, index: usize) -> bool {
        self.limbs
            .get(index / 32)
            .is_some_and(|l| (l >> (index % 32)) & 1 == 1)
    }

    fn set_bit(&mut self, index: usize) {
        if let Some(l) = self.limbs.get_mut(index / 32) {
            *l |= 1 << (index % 32);
        }
    }

    fn shl(&mut self, count: usize) -> Option<()> {
        if self.is_zero() {
            return Some(());
        }
        if self.bit_len().checked_add(count)? > LIMBS * 32 {
            return None;
        }
        let (words, bits) = (count / 32, count % 32);
        let old = self.limbs;
        for (i, limb) in self.limbs.iter_mut().enumerate() {
            let at = |back: usize| {
                i.checked_sub(back)
                    .and_then(|j| old.get(j))
                    .copied()
                    .unwrap_or(0)
            };
            *limb = if bits == 0 {
                at(words)
            } else {
                (at(words) << bits) | (at(words + 1) >> (32 - bits))
            };
        }
        Some(())
    }

    fn mul_u64(&mut self, factor: u64) -> Option<()> {
        let mut carry: u128 = 0;
        for limb in &mut self.limbs {
            let cur = u128::from(*limb) * u128::from(factor) + carry;
            *limb = u32::try_from(cur & 0xFFFF_FFFF).unwrap_or(0);
            carry = cur >> 32;
        }
        (carry == 0).then_some(())
    }

    /// Multiplies by `base` to the power `count`; `base` is 5 or 10.
    fn mul_pow(&mut self, base: u64, count: usize) -> Option<()> {
        let step: u32 = if base == 5 { 13 } else { 9 };
        let chunk = base.pow(step);
        let mut left = count;
        while left >= step as usize {
            self.mul_u64(chunk)?;
            left -= step as usize;
        }
        self.mul_u64(base.pow(u32::try_from(left).ok()?))
    }

    fn add_one(&mut self) -> Option<()> {
        for limb in &mut self.limbs {
            let (sum, wrapped) = limb.overflowing_add(1);
            *limb = sum;
            if !wrapped {
                return Some(());
            }
        }
        None
    }

    /// Compares the first `k` limbs.
    fn compare(&self, other: &Self, k: usize) -> Ordering {
        let a = self.limbs.iter().take(k).rev();
        let b = other.limbs.iter().take(k).rev();
        a.cmp(b)
    }

    /// Subtracts `other` from the first `k` limbs; `other` is not greater.
    fn sub(&mut self, other: &Self, k: usize) {
        let mut borrow = false;
        for (l, &o) in self.limbs.iter_mut().zip(other.limbs.iter()).take(k) {
            let (d1, b1) = l.overflowing_sub(o);
            let (d2, b2) = d1.overflowing_sub(u32::from(borrow));
            *l = d2;
            borrow = b1 || b2;
        }
    }

    /// Doubles the first `k` limbs and adds `bit`.
    fn double_in(&mut self, bit: bool, k: usize) {
        let mut carry = u32::from(bit);
        for l in self.limbs.iter_mut().take(k) {
            let next = *l >> 31;
            *l = (*l << 1) | carry;
            carry = next;
        }
    }

    fn div_small(&mut self, divisor: u32) -> u32 {
        let mut rest: u64 = 0;
        for limb in self.limbs.iter_mut().rev() {
            let cur = (rest << 32) | u64::from(*limb);
            *limb = u32::try_from(cur / u64::from(divisor)).unwrap_or(0);
            rest = cur % u64::from(divisor);
        }
        u32::try_from(rest).unwrap_or(0)
    }

    /// Quotient and remainder; `divisor` is not zero and `k` limbs hold twice the divisor.
    fn divmod(&self, divisor: &Self, k: usize) -> (Self, Self) {
        let mut quotient = Self { limbs: [0; LIMBS] };
        let mut rest = Self { limbs: [0; LIMBS] };
        for i in (0..self.bit_len()).rev() {
            rest.double_in(self.bit(i), k);
            if rest.compare(divisor, k) != Ordering::Less {
                rest.sub(divisor, k);
                quotient.set_bit(i);
            }
        }
        (quotient, rest)
    }
}

/// A text buffer that fails when it is full.
struct Text {
    bytes: [u8; DIGITS + 16],
    len: usize,
}

impl Write for Text {
    fn write_str(&mut self, part: &str) -> fmt::Result {
        let end = self.len + part.len();
        self.bytes
            .get_mut(self.len..end)
            .ok_or(fmt::Error)?
            .copy_from_slice(part.as_bytes());
        self.len = end;
        Ok(())
    }
}

impl Text {
    fn new() -> Self {
        Self {
            bytes: [0; DIGITS + 16],
            len: 0,
        }
    }

    fn text(&self) -> Option<&str> {
        core::str::from_utf8(self.bytes.get(..self.len)?).ok()
    }
}

/// A float size as `mantissa * base^exponent`, with base 2 (exact) or 10 (shortest).
struct Parts {
    mantissa: u64,
    exponent: i32,
}

/// Splits a positive finite float. `None` when a buffer is too small.
fn split<T: Float>(x: T, reading: Reading) -> Option<Parts> {
    match reading {
        Reading::Exact => {
            // 1074 fraction places hold every bit of either supported float size.
            // Parse the exact text as f64 so an f32 widens without a decimal rounding.
            let mut text = Text::new();
            write!(text, "{x:.1074}").ok()?;
            let bits = text.text()?.parse::<f64>().ok()?.to_bits();
            let field = i32::try_from((bits >> 52) & 0x7ff).ok()?;
            let fraction = bits & ((1 << 52) - 1);
            Some(if field == 0 {
                Parts {
                    mantissa: fraction,
                    exponent: -1074,
                }
            } else {
                Parts {
                    mantissa: fraction | (1 << 52),
                    exponent: field - 1075,
                }
            })
        }
        Reading::Shortest => {
            let mut text = Text::new();
            write!(text, "{x}").ok()?;
            let bytes = text.bytes.get(..text.len)?;
            let digits = || bytes.iter().filter(|b| b.is_ascii_digit());
            let point = bytes.iter().position(|&b| b == b'.').unwrap_or(bytes.len());
            let first = digits().position(|&b| b != b'0')?;
            let from_end = digits().rev().position(|&b| b != b'0')?;
            let last = digits().count().checked_sub(from_end + 1)?;
            let mut mantissa: u64 = 0;
            for &b in digits().skip(first).take(last + 1 - first) {
                mantissa = mantissa.checked_mul(10)?.checked_add(u64::from(b - b'0'))?;
            }
            Some(Parts {
                mantissa,
                exponent: i32::try_from(point).ok()? - i32::try_from(last + 1).ok()?,
            })
        }
    }
}

/// The nearest float to the rounded multiple of the sizes. `None` when a buffer is too small
/// or when the result is not finite.
fn multiple_of<T: Float>(x: T, step: T, mode: Mode, reading: Reading) -> Option<T> {
    let exact = reading == Reading::Exact;
    let a = split(x.abs(), reading)?;
    let s = split(step, reading)?;
    let mut top = Big::from_u64(a.mantissa);
    let mut bottom = Big::from_u64(s.mantissa);
    let gap = a.exponent.checked_sub(s.exponent)?;
    let count = usize::try_from(gap.unsigned_abs()).ok()?;
    let scaled = if gap >= 0 { &mut top } else { &mut bottom };
    if exact {
        scaled.shl(count)?;
    } else {
        scaled.mul_pow(10, count)?;
    }
    let k = bottom.top() + 1;
    let (mut quotient, rest) = top.divmod(&bottom, k);
    let zero = rest.is_zero();
    let mut twice = rest;
    twice.double_in(false, k);
    let half = twice.compare(&bottom, k);
    if mode.increments(x.is_negative(), quotient.bit(0), half, zero) {
        quotient.add_one()?;
    }
    quotient.mul_u64(s.mantissa)?;
    let mut shift = s.exponent;
    if exact {
        if shift >= 0 {
            quotient.shl(usize::try_from(shift).ok()?)?;
            shift = 0;
        } else {
            quotient.mul_pow(5, usize::try_from(shift.unsigned_abs()).ok()?)?;
        }
    }
    let mut out = Text::new();
    let mut tmp = [b'0'; DIGITS];
    let mut at = DIGITS;
    while !quotient.is_zero() {
        let mut chunk = quotient.div_small(1_000_000_000);
        for _ in 0..9 {
            at = at.checked_sub(1)?;
            *tmp.get_mut(at)? = b'0' + u8::try_from(chunk % 10).ok()?;
            chunk /= 10;
        }
    }
    let used = tmp.get(at..)?;
    let skip = used.iter().position(|&b| b != b'0').unwrap_or(used.len());
    let digits = used.get(skip..)?;
    out.write_str(if digits.is_empty() {
        "0"
    } else {
        core::str::from_utf8(digits).ok()?
    })
    .ok()?;
    write!(out, "e{shift}").ok()?;
    T::parse(out.text()?).filter(|v| v.is_finite())
}

/// Rounds `x` to the nearest multiple of `step`. Use it to snap a value to a step such as 0.25
/// or 0.05.
///
/// The function rounds `x` to a multiple of `step` with `mode` and `reading`.
///
/// The quotient `x / step` is a ratio of two decimal numbers: the exact binary values with
/// [`Reading::Exact`], the shortest decimal texts with [`Reading::Shortest`]. The mode
/// decides on that exact ratio with integer arithmetic on the digits, never with a float
/// division. The result is the float nearest to the exact multiple. Zero keeps the sign of `x`,
/// and so does a result that rounds to zero.
///
/// The integer work uses a fixed buffer of 6144 bits. Every finite `f32` and `f64` fits, so
/// this limit gives [`Error::Overflow`] only as a safeguard. The function also returns
/// [`Error::Overflow`] when the result is too large for the float type.
///
/// # Errors
/// [`Error::InvalidInput`] with the name `x` when `x` is not finite, and with the name `step`
/// when `step` is not finite or not greater than zero. [`Error::Overflow`] as above.
/// The function takes no caller buffer.
///
/// # How it fits
/// For a step that is a power of ten, [`round_decimals`](crate::round_decimals) does the same
/// work. For whole numbers use [`divide_rounded`]. The work is
/// [long division](https://en.wikipedia.org/wiki/Long_division) of big integers.
///
/// # Number type
/// It works in the caller's number type `T`, with no formula that uses f64 coefficients, and it rounds once.
///
/// # References
/// Method: `docs/methods/multiple.md#round_to_multiple`.
/// Sources: Long division (not read); decimal: Decimal fixed-point and floating-point arithmetic (documentation) (not read).
/// Status: in the gap list: the source is not read, so the method is not yet backed.
///
/// # Examples
/// ```
/// use ricemath_rounding::{Mode, Reading, round_to_multiple};
/// assert_eq!(round_to_multiple(7.5, 0.5, Mode::Floor, Reading::Exact), Ok(7.5));
/// assert_eq!(round_to_multiple(0.7, 0.25, Mode::Up, Reading::Exact), Ok(0.75));
/// assert_eq!(round_to_multiple(-2.5, 0.05, Mode::Ceiling, Reading::Exact), Ok(-2.45));
/// ```
pub fn round_to_multiple<T: Float>(
    x: T,
    step: T,
    mode: Mode,
    reading: Reading,
) -> Result<T, Error> {
    if !x.is_finite() {
        return Err(Error::InvalidInput {
            name: "x",
            reason: "must be finite",
        });
    }
    let overflow = Error::Overflow {
        function: "round_to_multiple",
    };
    let zero = T::parse("0").ok_or(overflow)?;
    if !step.is_finite() || step <= zero {
        return Err(Error::InvalidInput {
            name: "step",
            reason: "must be finite and greater than zero",
        });
    }
    if x.abs() <= zero {
        return Ok(x);
    }
    let size = multiple_of(x, step, mode, reading).ok_or(overflow)?;
    Ok(if x.is_negative() { size.negate() } else { size })
}

/// Divides `a` by `b` and rounds the quotient to a whole number with `mode`. Use it to split a
/// count without a float.
///
/// The decision uses the exact remainder. A tie is a remainder of exactly half of `b`.
/// `Up` goes away from zero, `Down` toward zero, `Ceiling` toward positive and `Floor`
/// toward negative infinity.
///
/// # Errors
/// [`Error::InvalidInput`] with the name `b` when `b` is zero. [`Error::Overflow`] when the
/// result does not fit in `i64`: only `i64::MIN / -1`. The function takes no caller buffer.
///
/// # How it fits
/// It is the whole-number partner of [`round_to_multiple`]. It uses the same [`Mode`] values as
/// [`round_decimals`](crate::round_decimals). The method is
/// [integer division](https://en.wikipedia.org/wiki/Euclidean_division) with a
/// chosen rounding of the quotient.
///
/// # Number type
/// It works in `i64` whole numbers and uses no float.
///
/// # References
/// Method: `docs/methods/multiple.md#divide_rounded`.
/// Sources: Euclidean division (not read); decimal: Decimal fixed-point and floating-point arithmetic (documentation) (not read).
/// Status: in the gap list: the source is not read, so the method is not yet backed.
///
/// # Examples
/// ```
/// use ricemath_rounding::{Error, Mode, divide_rounded};
/// assert_eq!(divide_rounded(7, 2, Mode::HalfEven), Ok(4));
/// assert_eq!(divide_rounded(-25, 10, Mode::HalfEven), Ok(-2));
/// assert_eq!(divide_rounded(-25, 3, Mode::Floor), Ok(-9));
/// assert_eq!(divide_rounded(15, -2, Mode::Ceiling), Ok(-7));
/// assert!(divide_rounded(1, 0, Mode::Up).is_err());
/// assert_eq!(divide_rounded(i64::MIN, 1, Mode::Up), Ok(i64::MIN));
/// assert!(matches!(divide_rounded(i64::MIN, -1, Mode::Up), Err(Error::Overflow { .. })));
/// ```
pub fn divide_rounded(a: i64, b: i64, mode: Mode) -> Result<i64, Error> {
    if b == 0 {
        return Err(Error::InvalidInput {
            name: "b",
            reason: "must not be zero",
        });
    }
    let overflow = Error::Overflow {
        function: "divide_rounded",
    };
    let negative = (a < 0) != (b < 0);
    let (size_a, size_b) = (a.unsigned_abs(), b.unsigned_abs());
    let (mut quotient, rest) = (size_a / size_b, size_a % size_b);
    // The rest is less than size_b, at most 2^63, so doubling it fits in u64.
    let half = (rest * 2).cmp(&size_b);
    if mode.increments(negative, quotient % 2 == 1, half, rest == 0) {
        quotient += 1;
    }
    let signed = i128::from(quotient);
    i64::try_from(if negative { -signed } else { signed }).map_err(|_| overflow)
}
