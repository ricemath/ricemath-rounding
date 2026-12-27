//! Rounding to a number of significant decimal digits.

use crate::decimals::Digits;
use crate::{Error, Float, Mode, Reading};

/// Rounds `x` to a chosen number of [significant figures](https://en.wikipedia.org/wiki/Significant_figures).
/// Use it when a result must keep only the digits that carry meaning.
///
/// The function rounds `x` to `figures` significant decimal digits with `mode` and `reading`.
/// Leading zeros do not count. The result is the float nearest to the decimal
/// result. Zero keeps its sign. A carry can add an integer digit.
/// Every positive `figures` is valid; excess precision leaves `x` unchanged.
/// With [`Reading::Exact`], a decimal result can become a nearby binary value.
/// A second rounding with the same arguments changes nothing with
/// [`Reading::Shortest`], with `HalfEven`, `HalfUp` or `HalfDown`, and when the result
/// is an exact decimal number. With [`Reading::Exact`] and a directed mode
/// (`Up`, `Down`, `Ceiling`, `Floor`) it can change the result, because the float nearest
/// to a decimal can be a little above or below it. Example: 1.25 to two figures
/// with `Down` gives 1.2. The float 1.2 is 1.1999999999999999556 in binary, so the
/// same call on it gives 1.1.
///
/// # How it fits
/// It counts digits where [`round_decimals`](crate::round_decimals) counts places. To write the
/// result in scientific notation, use [`write_scientific`](crate::write_scientific).
///
/// # Errors
/// Returns [`Error::InvalidInput`] with the argument name when `x` is not finite
/// or `figures` is zero. Returns [`Error::Overflow`] when the result is not finite.
/// This function takes no caller buffer.
///
/// # Number type
/// It works in the caller's number type `T`, with no formula that uses f64 coefficients, and it rounds once.
///
/// # References
/// Method: `docs/methods/figures.md#round_significant`.
/// Sources: Significant figures (not read); decimal: Decimal fixed-point and floating-point arithmetic (documentation) (not read).
/// Status: in the gap list: the source is not read, so the method is not yet backed.
///
/// # Examples
/// ```
/// use ricemath_rounding::{Mode, Reading, round_significant};
/// assert_eq!(round_significant(9.99, 2, Mode::HalfEven, Reading::Shortest), Ok(10.0));
/// assert_eq!(round_significant(0.0125, 2, Mode::HalfEven, Reading::Shortest), Ok(0.012));
/// assert_eq!(round_significant(1.25_f64, 2, Mode::Down, Reading::Exact), Ok(1.2));
/// assert_eq!(round_significant(1.2_f64, 2, Mode::Down, Reading::Exact), Ok(1.1));
/// assert_eq!(round_significant(1250.0_f32, 2, Mode::HalfUp, Reading::Exact), Ok(1300.0));
/// ```
pub fn round_significant<T: Float>(
    x: T,
    figures: u32,
    mode: Mode,
    reading: Reading,
) -> Result<T, Error> {
    if !x.is_finite() {
        return Err(Error::InvalidInput {
            name: "x",
            reason: "must be finite",
        });
    }
    if figures == 0 {
        return Err(Error::InvalidInput {
            name: "figures",
            reason: "must be positive",
        });
    }
    let overflow = Error::Overflow {
        function: "round_significant",
    };
    let digits = Digits::of(x.abs(), reading).map_err(|_| overflow)?;
    let Some((first, point)) = digits.significant_start() else {
        return Ok(x);
    };
    // The buffer bounds each position. A larger precision cannot drop a digit.
    let Some(cut) = usize::try_from(figures)
        .ok()
        .and_then(|n| first.checked_add(n))
    else {
        return Ok(x);
    };
    let Ok(cut_exponent) = i32::try_from(cut) else {
        return Ok(x);
    };
    let exponent = i32::try_from(point).map_err(|_| overflow)? - cut_exponent;
    digits.round(x, Some(cut), exponent, mode, "round_significant")
}
