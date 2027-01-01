//! C exports for the rounding functions. See `docs/c-api.md` for the ABI contract.

use core::fmt::{self, Write};
use ricemath_rounding::{Error, Float, Mode, Reading};

pub mod forms;

/// An exact ratio: `num / den`. A result has `den` above 0 and is in lowest terms.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Ratio {
    /// The numerator.
    pub num: i64,
    /// The denominator. An input with 0 is an error.
    pub den: i64,
}

/// Error detail. Text fields contain UTF-8 followed by a zero byte.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Detail {
    /// Status kind: 0 success, 1 input, 2 length, 3 overflow, 4 null, 5 internal.
    pub kind: i32,
    /// Argument name, or the function name for overflow.
    pub argument: [u8; 32],
    /// The rule that failed.
    pub reason: [u8; 80],
}

impl Default for Detail {
    fn default() -> Self {
        Self {
            kind: 0,
            argument: [0; 32],
            reason: [0; 80],
        }
    }
}

fn copy_text(out: &mut [u8], text: &str) {
    let count = out.len().saturating_sub(1);
    for (dst, src) in out.iter_mut().take(count).zip(text.bytes()) {
        *dst = src;
    }
}

fn detail(kind: i32, argument: &str, reason: &str) -> Detail {
    let mut value = Detail {
        kind,
        ..Detail::default()
    };
    copy_text(&mut value.argument, argument);
    copy_text(&mut value.reason, reason);
    value
}

fn error(value: Error) -> Detail {
    match value {
        Error::InvalidInput { name, reason } => detail(1, name, reason),
        Error::Length { name, .. } => detail(2, name, "buffer is too short; query the needed size"),
        Error::Overflow { function } => detail(3, function, "the value does not fit"),
        Error::Write => detail(5, "out", "internal text buffer is too short"),
        _ => detail(5, "", "unknown Rust error"),
    }
}

fn mode(value: i32) -> Result<Mode, Detail> {
    match value {
        0 => Ok(Mode::HalfEven),
        1 => Ok(Mode::HalfUp),
        2 => Ok(Mode::HalfDown),
        3 => Ok(Mode::Up),
        4 => Ok(Mode::Down),
        5 => Ok(Mode::Ceiling),
        6 => Ok(Mode::Floor),
        _ => Err(detail(1, "mode", "must be from 0 to 6")),
    }
}

fn reading(value: i32) -> Result<Reading, Detail> {
    match value {
        0 => Ok(Reading::Exact),
        1 => Ok(Reading::Shortest),
        _ => Err(detail(1, "reading", "must be 0 or 1")),
    }
}

/// Check an integer ratio before the rounded ratio form converts it to `f64`.
fn ratio_input(value: Ratio, name: &'static str) -> Result<(i64, i64), Detail> {
    if value.den == 0 {
        return Err(detail(1, name, "must have a nonzero denominator"));
    }
    if value.num.checked_rem(value.den) == Some(0)
        && value
            .num
            .checked_div(value.den)
            .is_some_and(|integer| ricemath_rounding::ExactNumber::to_f64(integer).is_none())
    {
        return Err(detail(1, name, "integer must fit in f64 without rounding"));
    }
    Ok((value.num, value.den))
}

/// The exact ratio of a finite `f64`. It is an overflow when the ratio does not fit in 64 bits.
fn exact_ratio(value: f64) -> Result<Ratio, Detail> {
    let too_big = || detail(3, "out", "the exact result does not fit in an rm_ratio");
    if !value.is_finite() {
        return Err(too_big());
    }
    let bits = value.to_bits();
    let exponent = i32::try_from((bits >> 52) & 0x7ff).map_err(|_| too_big())?;
    let fraction = i64::try_from(bits & ((1 << 52) - 1)).map_err(|_| too_big())?;
    let (mut mantissa, mut power) = if exponent == 0 {
        (fraction, -1074)
    } else {
        (fraction | (1 << 52), exponent - 1075)
    };
    if mantissa == 0 {
        return Ok(Ratio { num: 0, den: 1 });
    }
    let zeros = mantissa.trailing_zeros().min(power.unsigned_abs());
    if power < 0 {
        mantissa >>= zeros;
        power += i32::try_from(zeros).map_err(|_| too_big())?;
    }
    let sign = if value.is_sign_negative() { -1 } else { 1 };
    if power >= 0 {
        let shift = u32::try_from(power).map_err(|_| too_big())?;
        let num = mantissa
            .checked_shl(shift)
            .filter(|n| n >> shift == mantissa);
        let num = num.ok_or_else(too_big)?;
        Ok(Ratio {
            num: sign * num,
            den: 1,
        })
    } else {
        let shift = power.unsigned_abs();
        let den = 1_i64
            .checked_shl(shift)
            .filter(|d| *d > 0)
            .ok_or_else(too_big)?;
        Ok(Ratio {
            num: sign * mantissa,
            den,
        })
    }
}

