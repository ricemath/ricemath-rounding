//! Scalar batch calls with caller-owned output.

use crate::{Error, Mode, Reading};
use core::fmt;

/// The first failed row, or a slice length error before any row is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatchError {
    /// The failed row. `None` means that slice lengths differ.
    pub index: Option<usize>,
    /// The unchanged scalar error, or the length error.
    pub error: Error,
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(index) = self.index {
            write!(f, "row {index}: ")?;
        }
        self.error.fmt(f)
    }
}

impl core::error::Error for BatchError {}

fn lengths(expected: usize, lengths: [(&'static str, usize); 4]) -> Result<(), BatchError> {
    for (name, found) in lengths {
        if found != expected {
            return Err(BatchError {
                index: None,
                error: Error::Length {
                    name,
                    expected,
                    found,
                },
            });
        }
    }
    Ok(())
}

fn store(
    results: impl Iterator<Item = Result<f64, Error>>,
    out: &mut [f64],
) -> Result<(), BatchError> {
    let mut first = Ok(());
    for (index, (result, dest)) in results.zip(out).enumerate() {
        *dest = match result {
            Ok(value) => value,
            Err(error) => {
                if first.is_ok() {
                    first = Err(BatchError {
                        index: Some(index),
                        error,
                    });
                }
                f64::NAN
            }
        };
    }
    first
}

/// Calls [`crate::round_decimals`] for each row with exactly the scalar result bits.
/// All input slices and `out` must have the length of `x`. No allocation is used.
///
/// # Errors
/// A length error leaves `out` unchanged and has no row index.
/// Each scalar error writes NaN at that row. All rows are processed.
/// The returned error has the first failed index and the unchanged scalar error.
///
/// # References
/// Method: `docs/methods/batch.md#round_decimals_batch`.
/// Sources: none: same as `round_decimals`.
///
/// # Examples
/// ```
/// use ricemath_rounding::{round_decimals_batch, Mode, Reading};
/// let mut out = [0.0];
/// round_decimals_batch(&[1.25], &[1], &[Mode::HalfEven], &[Reading::Exact], &mut out)?;
/// assert!(out[0].is_finite());
/// # Ok::<(), ricemath_rounding::BatchError>(())
/// ```
pub fn round_decimals_batch(
    x: &[f64],
    decimals: &[i32],
    mode: &[Mode],
    reading: &[Reading],
    out: &mut [f64],
) -> Result<(), BatchError> {
    lengths(
        x.len(),
        [
            ("decimals", decimals.len()),
            ("mode", mode.len()),
            ("reading", reading.len()),
            ("out", out.len()),
        ],
    )?;
    store(
        x.iter()
            .zip(decimals)
            .zip(mode)
            .zip(reading)
            .map(|(((&x, &arg), &mode), &reading)| crate::round_decimals(x, arg, mode, reading)),
        out,
    )
}

/// Calls [`crate::round_significant`] for each row with exactly the scalar result bits.
/// All input slices and `out` must have the length of `x`. No allocation is used.
///
/// # Errors
/// A length error leaves `out` unchanged and has no row index.
/// Each scalar error writes NaN at that row. All rows are processed.
/// The returned error has the first failed index and the unchanged scalar error.
///
/// # References
/// Method: `docs/methods/batch.md#round_significant_batch`.
/// Sources: none: same as `round_significant`.
///
/// # Examples
/// ```
/// use ricemath_rounding::{round_significant_batch, Mode, Reading};
/// let mut out = [0.0];
/// round_significant_batch(&[1.25], &[2], &[Mode::HalfEven], &[Reading::Exact], &mut out)?;
/// assert!(out[0].is_finite());
/// # Ok::<(), ricemath_rounding::BatchError>(())
/// ```
pub fn round_significant_batch(
    x: &[f64],
    figures: &[u32],
    mode: &[Mode],
    reading: &[Reading],
    out: &mut [f64],
) -> Result<(), BatchError> {
    lengths(
        x.len(),
        [
            ("figures", figures.len()),
            ("mode", mode.len()),
            ("reading", reading.len()),
            ("out", out.len()),
        ],
    )?;
    store(
        x.iter()
            .zip(figures)
            .zip(mode)
            .zip(reading)
            .map(|(((&x, &arg), &mode), &reading)| crate::round_significant(x, arg, mode, reading)),
        out,
    )
}

/// Calls [`crate::round_to_multiple`] for each row with exactly the scalar result bits.
/// All input slices and `out` must have the length of `x`. No allocation is used.
///
/// # Errors
/// A length error leaves `out` unchanged and has no row index.
/// Each scalar error writes NaN at that row. All rows are processed.
/// The returned error has the first failed index and the unchanged scalar error.
///
/// # References
/// Method: `docs/methods/batch.md#round_to_multiple_batch`.
/// Sources: none: same as `round_to_multiple`.
///
/// # Examples
/// ```
/// use ricemath_rounding::{round_to_multiple_batch, Mode, Reading};
/// let mut out = [0.0];
/// round_to_multiple_batch(&[1.25], &[0.5], &[Mode::HalfEven], &[Reading::Exact], &mut out)?;
/// assert!(out[0].is_finite());
/// # Ok::<(), ricemath_rounding::BatchError>(())
/// ```
pub fn round_to_multiple_batch(
    x: &[f64],
    step: &[f64],
    mode: &[Mode],
    reading: &[Reading],
    out: &mut [f64],
) -> Result<(), BatchError> {
    lengths(
        x.len(),
        [
            ("step", step.len()),
            ("mode", mode.len()),
            ("reading", reading.len()),
            ("out", out.len()),
        ],
    )?;
    store(
        x.iter()
            .zip(step)
            .zip(mode)
            .zip(reading)
            .map(|(((&x, &arg), &mode), &reading)| crate::round_to_multiple(x, arg, mode, reading)),
        out,
    )
}
