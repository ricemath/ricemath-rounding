//! Replays every fixture row through the crate and writes the validation report as JSON.
//!
//! Usage: `cargo run --example validation_report [path]`. Without a path the report goes to
//! standard output.

#[expect(
    clippy::indexing_slicing,
    clippy::unwrap_used,
    reason = "the shared fixture reader is test code and stops on a bad row"
)]
#[path = "../tests/common/mod.rs"]
mod common;

use core::fmt::Write as _;
use std::io::Write as _;

use ricemath_rounding::{
    Float, Mode, Reading, divide_rounded, round_decimals, round_significant, round_to_multiple,
    write_fixed, write_scientific,
};

type Fail = Box<dyn core::error::Error>;

/// One record of the report.
struct Record {
    name: &'static str,
    kind: &'static str,
    rows: u64,
    error_rows: u64,
    worst: f64,
}

fn mode(name: &str) -> Result<Mode, Fail> {
    Ok(match name {
        "half_even" => Mode::HalfEven,
        "half_up" => Mode::HalfUp,
        "half_down" => Mode::HalfDown,
        "up" => Mode::Up,
        "down" => Mode::Down,
        "ceiling" => Mode::Ceiling,
        "floor" => Mode::Floor,
        other => return Err(format!("mode {other}").into()),
    })
}

fn reading(name: &str) -> Result<Reading, Fail> {
    match name {
        "exact" => Ok(Reading::Exact),
        "shortest" => Ok(Reading::Shortest),
        other => Err(format!("reading {other}").into()),
    }
}

fn arg<'a>(row: &common::Row, i: usize) -> Result<&'a str, Fail> {
    row.args
        .get(i)
        .copied()
        .ok_or_else(|| Fail::from(format!("missing argument {i}: {:?}", row.args)))
}

/// The worst error of one result in units of `eps * scale`. The test files compare the bits
/// of a result, so a row without a `scale` must match exactly or the program ends.
fn error_units<T: Float>(row: &common::Row, got: T, expected: T, eps: f64) -> Result<f64, Fail> {
    if got.to_string() == expected.to_string() {
        return Ok(0.0);
    }
    if row.scale.is_empty() {
        return Err(format!("row differs: {:?} got {got} expected {expected}", row.args).into());
    }
    let scale: f64 = row.scale.parse()?;
    let (g, e): (f64, f64) = (got.to_string().parse()?, expected.to_string().parse()?);
    Ok((g - e).abs() / (eps * scale))
}

/// Runs the rows of `function` that have the type `kind` through `call`.
fn run<T: Float>(
    function: &'static str,
    kind: &'static str,
    eps: f64,
    call: fn(&common::Row) -> Result<Result<T, ()>, Fail>,
) -> Result<Option<Record>, Fail> {
    let mut record = Record {
        name: function,
        kind,
        rows: 0,
        error_rows: 0,
        worst: 0.0,
    };
    for row in common::rows(function) {
        if row
            .args
            .first()
            .is_some_and(|t| (*t == "f32" || *t == "f64") && *t != kind)
        {
            continue;
        }
        record.rows += 1;
        match call(&row)? {
            Err(()) if !row.error.is_empty() => record.error_rows += 1,
            Err(()) => return Err(format!("unexpected error: {:?}", row.args).into()),
            Ok(_) if !row.error.is_empty() => {
                return Err(format!("error expected: {:?}", row.args).into());
            }
            Ok(got) => {
                let expected = T::parse(row.value).ok_or("value")?;
                record.worst = record.worst.max(error_units(&row, got, expected, eps)?);
            }
        }
    }
    Ok((record.rows > 0).then_some(record))
}

fn decimals_row<T: Float>(row: &common::Row) -> Result<Result<T, ()>, Fail> {
    let x = T::parse(arg(row, 1)?).ok_or("x")?;
    Ok(round_decimals(
        x,
        arg(row, 2)?.parse()?,
        mode(arg(row, 3)?)?,
        reading(arg(row, 4)?)?,
    )
    .map_err(|_| ()))
}

