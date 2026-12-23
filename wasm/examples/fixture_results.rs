//! Prints the result of the Rust core for every row of `tests/fixtures/values.tsv`.
//!
//! Run from the repository root:
//! `cargo run --offline --locked --quiet -p ricemath-rounding-wasm --example fixture_results`
//!
//! Format. Fields are separated by tabs. Each fixture row gives one line with eight fields:
//!
//! `R`, type, function number, `name:case`, arguments, results, status, detail.
//!
//! - type: `f64`, `f32`, or `text` for a function with text or integers only.
//! - function number: the position of the function in the sorted list of the function names of
//!   the fixture file, from 0.
//! - `name:case`: the function name, then the line number of the fixture row (the file has no
//!   case names).
//! - arguments and results: lists separated by commas. A float is its bits as 16 (f64) or 8
//!   (f32) hexadecimal digits. An integer is `i` and its decimal digits. A text is `t` and its
//!   UTF-8 bytes as hexadecimal digits. A complex number is two floats. A slice is `n`, its
//!   length, then its elements (no row uses a slice or a complex number now). An empty list is `-`.
//! - status: the C status number. 0 is success, 1 invalid input, 2 length, 3 overflow, 5 internal.
//! - detail: the name that the C detail reports for the error (the argument or the function), or
//!   `-` when the status is 0.
//!
//! The last line is `END <number of R lines>`. The program checks each result against the fixture
//! value (exact bits for floats, exact text and integers) and ends with a failure status when one
//! does not agree.

use core::fmt::Write as _;
use std::collections::BTreeSet;
use std::io::Write as _;
use std::process::ExitCode;

use ricemath_rounding::{
    Error, Float, Mode, Reading, divide_rounded, round_decimals, round_significant,
    round_to_multiple, write_fixed, write_scientific,
};

/// Fixture rows that no public Rust function can run: the exact `name:case` and the reason.
pub(crate) const EXCEPTIONS: &[(&str, &str)] = &[];

/// The text of the fixture file.
const FIXTURES: &str = include_str!("../../tests/fixtures/values.tsv");

/// The output and its counts.
#[derive(Debug)]
pub(crate) struct Report {
    /// The whole output text.
    pub(crate) text: String,
    /// The number of `R` lines.
    pub(crate) lines: usize,
    /// The number of fixture rows.
    pub(crate) rows: usize,
}

/// The fields of one `R` line after the name.
struct Parts {
    /// The type field.
    kind: &'static str,
    /// The arguments field.
    args: String,
    /// The results field.
    results: String,
    /// The C status number.
    status: i32,
    /// The detail field.
    detail: String,
}

/// A float with its bits in hexadecimal.
trait Bits: Float {
    /// The type field.
    const KIND: &'static str;
    /// The bits as hexadecimal digits.
    fn hex(self) -> String;
}

impl Bits for f64 {
    const KIND: &'static str = "f64";
    fn hex(self) -> String {
        let bits = self.to_bits();
        format!("{bits:016x}")
    }
}

impl Bits for f32 {
    const KIND: &'static str = "f32";
    fn hex(self) -> String {
        let bits = self.to_bits();
        format!("{bits:08x}")
    }
}

/// A text as `t` and hexadecimal bytes.
fn text(value: &str) -> String {
    let mut out = String::from("t");
    for byte in value.bytes() {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// An integer as `i` and decimal digits.
fn int<T: core::fmt::Display>(value: T) -> String {
    format!("i{value}")
}

/// Argument `index`, or an error.
fn at<'a>(args: &[&'a str], index: usize) -> Result<&'a str, String> {
    args.get(index)
        .copied()
        .ok_or_else(|| format!("missing argument {index}"))
}

/// A number from text.
fn number<T: core::str::FromStr>(value: &str) -> Result<T, String> {
    value.parse().map_err(|_| format!("bad number {value}"))
}

/// A float from text.
fn float<T: Bits>(value: &str) -> Result<T, String> {
    T::parse(value).ok_or_else(|| format!("bad float {value}"))
}

/// The mode of its fixture name.
fn mode(name: &str) -> Result<Mode, String> {
    Ok(match name {
        "half_even" => Mode::HalfEven,
        "half_up" => Mode::HalfUp,
        "half_down" => Mode::HalfDown,
        "up" => Mode::Up,
        "down" => Mode::Down,
        "ceiling" => Mode::Ceiling,
        "floor" => Mode::Floor,
        other => return Err(format!("mode {other}")),
    })
}

/// The reading of its fixture name.
fn reading(name: &str) -> Result<Reading, String> {
    match name {
        "exact" => Ok(Reading::Exact),
        "shortest" => Ok(Reading::Shortest),
        other => Err(format!("reading {other}")),
    }
}

/// The C status and detail of an error.
fn status(error: &Error) -> (i32, String) {
    match error {
        Error::InvalidInput { name, .. } => (1, (*name).to_owned()),
        Error::Length { name, .. } => (2, (*name).to_owned()),
        Error::Overflow { function } => (3, (*function).to_owned()),
        Error::Write => (5, "out".to_owned()),
        _ => (5, "-".to_owned()),
    }
}

