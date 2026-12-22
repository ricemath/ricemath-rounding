//! Rounding to a number of significant decimal digits.

use crate::decimals::Digits;
use crate::{Error, Float, Mode, Reading};

/// Rounds `x` to `figures` significant decimal digits with `mode` and `reading`.
/// Leading zeros do not count. The result is the float nearest to the decimal
/// result. Zero keeps its sign. A carry can add an integer digit.
/// Every positive `figures` is valid; excess precision leaves `x` unchanged.
/// With [`Reading::Exact`], a decimal result can become a nearby binary value.
/// Directed rounding of that value a second time can change the result again.
///
/// # Errors
/// Returns [`Error::InvalidInput`] with the argument name when `x` is not finite
/// or `figures` is zero. Returns [`Error::Overflow`] when the result is not finite.
/// This function takes no caller buffer.
///
/// # Examples
/// ```
/// use ricemath_rounding::{Mode, Reading, round_significant};
/// assert_eq!(round_significant(9.99, 2, Mode::HalfEven, Reading::Shortest), Ok(10.0));
/// assert_eq!(round_significant(0.0125, 2, Mode::HalfEven, Reading::Shortest), Ok(0.012));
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
