//! Decimal text of a rounded float, fixed or scientific.

use core::fmt::Write;

use crate::decimals::Digits;
use crate::{Error, Float, MAX_DECIMALS, Mode, Reading};

/// Checks the arguments and makes the digits of `|x|`.
fn prepare<T: Float>(x: T, decimals: u32, reading: Reading) -> Result<Digits, Error> {
    if !x.is_finite() {
        return Err(Error::InvalidInput {
            name: "x",
            reason: "must be finite",
        });
    }
    if i64::from(decimals) > i64::from(MAX_DECIMALS) {
        return Err(Error::InvalidInput {
            name: "decimals",
            reason: "must be at most 1100",
        });
    }
    Digits::of(x.abs(), reading).map_err(|_| Error::Overflow { function: "format" })
}

/// Writes `count` zeros.
fn zeros<W: Write>(out: &mut W, count: usize) -> Result<(), Error> {
    for _ in 0..count {
        out.write_char('0').map_err(|_| Error::Write)?;
    }
    Ok(())
}

/// Writes the digits `text[from..to]` that exist (ASCII), then zeros up to `width` characters.
fn digits<W: Write>(
    out: &mut W,
    digits: &Digits,
    from: usize,
    to: usize,
    width: usize,
) -> Result<(), Error> {
    let end = to.min(digits.len);
    let part = digits.text.get(from..end).unwrap_or(&[]);
    let text = core::str::from_utf8(part).map_err(|_| Error::Write)?;
    out.write_str(text).map_err(|_| Error::Write)?;
    zeros(out, width.saturating_sub(text.len()))
}

/// Writes `x` rounded to `decimals` places after the point, as fixed decimal text with trailing
/// zeros: 1.5 with two places is `1.50`. The text is the exact result of one rounding, and the
/// sign stays, also for `-0.00`. With 0 places there is no point.
///
/// # Errors
/// [`Error::InvalidInput`] when `x` is not finite or `decimals` is more than
/// [`MAX_DECIMALS`], [`Error::Overflow`] when the digits do not fit the internal buffer and
/// [`Error::Write`] when `out` reports an error. In the last case part of the text can be in
/// `out`; in the first two cases `out` is unchanged.
///
/// # Examples
/// ```
/// use ricemath_rounding::{Mode, Reading, write_fixed};
/// let mut text = String::new();
/// write_fixed(2.675, 2, Mode::HalfUp, Reading::Exact, &mut text).unwrap();
/// assert_eq!(text, "2.67");
/// text.clear();
/// write_fixed(1.5, 2, Mode::HalfEven, Reading::Exact, &mut text).unwrap();
/// assert_eq!(text, "1.50");
/// text.clear();
/// write_fixed(-0.004, 2, Mode::HalfEven, Reading::Exact, &mut text).unwrap();
/// assert_eq!(text, "-0.00");
/// ```
pub fn write_fixed<T: Float, W: Write>(
    x: T,
    decimals: u32,
    mode: Mode,
    reading: Reading,
    out: &mut W,
) -> Result<(), Error> {
    let mut d = prepare(x, decimals, reading)?;
    let places = usize::try_from(decimals).map_err(|_| Error::Overflow {
        function: "write_fixed",
    })?;
    let point = d.point.unwrap_or(d.len);
    let cut = point + places;
    d.round_at(x.is_negative(), cut, mode);
    if x.is_negative() {
        out.write_char('-').map_err(|_| Error::Write)?;
    }
    // Skip the leading zeros, keep one digit.
    let first = d
        .text
        .iter()
        .take(point)
        .position(|&c| c != b'0')
        .unwrap_or_else(|| point.saturating_sub(1));
    digits(out, &d, first, point, point - first)?;
    if places > 0 {
        out.write_char('.').map_err(|_| Error::Write)?;
        digits(out, &d, point, cut, places)?;
    }
    Ok(())
}

/// Writes `x` rounded to `decimals` places after the first digit, as scientific text with
/// trailing zeros and no plus sign or leading zeros in the exponent: 1.5 with two places is
/// `1.50e0`, and 0.05 with no place is `5e-2`. The text is the exact result of one rounding, and
/// the sign stays. Zero is `0e0`, `0.00e0` and so on.
///
/// # Errors
/// The same as [`write_fixed`].
///
/// # Examples
/// ```
/// use ricemath_rounding::{Mode, Reading, write_scientific};
/// let mut text = String::new();
/// write_scientific(1234.5, 2, Mode::HalfEven, Reading::Exact, &mut text).unwrap();
/// assert_eq!(text, "1.23e3");
/// text.clear();
/// write_scientific(9.99, 1, Mode::HalfUp, Reading::Exact, &mut text).unwrap();
/// assert_eq!(text, "1.0e1");
/// ```
pub fn write_scientific<T: Float, W: Write>(
    x: T,
    decimals: u32,
    mode: Mode,
    reading: Reading,
    out: &mut W,
) -> Result<(), Error> {
    let mut d = prepare(x, decimals, reading)?;
    let places = usize::try_from(decimals).map_err(|_| Error::Overflow {
        function: "write_scientific",
    })?;
    let point = d.point.unwrap_or(d.len);
    let negative = x.is_negative();
    let start = d.significant_start();
    let (mut first, exponent) = match start {
        Some((first, _)) => (
            first,
            i64::try_from(point).unwrap_or(0) - i64::try_from(first).unwrap_or(0) - 1,
        ),
        None => (0, 0),
    };
    let mut exponent = exponent;
    let mut carried = false;
    if start.is_some() {
        d.round_at(negative, first + places + 1, mode);
        if first > 0 && d.text.get(first - 1).is_some_and(|&c| c != b'0') {
            first -= 1;
            exponent += 1;
            carried = true;
        }
    }
    if negative {
        out.write_char('-').map_err(|_| Error::Write)?;
    }
    if start.is_none() || carried {
        out.write_char(if start.is_none() { '0' } else { '1' })
            .map_err(|_| Error::Write)?;
        if places > 0 {
            out.write_char('.').map_err(|_| Error::Write)?;
            zeros(out, places)?;
        }
    } else {
        digits(out, &d, first, first + 1, 1)?;
        if places > 0 {
            out.write_char('.').map_err(|_| Error::Write)?;
            digits(out, &d, first + 1, first + 1 + places, places)?;
        }
    }
    write!(out, "e{exponent}").map_err(|_| Error::Write)
}