unsafe fn report(value: Detail, out: *mut Detail) -> i32 {
    let kind = value.kind;
    if !out.is_null() {
        // SAFETY: The C caller provides a writable, aligned detail pointer, or null.
        unsafe {
            out.write(value);
        }
    }
    kind
}

unsafe fn scalar<T>(out: *mut T, info: *mut Detail, value: Result<T, Detail>) -> i32 {
    let result = if out.is_null() {
        Err(detail(4, "out", "must not be null"))
    } else {
        value
    };
    let info_value = match result {
        Ok(value) => {
            // SAFETY: The caller provides a writable, aligned output, checked above for null.
            unsafe {
                out.write(value);
            }
            Detail::default()
        }
        Err(value) => value,
    };
    // SAFETY: The caller provides a separate writable detail, or null.
    unsafe { report(info_value, info) }
}

struct Text {
    // Fixed text needs at most 1 sign + 309 integer digits + 1 point + 1100 places.
    bytes: [u8; 1420],
    len: usize,
}

impl Write for Text {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        let end = self.len.checked_add(text.len()).ok_or(fmt::Error)?;
        self.bytes
            .get_mut(self.len..end)
            .ok_or(fmt::Error)?
            .copy_from_slice(text.as_bytes());
        self.len = end;
        Ok(())
    }
}

struct TextOutput {
    out: *mut u8,
    capacity: usize,
    needed: *mut usize,
    info: *mut Detail,
}

impl TextOutput {
    unsafe fn finish(&self, value: Result<Text, Detail>) -> i32 {
        let result = if self.needed.is_null() {
            Err(detail(4, "needed", "must not be null"))
        } else if self.out.is_null() && self.capacity != 0 {
            Err(detail(
                4,
                "out",
                "must not be null when capacity is not zero",
            ))
        } else {
            value.and_then(|text| {
                if !self.out.is_null() && self.capacity < text.len {
                    Err(detail(
                        2,
                        "out",
                        "buffer is too short; query the needed size",
                    ))
                } else {
                    Ok(text)
                }
            })
        };
        let info = match result {
            Ok(text) => {
                if !self.out.is_null() {
                    // SAFETY: The caller gives a writable region of capacity bytes, disjoint
                    // from all other outputs. Its capacity was checked against text.len.
                    unsafe {
                        core::ptr::copy_nonoverlapping(text.bytes.as_ptr(), self.out, text.len);
                    }
                }
                // SAFETY: The caller gives a separate aligned size pointer, checked for null.
                unsafe {
                    self.needed.write(text.len);
                }
                Detail::default()
            }
            Err(value) => value,
        };
        // SAFETY: The caller gives a separate writable detail, or null.
        unsafe { report(info, self.info) }
    }
}

fn text<T: Float>(x: T, decimals: u32, m: i32, r: i32, scientific: bool) -> Result<Text, Detail> {
    let (m, r) = (mode(m)?, reading(r)?);
    let mut text = Text {
        bytes: [0; 1420],
        len: 0,
    };
    if scientific {
        ricemath_rounding::write_scientific(x, decimals, m, r, &mut text)
    } else {
        ricemath_rounding::write_fixed(x, decimals, m, r, &mut text)
    }
    .map_err(error)?;
    Ok(text)
}

