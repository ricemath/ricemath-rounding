//! WebAssembly exports for the rounding functions, with generated JavaScript number forms.
//!
//! Numbers cross the boundary as wasm values. An error or a text result stays in a
//! per-thread slot. The caller reads it with the getter exports, then calls `rm_release`.

use core::cell::RefCell;
use ricemath_rounding::{Error, Mode, Reading};

#[derive(Default)]
struct Slot {
    kind: i32,
    argument: String,
    reason: String,
    text: String,
}

thread_local! {
    static SLOT: RefCell<Slot> = RefCell::new(Slot::default());
}

fn with_slot<R>(f: impl FnOnce(&mut Slot) -> R) -> R {
    SLOT.with(|cell| f(&mut cell.borrow_mut()))
}

fn fail(kind: i32, argument: &str, reason: &str) -> i32 {
    with_slot(|slot| {
        slot.kind = kind;
        slot.argument.clear();
        slot.argument.push_str(argument);
        slot.reason.clear();
        slot.reason.push_str(reason);
        slot.text.clear();
    });
    kind
}

fn clear() {
    with_slot(|slot| {
        slot.kind = 0;
        slot.argument.clear();
        slot.reason.clear();
        slot.text.clear();
    });
}

fn fail_error(value: Error) -> i32 {
    match value {
        Error::InvalidInput { name, reason } => fail(1, name, reason),
        Error::Length { name, .. } => fail(2, name, "buffer is too short"),
        Error::Overflow { function } => fail(3, function, "the value does not fit"),
        _ => fail(5, "", "internal error"),
    }
}

fn mode(value: i32) -> Result<Mode, i32> {
    match value {
        0 => Ok(Mode::HalfEven),
        1 => Ok(Mode::HalfUp),
        2 => Ok(Mode::HalfDown),
        3 => Ok(Mode::Up),
        4 => Ok(Mode::Down),
        5 => Ok(Mode::Ceiling),
        6 => Ok(Mode::Floor),
        _ => Err(fail(1, "mode", "must be from 0 to 6")),
    }
}

fn reading(value: i32) -> Result<Reading, i32> {
    match value {
        0 => Ok(Reading::Exact),
        1 => Ok(Reading::Shortest),
        _ => Err(fail(1, "reading", "must be 0 or 1")),
    }
}

/// Run a float function. Returns the value, or zero with the error in the slot.
fn run<T: Default>(m: i32, r: i32, f: impl FnOnce(Mode, Reading) -> Result<T, Error>) -> T {
    clear();
    let (Ok(m), Ok(r)) = (mode(m), reading(r)) else {
        return T::default();
    };
    match f(m, r) {
        Ok(value) => value,
        Err(error) => {
            fail_error(error);
            T::default()
        }
    }
}

fn run_text(
    m: i32,
    r: i32,
    f: impl FnOnce(Mode, Reading, &mut String) -> Result<(), Error>,
) -> i32 {
    clear();
    let (Ok(m), Ok(r)) = (mode(m), reading(r)) else {
        return with_slot(|slot| slot.kind);
    };
    let mut text = String::new();
    match f(m, r, &mut text) {
        Ok(()) => {
            with_slot(|slot| slot.text = text);
            0
        }
        Err(error) => fail_error(error),
    }
}

/// Round to decimal places (f64).
#[unsafe(no_mangle)]
pub extern "C" fn rm_round_decimals(x: f64, decimals: i32, m: i32, r: i32) -> f64 {
    run(m, r, |m, r| {
        ricemath_rounding::round_decimals(x, decimals, m, r)
    })
}

/// Round to decimal places (f32).
#[unsafe(no_mangle)]
pub extern "C" fn rm_round_decimals_f32(x: f32, decimals: i32, m: i32, r: i32) -> f32 {
    run(m, r, |m, r| {
        ricemath_rounding::round_decimals(x, decimals, m, r)
    })
}

/// Round to significant figures (f64).
#[unsafe(no_mangle)]
pub extern "C" fn rm_round_significant(x: f64, figures: u32, m: i32, r: i32) -> f64 {
    run(m, r, |m, r| {
        ricemath_rounding::round_significant(x, figures, m, r)
    })
}

/// Round to significant figures (f32).
#[unsafe(no_mangle)]
pub extern "C" fn rm_round_significant_f32(x: f32, figures: u32, m: i32, r: i32) -> f32 {
    run(m, r, |m, r| {
        ricemath_rounding::round_significant(x, figures, m, r)
    })
}

