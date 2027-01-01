//! First-order uncertainty for independent measured rounding inputs.

use core::fmt;

use crate::{
    Error, Mode, Reading, numeric_slope, round_decimals, round_significant, round_to_multiple,
};
pub use num_core::measured::{Measured, Uncertain, UncertainError};

/// An error from the plain rounding rule or from uncertainty propagation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropagationError {
    /// The plain rounding function rejected the input.
    Plain(Error),
    /// No finite slope was found for a measured input.
    Uncertain(UncertainError),
}

impl fmt::Display for PropagationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Plain(error) => error.fmt(f),
            Self::Uncertain(error) => error.fmt(f),
        }
    }
}

impl core::error::Error for PropagationError {}

/// Propagates independent inputs and retains the plain result without another rounding.
fn propagate<const N: usize>(
    f: impl Fn(&[f64; N]) -> Result<f64, Error>,
    names: &[&'static str; N],
    inputs: [Measured<f64>; N],
) -> Result<Uncertain<f64>, PropagationError> {
    let x = inputs.map(|input| input.value());
    let u = inputs.map(|input| input.std_dev());
    let value = f(&x).map_err(PropagationError::Plain)?;
    let ([std_dev], warning) =
        numeric_slope::std_devs(|x| f(x).ok().map(|value| [value]), names, &x, &u)
            .map_err(PropagationError::Uncertain)?;
    Ok(Uncertain {
        value,
        std_dev,
        warning,
    })
}

/// Rounds a measured value to decimal places and propagates its standard deviation.
///
/// This is the first-order independent-input rule. Slopes must agree from both sides
/// and at two step widths. A constant rounding region has standard deviation zero.
/// This local estimate does not model a distribution that crosses a rounding boundary.
/// The value is the plain result, bit for bit.
///
/// # Errors
/// Returns [`PropagationError::Plain`] for a plain rounding error, or
/// [`PropagationError::Uncertain`] when no single finite slope is found.
///
/// # References
/// Method: `docs/methods/uncertain.md#round_decimals_u`.
/// Sources: none: same as `round_decimals`.
///
/// # Examples
/// ```
/// use ricemath_rounding::{Measured, Mode, Reading, round_decimals_u};
/// let x = Measured::new(1.23, 0.001).unwrap();
/// let y = round_decimals_u(x, 1, Mode::HalfEven, Reading::Exact).unwrap();
/// assert_eq!(y.value, 1.2);
/// assert_eq!(y.std_dev, 0.0);
/// ```
pub fn round_decimals_u(
    x: Measured<f64>,
    decimals: i32,
    mode: Mode,
    reading: Reading,
) -> Result<Uncertain<f64>, PropagationError> {
    propagate(
        |&[x]| round_decimals(x, decimals, mode, reading),
        &["x"],
        [x],
    )
}

/// Rounds a measured value to significant figures with first-order uncertainty.
///
/// Uses the same slope checks and local interpretation as [`round_decimals_u`].
/// The value is the plain result, bit for bit.
///
/// # Errors
/// Returns [`PropagationError::Plain`] for a plain rounding error, or
/// [`PropagationError::Uncertain`] when no single finite slope is found.
///
/// # References
/// Method: `docs/methods/uncertain.md#round_significant_u`.
/// Sources: none: same as `round_significant`.
///
/// # Examples
/// ```
/// use ricemath_rounding::{Measured, Mode, Reading, round_significant_u};
/// let x = Measured::new(1.23, 0.001).unwrap();
/// let y = round_significant_u(x, 2, Mode::HalfEven, Reading::Exact).unwrap();
/// assert_eq!(y.value, 1.2);
/// assert_eq!(y.std_dev, 0.0);
/// ```
pub fn round_significant_u(
    x: Measured<f64>,
    figures: u32,
    mode: Mode,
    reading: Reading,
) -> Result<Uncertain<f64>, PropagationError> {
    propagate(
        |&[x]| round_significant(x, figures, mode, reading),
        &["x"],
        [x],
    )
}

/// Rounds a measured value to a measured step with first-order uncertainty.
///
/// The inputs are independent. Uses the slope checks of [`round_decimals_u`].
/// A locally fixed multiplier `k` gives `s = |k| s_step`.
/// Use [`Measured::exact`] for a step with no measurement uncertainty.
/// The value is the plain result, bit for bit.
///
/// # Errors
/// Returns [`PropagationError::Plain`] for a plain rounding error, or
/// [`PropagationError::Uncertain`] when no single finite slope is found.
///
/// # References
/// Method: `docs/methods/uncertain.md#round_to_multiple_u`.
/// Sources: none: same as `round_to_multiple`.
///
/// # Examples
/// ```
/// use ricemath_rounding::{Measured, Mode, Reading, round_to_multiple_u};
/// let step = Measured::new(2.0, 0.001).unwrap();
/// let y = round_to_multiple_u(Measured::exact(7.1), step, Mode::HalfEven, Reading::Exact).unwrap();
/// assert_eq!(y.value, 8.0);
/// assert!((y.std_dev - 0.004).abs() < 1e-9);
/// ```
pub fn round_to_multiple_u(
    x: Measured<f64>,
    step: Measured<f64>,
    mode: Mode,
    reading: Reading,
) -> Result<Uncertain<f64>, PropagationError> {
    propagate(
        |&[x, step]| round_to_multiple(x, step, mode, reading),
        &["x", "step"],
        [x, step],
    )
}