/// Rounds x to decimal places. Negative places select tens and hundreds.
///
/// # Errors
/// Returns 1 for invalid input, 2 for length, 3 for overflow, 4 for null, or 5 for internal error.
/// An error leaves result outputs unchanged. The optional detail describes the error.
///
/// # Safety
/// Each nonnull pointer must be aligned and writable for its stated type and size.
/// Output regions must not overlap. Null detail is valid.
///
/// # Examples
/// ```
/// use ricemath_rounding_capi::rm_rounding_round_decimals;
/// let mut out = 0.0;
/// // SAFETY: out is aligned and writable; detail is null.
/// let status = unsafe { rm_rounding_round_decimals(1.25, 2, 0, 0, &raw mut out, core::ptr::null_mut()) };
/// assert_eq!(status, 0);
/// assert!(out.is_finite());
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_rounding_round_decimals(
    x: f64,
    decimals: i32,
    mode: i32,
    reading: i32,
    out: *mut f64,
    info: *mut Detail,
) -> i32 {
    let value = self::mode(mode).and_then(|m| {
        self::reading(reading)
            .and_then(|r| ricemath_rounding::round_decimals(x, decimals, m, r).map_err(error))
    });
    // SAFETY: The caller meets the output contract stated above.
    unsafe { scalar(out, info, value) }
}

/// Rounds x to decimal places. Negative places select tens and hundreds.
///
/// # Errors
/// Returns 1 for invalid input, 2 for length, 3 for overflow, 4 for null, or 5 for internal error.
/// An error leaves result outputs unchanged. The optional detail describes the error.
///
/// # Safety
/// Each nonnull pointer must be aligned and writable for its stated type and size.
/// Output regions must not overlap. Null detail is valid.
///
/// # Examples
/// ```
/// use ricemath_rounding_capi::rm_rounding_round_decimals_f32;
/// let mut out = 0.0;
/// // SAFETY: out is aligned and writable; detail is null.
/// let status = unsafe { rm_rounding_round_decimals_f32(1.25, 2, 0, 0, &raw mut out, core::ptr::null_mut()) };
/// assert_eq!(status, 0);
/// assert!(out.is_finite());
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_rounding_round_decimals_f32(
    x: f32,
    decimals: i32,
    mode: i32,
    reading: i32,
    out: *mut f32,
    info: *mut Detail,
) -> i32 {
    let value = self::mode(mode).and_then(|m| {
        self::reading(reading)
            .and_then(|r| ricemath_rounding::round_decimals(x, decimals, m, r).map_err(error))
    });
    // SAFETY: The caller meets the output contract stated above.
    unsafe { scalar(out, info, value) }
}

/// Rounds x to a positive number of significant figures.
///
/// # Errors
/// Returns 1 for invalid input, 2 for length, 3 for overflow, 4 for null, or 5 for internal error.
/// An error leaves result outputs unchanged. The optional detail describes the error.
///
/// # Safety
/// Each nonnull pointer must be aligned and writable for its stated type and size.
/// Output regions must not overlap. Null detail is valid.
///
/// # Examples
/// ```
/// use ricemath_rounding_capi::rm_rounding_round_significant;
/// let mut out = 0.0;
/// // SAFETY: out is aligned and writable; detail is null.
/// let status = unsafe { rm_rounding_round_significant(1.25, 2, 0, 0, &raw mut out, core::ptr::null_mut()) };
/// assert_eq!(status, 0);
/// assert!(out.is_finite());
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_rounding_round_significant(
    x: f64,
    figures: u32,
    mode: i32,
    reading: i32,
    out: *mut f64,
    info: *mut Detail,
) -> i32 {
    let value = self::mode(mode).and_then(|m| {
        self::reading(reading)
            .and_then(|r| ricemath_rounding::round_significant(x, figures, m, r).map_err(error))
    });
    // SAFETY: The caller meets the output contract stated above.
    unsafe { scalar(out, info, value) }
}

/// Rounds x to a positive number of significant figures.
///
/// # Errors
/// Returns 1 for invalid input, 2 for length, 3 for overflow, 4 for null, or 5 for internal error.
/// An error leaves result outputs unchanged. The optional detail describes the error.
///
/// # Safety
/// Each nonnull pointer must be aligned and writable for its stated type and size.
/// Output regions must not overlap. Null detail is valid.
///
/// # Examples
/// ```
/// use ricemath_rounding_capi::rm_rounding_round_significant_f32;
/// let mut out = 0.0;
/// // SAFETY: out is aligned and writable; detail is null.
/// let status = unsafe { rm_rounding_round_significant_f32(1.25, 2, 0, 0, &raw mut out, core::ptr::null_mut()) };
/// assert_eq!(status, 0);
/// assert!(out.is_finite());
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_rounding_round_significant_f32(
    x: f32,
    figures: u32,
    mode: i32,
    reading: i32,
    out: *mut f32,
    info: *mut Detail,
) -> i32 {
    let value = self::mode(mode).and_then(|m| {
        self::reading(reading)
            .and_then(|r| ricemath_rounding::round_significant(x, figures, m, r).map_err(error))
    });
    // SAFETY: The caller meets the output contract stated above.
    unsafe { scalar(out, info, value) }
}