/// Round to a multiple of a step (f64).
#[unsafe(no_mangle)]
pub extern "C" fn rm_round_to_multiple(x: f64, step: f64, m: i32, r: i32) -> f64 {
    run(m, r, |m, r| {
        ricemath_rounding::round_to_multiple(x, step, m, r)
    })
}

/// Round to a multiple of a step (f32).
#[unsafe(no_mangle)]
pub extern "C" fn rm_round_to_multiple_f32(x: f32, step: f32, m: i32, r: i32) -> f32 {
    run(m, r, |m, r| {
        ricemath_rounding::round_to_multiple(x, step, m, r)
    })
}

/// Convert an exact ratio to its nearest f64. A zero denominator sets an input error.
#[unsafe(no_mangle)]
pub extern "C" fn rm_ratio_value(num: i64, den: i64) -> f64 {
    use ricemath_rounding::ExactNumber;
    run(0, 0, |_, _| {
        (num, den).to_f64().ok_or(Error::InvalidInput {
            name: "ratio",
            reason: "denominator must not be zero",
        })
    })
}

/// Integer division with a rounding mode.
#[unsafe(no_mangle)]
pub extern "C" fn rm_divide_rounded(a: i64, b: i64, m: i32) -> i64 {
    run(m, 0, |m, _| ricemath_rounding::divide_rounded(a, b, m))
}

/// Write fixed text (f64). Returns the status; the text is read with `rm_text_ptr`.
#[unsafe(no_mangle)]
pub extern "C" fn rm_write_fixed(x: f64, decimals: u32, m: i32, r: i32) -> i32 {
    run_text(m, r, |m, r, out| {
        ricemath_rounding::write_fixed(x, decimals, m, r, out)
    })
}

/// Write fixed text (f32).
#[unsafe(no_mangle)]
pub extern "C" fn rm_write_fixed_f32(x: f32, decimals: u32, m: i32, r: i32) -> i32 {
    run_text(m, r, |m, r, out| {
        ricemath_rounding::write_fixed(x, decimals, m, r, out)
    })
}

/// Write scientific text (f64).
#[unsafe(no_mangle)]
pub extern "C" fn rm_write_scientific(x: f64, decimals: u32, m: i32, r: i32) -> i32 {
    run_text(m, r, |m, r, out| {
        ricemath_rounding::write_scientific(x, decimals, m, r, out)
    })
}

/// Write scientific text (f32).
#[unsafe(no_mangle)]
pub extern "C" fn rm_write_scientific_f32(x: f32, decimals: u32, m: i32, r: i32) -> i32 {
    run_text(m, r, |m, r, out| {
        ricemath_rounding::write_scientific(x, decimals, m, r, out)
    })
}

/// The status of the last call: 0 success, 1 input, 2 length, 3 overflow, 5 internal.
#[unsafe(no_mangle)]
pub extern "C" fn rm_error_kind() -> i32 {
    with_slot(|slot| slot.kind)
}

fn address(text: &str) -> usize {
    text.as_ptr() as usize
}

/// Address of the argument name of the last error.
#[unsafe(no_mangle)]
pub extern "C" fn rm_error_argument_ptr() -> usize {
    with_slot(|slot| address(&slot.argument))
}

/// Byte length of the argument name of the last error.
#[unsafe(no_mangle)]
pub extern "C" fn rm_error_argument_len() -> usize {
    with_slot(|slot| slot.argument.len())
}

/// Address of the reason text of the last error.
#[unsafe(no_mangle)]
pub extern "C" fn rm_error_reason_ptr() -> usize {
    with_slot(|slot| address(&slot.reason))
}

/// Byte length of the reason text of the last error.
#[unsafe(no_mangle)]
pub extern "C" fn rm_error_reason_len() -> usize {
    with_slot(|slot| slot.reason.len())
}

/// Address of the text result of the last text call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_text_ptr() -> usize {
    with_slot(|slot| address(&slot.text))
}

/// Byte length of the text result of the last text call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_text_len() -> usize {
    with_slot(|slot| slot.text.len())
}

/// Give back the memory of the slot. Call it after each call, also after an error.
#[unsafe(no_mangle)]
pub extern "C" fn rm_release() {
    with_slot(|slot| *slot = Slot::default());
}