fn figures_row<T: Float>(row: &common::Row) -> Result<Result<T, ()>, Fail> {
    let x = T::parse(arg(row, 1)?).ok_or("x")?;
    Ok(round_significant(
        x,
        arg(row, 2)?.parse()?,
        mode(arg(row, 3)?)?,
        reading(arg(row, 4)?)?,
    )
    .map_err(|_| ()))
}

fn multiple_row<T: Float>(row: &common::Row) -> Result<Result<T, ()>, Fail> {
    let x = T::parse(arg(row, 1)?).ok_or("x")?;
    let step = T::parse(arg(row, 2)?).ok_or("step")?;
    Ok(round_to_multiple(x, step, mode(arg(row, 3)?)?, reading(arg(row, 4)?)?).map_err(|_| ()))
}

/// Replays a text function and counts a text that differs as a program error.
fn text_function(
    function: &'static str,
    write: fn(f64, u32, Mode, Reading, &mut String) -> Result<(), ricemath_rounding::Error>,
) -> Result<Record, Fail> {
    let mut record = Record {
        name: function,
        kind: "exact",
        rows: 0,
        error_rows: 0,
        worst: 0.0,
    };
    for row in common::rows(function) {
        record.rows += 1;
        let mut text = String::new();
        let x: f64 = arg(&row, 0)?.parse()?;
        write(
            x,
            arg(&row, 1)?.parse()?,
            mode(arg(&row, 2)?)?,
            Reading::Exact,
            &mut text,
        )
        .map_err(|e| format!("{e}: {:?}", row.args))?;
        if text != row.value {
            return Err(format!("text differs: {:?} got {text}", row.args).into());
        }
    }
    Ok(record)
}

fn divide_function() -> Result<Record, Fail> {
    let mut record = Record {
        name: "divide_rounded",
        kind: "exact",
        rows: 0,
        error_rows: 0,
        worst: 0.0,
    };
    for row in common::rows("divide_rounded") {
        record.rows += 1;
        let got = divide_rounded(
            arg(&row, 0)?.parse()?,
            arg(&row, 1)?.parse()?,
            mode(arg(&row, 2)?)?,
        );
        match got {
            Ok(v) if row.error.is_empty() && v == row.value.parse::<i64>()? => {}
            Err(_) if !row.error.is_empty() => record.error_rows += 1,
            other => return Err(format!("row differs: {:?} got {other:?}", row.args).into()),
        }
    }
    Ok(record)
}

fn report() -> Result<String, Fail> {
    let mut records = Vec::new();
    records.extend(run::<f64>(
        "round_decimals",
        "f64",
        f64::EPSILON,
        decimals_row,
    )?);
    records.extend(run::<f32>(
        "round_decimals",
        "f32",
        f64::from(f32::EPSILON),
        decimals_row,
    )?);
    records.extend(run::<f64>(
        "round_significant",
        "f64",
        f64::EPSILON,
        figures_row,
    )?);
    records.extend(run::<f32>(
        "round_significant",
        "f32",
        f64::from(f32::EPSILON),
        figures_row,
    )?);
    records.extend(run::<f64>(
        "round_to_multiple",
        "f64",
        f64::EPSILON,
        multiple_row,
    )?);
    records.extend(run::<f32>(
        "round_to_multiple",
        "f32",
        f64::from(f32::EPSILON),
        multiple_row,
    )?);
    records.push(text_function("format_fixed", write_fixed::<f64, String>)?);
    records.push(text_function(
        "format_scientific",
        write_scientific::<f64, String>,
    )?);
    records.push(divide_function()?);
    records.sort_by_key(|r| (r.name, r.kind));
    let mut out = String::from("[\n");
    for (i, r) in records.iter().enumerate() {
        let comma = if i + 1 < records.len() { "," } else { "" };
        writeln!(
            out,
            "  {{\"name\":\"{}\",\"type\":\"{}\",\"rows\":{},\"error_rows\":{},\"worst\":{:?}}}{comma}",
            r.name, r.kind, r.rows, r.error_rows, r.worst
        )?;
    }
    out.push_str("]\n");
    Ok(out)
}

fn main() -> Result<(), Fail> {
    let text = report()?;
    match std::env::args().nth(1) {
        Some(path) => std::fs::write(path, text)?,
        None => std::io::stdout().write_all(text.as_bytes())?,
    }
    Ok(())
}