/// Rounds x to a positive finite step in the same units as x.
///
/// # Errors
/// Returns 1 for invalid input, 2 for length, 3 for overflow, 4 for null, or 5 for internal error.
/// An error leaves result outputs unchanged. The optional detail describes the error.
///
/// # Safety
/// Each nonnull pointer must be aligned and writable for its stated type and size.
/// Output regions must not overlap. Null detail is valid.
///
/// # Examples
/// ```
/// use ricemath_rounding_capi::rm_rounding_round_to_multiple;
/// let mut out = 0.0;
/// // SAFETY: out is aligned and writable; detail is null.
/// let status = unsafe { rm_rounding_round_to_multiple(1.25, 0.5, 0, 0, &raw mut out, core::ptr::null_mut()) };
/// assert_eq!(status, 0);
/// assert!(out.is_finite());
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_rounding_round_to_multiple(
    x: f64,
    step: f64,
    mode: i32,
    reading: i32,
    out: *mut f64,
    info: *mut Detail,
) -> i32 {
    let value = self::mode(mode).and_then(|m| {
        self::reading(reading)
            .and_then(|r| ricemath_rounding::round_to_multiple(x, step, m, r).map_err(error))
    });
    // SAFETY: The caller meets the output contract stated above.
    unsafe { scalar(out, info, value) }
}

/// Rounds x to a positive finite step in the same units as x.
///
/// # Errors
/// Returns 1 for invalid input, 2 for length, 3 for overflow, 4 for null, or 5 for internal error.
/// An error leaves result outputs unchanged. The optional detail describes the error.
///
/// # Safety
/// Each nonnull pointer must be aligned and writable for its stated type and size.
/// Output regions must not overlap. Null detail is valid.
///
/// # Examples
/// ```
/// use ricemath_rounding_capi::rm_rounding_round_to_multiple_f32;
/// let mut out = 0.0;
/// // SAFETY: out is aligned and writable; detail is null.
/// let status = unsafe { rm_rounding_round_to_multiple_f32(1.25, 0.5, 0, 0, &raw mut out, core::ptr::null_mut()) };
/// assert_eq!(status, 0);
/// assert!(out.is_finite());
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_rounding_round_to_multiple_f32(
    x: f32,
    step: f32,
    mode: i32,
    reading: i32,
    out: *mut f32,
    info: *mut Detail,
) -> i32 {
    let value = self::mode(mode).and_then(|m| {
        self::reading(reading)
            .and_then(|r| ricemath_rounding::round_to_multiple(x, step, m, r).map_err(error))
    });
    // SAFETY: The caller meets the output contract stated above.
    unsafe { scalar(out, info, value) }
}

/// Writes fixed decimal text with decimals places after the point.
///
/// # Errors
/// Returns 1 for invalid input, 2 for length, 3 for overflow, 4 for null, or 5 for internal error.
/// An error leaves result outputs unchanged. The optional detail describes the error.
///
/// # Safety
/// Each nonnull pointer must be aligned and writable for its stated type and size.
/// Output regions must not overlap. Null detail is valid.
///
/// # Examples
/// ```
/// use ricemath_rounding_capi::rm_rounding_write_fixed;
/// let mut out = [0_u8; 32];
/// let mut needed = 0;
/// // SAFETY: The output regions are writable and disjoint.
/// let status = unsafe { rm_rounding_write_fixed(1.25, 2, 0, 0, out.as_mut_ptr(), out.len(), &raw mut needed, core::ptr::null_mut()) };
/// assert_eq!(status, 0);
/// assert!(needed > 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_rounding_write_fixed(
    x: f64,
    decimals: u32,
    mode: i32,
    reading: i32,
    out: *mut u8,
    capacity: usize,
    needed: *mut usize,
    info: *mut Detail,
) -> i32 {
    let value = text(x, decimals, mode, reading, false);
    let output = TextOutput {
        out,
        capacity,
        needed,
        info,
    };
    // SAFETY: The caller meets the output contract stated above.
    unsafe { output.finish(value) }
}