/// Checks a result against the fixture row and builds the end of the line.
fn finish(
    kind: &'static str,
    args: &[String],
    got: Result<String, Error>,
    error: &str,
    want: impl FnOnce() -> Result<String, String>,
) -> Result<Parts, String> {
    let args = args.join(",");
    match got {
        Ok(result) => {
            if !error.is_empty() {
                return Err(format!("expected error {error}, got {result}"));
            }
            let expected = want()?;
            if expected != result {
                return Err(format!("expected {expected}, got {result}"));
            }
            Ok(Parts {
                kind,
                args,
                results: result,
                status: 0,
                detail: "-".to_owned(),
            })
        }
        Err(e) => {
            let right = matches!(
                (error, &e),
                ("overflow", Error::Overflow { .. })
                    | ("input", Error::InvalidInput { .. })
                    | ("length", Error::Length { .. })
            );
            if !right {
                return Err(format!("expected error {error:?}, got {e:?}"));
            }
            let (code, detail) = status(&e);
            Ok(Parts {
                kind,
                args,
                results: "-".to_owned(),
                status: code,
                detail,
            })
        }
    }
}

/// `round_decimals` or `round_significant` or `round_to_multiple` for one float type.
fn float_row<T: Bits>(
    function: &str,
    a: &[&str],
    error: &str,
    value: &str,
) -> Result<Parts, String> {
    let x: T = float(at(a, 1)?)?;
    let (m_name, r_name) = (at(a, 3)?, at(a, 4)?);
    let (m, r) = (mode(m_name)?, reading(r_name)?);
    let (second, got) = match function {
        "round_decimals" => {
            let d: i32 = number(at(a, 2)?)?;
            (int(d), round_decimals(x, d, m, r))
        }
        "round_significant" => {
            let f: u32 = number(at(a, 2)?)?;
            (int(f), round_significant(x, f, m, r))
        }
        _ => {
            let step: T = float(at(a, 2)?)?;
            (step.hex(), round_to_multiple(x, step, m, r))
        }
    };
    let args = [x.hex(), second, text(m_name), text(r_name)];
    let got = got.map(Bits::hex);
    finish(T::KIND, &args, got, error, || {
        float::<T>(value).map(Bits::hex)
    })
}

/// `format_fixed` or `format_scientific`.
fn format_row(function: &str, a: &[&str], error: &str, value: &str) -> Result<Parts, String> {
    let x: f64 = float(at(a, 0)?)?;
    let d: u32 = number(at(a, 1)?)?;
    let m_name = at(a, 2)?;
    let r_name = at(a, 3)?;
    let (m, r) = (mode(m_name)?, reading(r_name)?);
    let mut out = String::new();
    let written = if function == "format_fixed" {
        write_fixed(x, d, m, r, &mut out)
    } else {
        write_scientific(x, d, m, r, &mut out)
    };
    let args = [x.hex(), int(d), text(m_name), text(r_name)];
    let got = written.map(|()| text(&out));
    finish("f64", &args, got, error, || Ok(text(value)))
}

/// `divide_rounded`.
fn divide_row(a: &[&str], error: &str, value: &str) -> Result<Parts, String> {
    let (x, y): (i64, i64) = (number(at(a, 0)?)?, number(at(a, 1)?)?);
    let m_name = at(a, 2)?;
    let got = divide_rounded(x, y, mode(m_name)?).map(int);
    let args = [int(x), int(y), text(m_name)];
    finish("text", &args, got, error, || number::<i64>(value).map(int))
}

/// Runs one fixture row.
fn run_row(function: &str, a: &[&str], error: &str, value: &str) -> Result<Parts, String> {
    match function {
        "round_decimals" | "round_significant" | "round_to_multiple" => {
            if at(a, 0)? == "f32" {
                float_row::<f32>(function, a, error, value)
            } else {
                float_row::<f64>(function, a, error, value)
            }
        }
        "format_fixed" | "format_scientific" => format_row(function, a, error, value),
        "divide_rounded" => divide_row(a, error, value),
        other => Err(format!("no public function for {other}")),
    }
}

/// The whole output for the fixture file.
pub(crate) fn render() -> Result<Report, String> {
    let rows: Vec<(usize, Vec<&str>)> = FIXTURES
        .lines()
        .enumerate()
        .skip(2)
        .filter(|(_, line)| !line.is_empty())
        .map(|(index, line)| (index + 1, line.split('\t').collect()))
        .collect();
    let names: Vec<&str> = rows
        .iter()
        .filter_map(|(_, c)| c.first().copied())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let mut out = String::new();
    let mut lines = 0;
    for (line, c) in &rows {
        let [function, args, error, value, _scale] = c.as_slice() else {
            return Err(format!("line {line}: need five fields"));
        };
        let number = names.iter().position(|n| n == function).unwrap_or(0);
        let case = format!("{function}:{line}");
        if EXCEPTIONS.iter().any(|(name, _)| *name == case) {
            continue;
        }
        let a: Vec<&str> = args.split(';').collect();
        let p = run_row(function, &a, error, value).map_err(|e| format!("{case}: {e}"))?;
        let Parts {
            kind,
            args,
            results,
            status,
            detail,
        } = p;
        let _ = writeln!(
            out,
            "R\t{kind}\t{number}\t{case}\t{args}\t{results}\t{status}\t{detail}"
        );
        lines += 1;
    }
    let _ = writeln!(out, "END {lines}");
    Ok(Report {
        text: out,
        lines,
        rows: rows.len(),
    })
}

/// Prints the results, or the first disagreement.
pub(crate) fn main() -> ExitCode {
    match render() {
        Ok(report) if report.lines + EXCEPTIONS.len() != report.rows => {
            let _ = writeln!(std::io::stderr(), "fixture_results: row count");
            ExitCode::FAILURE
        }
        Ok(report) => {
            let mut stdout = std::io::stdout().lock();
            if stdout.write_all(report.text.as_bytes()).is_ok() {
                return ExitCode::SUCCESS;
            }
            ExitCode::FAILURE
        }
        Err(message) => {
            let _ = writeln!(std::io::stderr(), "fixture_results: {message}");
            ExitCode::FAILURE
        }
    }
}
