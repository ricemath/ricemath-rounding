//! Rounding to a number of decimal places.

use core::cmp::Ordering;
use core::fmt::{self, Write};

use crate::{Error, Float, Mode, Reading};

/// The largest number of decimal places, to the right or to the left of the point.
pub const MAX_DECIMALS: i32 = 1100;

/// Room for one pad digit, 309 integer digits, 1074 fraction digits and an exponent.
const SIZE: usize = 1400;

/// Decimal digits of a value (ASCII), with the place of the decimal point.
pub(crate) struct Digits {
    text: [u8; SIZE],
    len: usize,
    point: Option<usize>,
}

impl Write for Digits {
    fn write_str(&mut self, part: &str) -> fmt::Result {
        for &byte in part.as_bytes() {
            if byte == b'.' {
                self.point = Some(self.len);
            } else {
                *self.text.get_mut(self.len).ok_or(fmt::Error)? = byte;
                self.len += 1;
            }
        }
        Ok(())
    }
}

impl Digits {
    /// The digits of `size` (not negative) with one 0 in front, for a carry.
    pub(crate) fn of<T: Float>(size: T, reading: Reading) -> Result<Self, fmt::Error> {
        let mut digits = Self {
            text: [0; SIZE],
            len: 0,
            point: None,
        };
        digits.write_str("0")?;
        match reading {
            Reading::Exact => write!(digits, "{size:.1074}")?,
            Reading::Shortest => write!(digits, "{size}")?,
        }
        Ok(digits)
    }

    /// The dropped part (from the digit `cut`) against one half, and whether it is 0.
    fn dropped(&self, cut: usize) -> (Ordering, bool) {
        let mut tail = self.text.iter().take(self.len).skip(cut);
        let first = tail.next().copied().unwrap_or(b'0');
        let rest = tail.any(|&d| d != b'0');
        let half = match first.cmp(&b'5') {
            Ordering::Equal if rest => Ordering::Greater,
            other => other,
        };
        (half, first == b'0' && !rest)
    }

    /// Adds 1 to the number that the first `cut` digits make.
    fn increment(&mut self, cut: usize) {
        for digit in self.text.iter_mut().take(cut).rev() {
            if *digit == b'9' {
                *digit = b'0';
            } else {
                *digit += 1;
                return;
            }
        }
    }

    /// The first nonzero digit and the place of the decimal point.
    pub(crate) fn significant_start(&self) -> Option<(usize, usize)> {
        self.text
            .iter()
            .take(self.len)
            .position(|&digit| digit != b'0')
            .map(|first| (first, self.point.unwrap_or(self.len)))
    }

    /// Rounds the kept prefix and converts it to a float with the given exponent.
    pub(crate) fn round<T: Float>(
        mut self,
        x: T,
        cut: Option<usize>,
        exponent: i32,
        mode: Mode,
        function: &'static str,
    ) -> Result<T, Error> {
        let overflow = Error::Overflow { function };
        if cut.is_some_and(|c| c >= self.len) {
            return Ok(x);
        }
        // With no digit kept, the dropped part starts with a 0: it is less than one half.
        let (half, zero) =
            cut.map_or_else(|| (Ordering::Less, self.dropped(0).1), |c| self.dropped(c));
        let kept = cut.unwrap_or(0);
        let last = kept.checked_sub(1).and_then(|i| self.text.get(i));
        let odd = last.is_some_and(|d| d % 2 == 1);
        if kept == 0 {
            self.text = [b'0'; SIZE];
        }
        let kept = kept.max(1);
        if mode.increments(x.is_negative(), odd, half, zero) {
            self.increment(kept);
        }
        self.len = kept;
        write!(self, "e{exponent}").map_err(|_| overflow)?;
        let text = self.text.get(..self.len).ok_or(overflow)?;
        let text = core::str::from_utf8(text).map_err(|_| overflow)?;
        let size = T::parse(text).filter(|v| v.is_finite()).ok_or(overflow)?;
        Ok(if x.is_negative() { size.negate() } else { size })
    }
}

/// Rounds `x` to a chosen number of decimal places. Use it for a price, a measurement or any
/// value with a fixed number of digits after the point.
///
/// The function rounds `x` to `decimals` places after the decimal point. A negative `decimals` rounds to
/// tens (-1), hundreds (-2) and so on. The result is the float nearest to the exact decimal
/// result, and it keeps the sign of `x` when it is 0.
///
/// # How it fits
/// Use [`round_significant`](crate::round_significant) to count digits and not places, and
/// [`round_to_multiple`](crate::round_to_multiple) for a step that is not a power of ten. To show
/// the result as text, use [`write_fixed`](crate::write_fixed). The rule of rounding is
/// [rounding](https://en.wikipedia.org/wiki/Rounding); the [`Mode`] and the [`Reading`] choose
/// the details.
///
/// # Errors
/// [`Error::InvalidInput`] when `x` is not finite or `decimals` is outside
/// `-`[`MAX_DECIMALS`]`..=`[`MAX_DECIMALS`], and [`Error::Overflow`] when the result is not
/// finite.
///
/// # Number type
/// It works in the caller's number type `T`, with no formula that uses f64 coefficients, and it rounds once.
///
/// # References
/// Method: `docs/methods/decimals.md#round_decimals`.
/// Sources: Rounding (not read); decimal: Decimal fixed-point and floating-point arithmetic (documentation) (not read).
/// Status: in the gap list: the source is not read, so the method is not yet backed.
///
/// # Examples
/// ```
/// use ricemath_rounding::{Mode, Reading, round_decimals};
/// // 2.675 is stored as 2.67499999999999982236431605997495353221893310546875.
/// assert_eq!(round_decimals(2.675, 2, Mode::HalfUp, Reading::Exact), Ok(2.67));
/// assert_eq!(round_decimals(2.675, 2, Mode::HalfUp, Reading::Shortest), Ok(2.68));
/// assert_eq!(round_decimals(1250.0, -2, Mode::HalfEven, Reading::Exact), Ok(1200.0));
/// ```
pub fn round_decimals<T: Float>(
    x: T,
    decimals: i32,
    mode: Mode,
    reading: Reading,
) -> Result<T, Error> {
    if !x.is_finite() {
        return Err(Error::InvalidInput {
            name: "x",
            reason: "must be finite",
        });
    }
    if !(-MAX_DECIMALS..=MAX_DECIMALS).contains(&decimals) {
        return Err(Error::InvalidInput {
            name: "decimals",
            reason: "must be from -1100 to 1100",
        });
    }
    let overflow = Error::Overflow {
        function: "round_decimals",
    };
    let digits = Digits::of(x.abs(), reading).map_err(|_| overflow)?;
    let point = digits.point.unwrap_or(digits.len);
    let places = usize::try_from(decimals.unsigned_abs()).map_err(|_| overflow)?;
    let cut = if decimals >= 0 {
        Some(point + places)
    } else {
        point.checked_sub(places)
    };
    digits.round(x, cut, -decimals, mode, "round_decimals")
}