/// Writes fixed decimal text with decimals places after the point.
///
/// # Errors
/// Returns 1 for invalid input, 2 for length, 3 for overflow, 4 for null, or 5 for internal error.
/// An error leaves result outputs unchanged. The optional detail describes the error.
///
/// # Safety
/// Each nonnull pointer must be aligned and writable for its stated type and size.
/// Output regions must not overlap. Null detail is valid.
///
/// # Examples
/// ```
/// use ricemath_rounding_capi::rm_rounding_write_fixed_f32;
/// let mut out = [0_u8; 32];
/// let mut needed = 0;
/// // SAFETY: The output regions are writable and disjoint.
/// let status = unsafe { rm_rounding_write_fixed_f32(1.25, 2, 0, 0, out.as_mut_ptr(), out.len(), &raw mut needed, core::ptr::null_mut()) };
/// assert_eq!(status, 0);
/// assert!(needed > 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_rounding_write_fixed_f32(
    x: f32,
    decimals: u32,
    mode: i32,
    reading: i32,
    out: *mut u8,
    capacity: usize,
    needed: *mut usize,
    info: *mut Detail,
) -> i32 {
    let value = text(x, decimals, mode, reading, false);
    let output = TextOutput {
        out,
        capacity,
        needed,
        info,
    };
    // SAFETY: The caller meets the output contract stated above.
    unsafe { output.finish(value) }
}

/// Writes scientific decimal text with decimals places after the point.
///
/// # Errors
/// Returns 1 for invalid input, 2 for length, 3 for overflow, 4 for null, or 5 for internal error.
/// An error leaves result outputs unchanged. The optional detail describes the error.
///
/// # Safety
/// Each nonnull pointer must be aligned and writable for its stated type and size.
/// Output regions must not overlap. Null detail is valid.
///
/// # Examples
/// ```
/// use ricemath_rounding_capi::rm_rounding_write_scientific;
/// let mut out = [0_u8; 32];
/// let mut needed = 0;
/// // SAFETY: The output regions are writable and disjoint.
/// let status = unsafe { rm_rounding_write_scientific(1.25, 2, 0, 0, out.as_mut_ptr(), out.len(), &raw mut needed, core::ptr::null_mut()) };
/// assert_eq!(status, 0);
/// assert!(needed > 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_rounding_write_scientific(
    x: f64,
    decimals: u32,
    mode: i32,
    reading: i32,
    out: *mut u8,
    capacity: usize,
    needed: *mut usize,
    info: *mut Detail,
) -> i32 {
    let value = text(x, decimals, mode, reading, true);
    let output = TextOutput {
        out,
        capacity,
        needed,
        info,
    };
    // SAFETY: The caller meets the output contract stated above.
    unsafe { output.finish(value) }
}

/// Writes scientific decimal text with decimals places after the point.
///
/// # Errors
/// Returns 1 for invalid input, 2 for length, 3 for overflow, 4 for null, or 5 for internal error.
/// An error leaves result outputs unchanged. The optional detail describes the error.
///
/// # Safety
/// Each nonnull pointer must be aligned and writable for its stated type and size.
/// Output regions must not overlap. Null detail is valid.
///
/// # Examples
/// ```
/// use ricemath_rounding_capi::rm_rounding_write_scientific_f32;
/// let mut out = [0_u8; 32];
/// let mut needed = 0;
/// // SAFETY: The output regions are writable and disjoint.
/// let status = unsafe { rm_rounding_write_scientific_f32(1.25, 2, 0, 0, out.as_mut_ptr(), out.len(), &raw mut needed, core::ptr::null_mut()) };
/// assert_eq!(status, 0);
/// assert!(needed > 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_rounding_write_scientific_f32(
    x: f32,
    decimals: u32,
    mode: i32,
    reading: i32,
    out: *mut u8,
    capacity: usize,
    needed: *mut usize,
    info: *mut Detail,
) -> i32 {
    let value = text(x, decimals, mode, reading, true);
    let output = TextOutput {
        out,
        capacity,
        needed,
        info,
    };
    // SAFETY: The caller meets the output contract stated above.
    unsafe { output.finish(value) }
}

/// Divides two signed 64-bit integers and rounds with mode.
///
/// # Errors
/// Returns 1 for an invalid mode or zero divisor, 3 for overflow, or 4 for null out.
/// Errors leave out unchanged. The optional detail describes the error.
///
/// # Safety
/// Nonnull pointers must be aligned, writable and disjoint. Null detail is valid.
///
/// # Examples
/// ```
/// use ricemath_rounding_capi::rm_rounding_divide_rounded;
/// let mut out = 0;
/// // SAFETY: out is aligned and writable; detail is null.
/// let status = unsafe { rm_rounding_divide_rounded(7, 2, 0, &raw mut out, core::ptr::null_mut()) };
/// assert_eq!((status, out), (0, 4));
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_rounding_divide_rounded(
    a: i64,
    b: i64,
    mode: i32,
    out: *mut i64,
    info: *mut Detail,
) -> i32 {
    let value =
        self::mode(mode).and_then(|m| ricemath_rounding::divide_rounded(a, b, m).map_err(error));
    // SAFETY: The caller meets the output contract stated above.
    unsafe { scalar(out, info, value) }
}

/// A C slice. Null data is valid only for zero length.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct DoubleSlice {
    /// Pointer to aligned elements.
    pub data: *const f64,
    /// Number of elements in the region.
    pub len: usize,
}

/// A C slice. Null data is valid only for zero length.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct IntSlice {
    /// Pointer to aligned elements.
    pub data: *const i32,
    /// Number of elements in the region.
    pub len: usize,
}

/// A C slice. Null data is valid only for zero length.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct UintSlice {
    /// Pointer to aligned elements.
    pub data: *const u32,
    /// Number of elements in the region.
    pub len: usize,
}

/// A C slice. Null data is valid only for zero length.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct DoubleOutput {
    /// Pointer to aligned elements.
    pub data: *mut f64,
    /// Number of elements in the region.
    pub len: usize,
}

unsafe fn batch_input<'a, T>(data: *const T, len: usize, name: &str) -> Result<&'a [T], Detail> {
    if len == 0 {
        return Ok(&[]);
    }
    if data.is_null() {
        return Err(detail(4, name, "must not be null for nonempty input"));
    }
    if len > isize::MAX as usize / size_of::<T>() {
        return Err(detail(2, name, "slice byte size exceeds isize::MAX"));
    }
    // SAFETY: The caller provides len aligned, initialized elements with a valid lifetime.
    Ok(unsafe { core::slice::from_raw_parts(data, len) })
}

unsafe fn batch_output<'a>(out: DoubleOutput) -> Result<&'a mut [f64], Detail> {
    if out.len == 0 {
        return Ok(&mut []);
    }
    if out.data.is_null() {
        return Err(detail(4, "out", "must not be null for nonempty output"));
    }
    if out.len > isize::MAX as usize / size_of::<f64>() {
        return Err(detail(2, "out", "slice byte size exceeds isize::MAX"));
    }
    // SAFETY: The caller provides a disjoint, aligned, writable region of out.len doubles.
    Ok(unsafe { core::slice::from_raw_parts_mut(out.data, out.len) })
}

fn batch_rows<T: Copy>(
    x: &[f64],
    arg: &[T],
    modes: &[i32],
    readings: &[i32],
    out: &mut [f64],
    scalar: impl Fn(f64, T, Mode, Reading) -> Result<f64, Error>,
) -> (Detail, usize) {
    let mut first = (Detail::default(), usize::MAX);
    for (index, ((((&x, &arg), &m), &r), dest)) in x
        .iter()
        .zip(arg)
        .zip(modes)
        .zip(readings)
        .zip(out)
        .enumerate()
    {
        let value =
            mode(m).and_then(|m| reading(r).and_then(|r| scalar(x, arg, m, r).map_err(error)));
        *dest = match value {
            Ok(value) => value,
            Err(value) => {
                if first.0.kind == 0 {
                    first = (value, index);
                }
                f64::NAN
            }
        };
    }
    first
}

unsafe fn batch_finish(
    value: Result<(Detail, usize), Detail>,
    failed: *mut usize,
    info: *mut Detail,
) -> i32 {
    let (detail, index) = value.unwrap_or_else(|e| (e, usize::MAX));
    if !failed.is_null() {
        // SAFETY: The caller gives a separate aligned, writable size pointer or null.
        unsafe {
            failed.write(index);
        }
    }
    // SAFETY: The caller gives a separate aligned, writable detail pointer or null.
    unsafe { report(detail, info) }
}

/// Calls the scalar `round_decimals` for every row. Input and output lengths must be equal.
///
/// # Errors
/// Length or null errors leave output unchanged. Invalid rows become NaN.
/// Returns the first row's status and detail; all rows are processed.
/// `failed` gets that row index, or `SIZE_MAX` for success or a slice error.
/// Mode and reading values use the scalar ABI codes and may differ by row.
///
/// # Safety
/// Each slice must hold its stated number of aligned elements within `isize::MAX` bytes.
/// Output must be writable and disjoint from inputs, failed, and info.
/// The optional failed and info pointers must be aligned and writable when nonnull.
///
/// # Examples
/// ```
/// use ricemath_rounding_capi::*;
/// let empty = DoubleSlice { data: core::ptr::null(), len: 0 };
/// let codes = IntSlice { data: core::ptr::null(), len: 0 };
/// let arg = IntSlice { data: core::ptr::null(), len: 0 };
/// let out = DoubleOutput { data: core::ptr::null_mut(), len: 0 };
/// // SAFETY: All slices are empty and optional outputs are null.
/// assert_eq!(unsafe { rm_rounding_round_decimals_batch(empty, arg, codes, codes, out, core::ptr::null_mut(), core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_rounding_round_decimals_batch(
    x: DoubleSlice,
    decimals: IntSlice,
    mode: IntSlice,
    reading: IntSlice,
    out: DoubleOutput,
    failed: *mut usize,
    info: *mut Detail,
) -> i32 {
    let value = (|| {
        for (name, len) in [
            ("decimals", decimals.len),
            ("mode", mode.len),
            ("reading", reading.len),
            ("out", out.len),
        ] {
            if len != x.len {
                return Err(detail(2, name, "slice lengths must equal x length"));
            }
        }
        // SAFETY: Each input region meets the slice contract above.
        let xs = unsafe { batch_input(x.data, x.len, "x") }?;
        // SAFETY: This input region meets the slice contract above.
        let args = unsafe { batch_input(decimals.data, decimals.len, "decimals") }?;
        // SAFETY: This input region meets the slice contract above.
        let modes = unsafe { batch_input(mode.data, mode.len, "mode") }?;
        // SAFETY: This input region meets the slice contract above.
        let readings = unsafe { batch_input(reading.data, reading.len, "reading") }?;
        // SAFETY: The output is writable and disjoint from every input and metadata output.
        let dest = unsafe { batch_output(out) }?;
        Ok(batch_rows(
            xs,
            args,
            modes,
            readings,
            dest,
            ricemath_rounding::round_decimals,
        ))
    })();
    // SAFETY: The optional outputs meet the separate writable pointer contract above.
    unsafe { batch_finish(value, failed, info) }
}

/// Calls the scalar `round_significant` for every row. Input and output lengths must be equal.
///
/// # Errors
/// Length or null errors leave output unchanged. Invalid rows become NaN.
/// Returns the first row's status and detail; all rows are processed.
/// `failed` gets that row index, or `SIZE_MAX` for success or a slice error.
/// Mode and reading values use the scalar ABI codes and may differ by row.
///
/// # Safety
/// Each slice must hold its stated number of aligned elements within `isize::MAX` bytes.
/// Output must be writable and disjoint from inputs, failed, and info.
/// The optional failed and info pointers must be aligned and writable when nonnull.
///
/// # Examples
/// ```
/// use ricemath_rounding_capi::*;
/// let empty = DoubleSlice { data: core::ptr::null(), len: 0 };
/// let codes = IntSlice { data: core::ptr::null(), len: 0 };
/// let arg = UintSlice { data: core::ptr::null(), len: 0 };
/// let out = DoubleOutput { data: core::ptr::null_mut(), len: 0 };
/// // SAFETY: All slices are empty and optional outputs are null.
/// assert_eq!(unsafe { rm_rounding_round_significant_batch(empty, arg, codes, codes, out, core::ptr::null_mut(), core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_rounding_round_significant_batch(
    x: DoubleSlice,
    figures: UintSlice,
    mode: IntSlice,
    reading: IntSlice,
    out: DoubleOutput,
    failed: *mut usize,
    info: *mut Detail,
) -> i32 {
    let value = (|| {
        for (name, len) in [
            ("figures", figures.len),
            ("mode", mode.len),
            ("reading", reading.len),
            ("out", out.len),
        ] {
            if len != x.len {
                return Err(detail(2, name, "slice lengths must equal x length"));
            }
        }
        // SAFETY: Each input region meets the slice contract above.
        let xs = unsafe { batch_input(x.data, x.len, "x") }?;
        // SAFETY: This input region meets the slice contract above.
        let args = unsafe { batch_input(figures.data, figures.len, "figures") }?;
        // SAFETY: This input region meets the slice contract above.
        let modes = unsafe { batch_input(mode.data, mode.len, "mode") }?;
        // SAFETY: This input region meets the slice contract above.
        let readings = unsafe { batch_input(reading.data, reading.len, "reading") }?;
        // SAFETY: The output is writable and disjoint from every input and metadata output.
        let dest = unsafe { batch_output(out) }?;
        Ok(batch_rows(
            xs,
            args,
            modes,
            readings,
            dest,
            ricemath_rounding::round_significant,
        ))
    })();
    // SAFETY: The optional outputs meet the separate writable pointer contract above.
    unsafe { batch_finish(value, failed, info) }
}

/// Calls the scalar `round_to_multiple` for every row. Input and output lengths must be equal.
///
/// # Errors
/// Length or null errors leave output unchanged. Invalid rows become NaN.
/// Returns the first row's status and detail; all rows are processed.
/// `failed` gets that row index, or `SIZE_MAX` for success or a slice error.
/// Mode and reading values use the scalar ABI codes and may differ by row.
///
/// # Safety
/// Each slice must hold its stated number of aligned elements within `isize::MAX` bytes.
/// Output must be writable and disjoint from inputs, failed, and info.
/// The optional failed and info pointers must be aligned and writable when nonnull.
///
/// # Examples
/// ```
/// use ricemath_rounding_capi::*;
/// let empty = DoubleSlice { data: core::ptr::null(), len: 0 };
/// let codes = IntSlice { data: core::ptr::null(), len: 0 };
/// let arg = DoubleSlice { data: core::ptr::null(), len: 0 };
/// let out = DoubleOutput { data: core::ptr::null_mut(), len: 0 };
/// // SAFETY: All slices are empty and optional outputs are null.
/// assert_eq!(unsafe { rm_rounding_round_to_multiple_batch(empty, arg, codes, codes, out, core::ptr::null_mut(), core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_rounding_round_to_multiple_batch(
    x: DoubleSlice,
    step: DoubleSlice,
    mode: IntSlice,
    reading: IntSlice,
    out: DoubleOutput,
    failed: *mut usize,
    info: *mut Detail,
) -> i32 {
    let value = (|| {
        for (name, len) in [
            ("step", step.len),
            ("mode", mode.len),
            ("reading", reading.len),
            ("out", out.len),
        ] {
            if len != x.len {
                return Err(detail(2, name, "slice lengths must equal x length"));
            }
        }
        // SAFETY: Each input region meets the slice contract above.
        let xs = unsafe { batch_input(x.data, x.len, "x") }?;
        // SAFETY: This input region meets the slice contract above.
        let args = unsafe { batch_input(step.data, step.len, "step") }?;
        // SAFETY: This input region meets the slice contract above.
        let modes = unsafe { batch_input(mode.data, mode.len, "mode") }?;
        // SAFETY: This input region meets the slice contract above.
        let readings = unsafe { batch_input(reading.data, reading.len, "reading") }?;
        // SAFETY: The output is writable and disjoint from every input and metadata output.
        let dest = unsafe { batch_output(out) }?;
        Ok(batch_rows(
            xs,
            args,
            modes,
            readings,
            dest,
            ricemath_rounding::round_to_multiple,
        ))
    })();
    // SAFETY: The optional outputs meet the separate writable pointer contract above.
    unsafe { batch_finish(value, failed, info) }
}
