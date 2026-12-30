//! The plain calls and their results do not change: `tests/data/plain_api.tsv` has each call and its result.
//! `{:?}` of a float is the shortest text that gives the same bits. The gate runs this test on x86-64 and on
//! ARM64, so the file also proves the same bits on both. After a wanted change run it with `WRITE_PINS=1`.

use core::fmt::Debug;
use ricemath_rounding::*;
use std::collections::BTreeMap;

/// The call as text, and its result. A buffer that the call fills is a part of the result.
macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}

fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}

/// Calls `write_fixed` and returns the text.
fn fixed<T: Float>(x: T, decimals: u32, mode: Mode, reading: Reading) -> Result<String, Error> {
    let mut out = String::new();
    write_fixed(x, decimals, mode, reading, &mut out).map(|()| out)
}

/// Calls `write_scientific` and returns the text.
fn scientific<T: Float>(
    x: T,
    decimals: u32,
    mode: Mode,
    reading: Reading,
) -> Result<String, Error> {
    let mut out = String::new();
    write_scientific(x, decimals, mode, reading, &mut out).map(|()| out)
}

fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}

/// The calls of `old` that are absent or have another result in `new`. A new call is not a change.
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}

fn decimal_calls() -> Vec<(&'static str, String)> {
    pins! {
        round_decimals(2.675_f64, 2, Mode::HalfUp, Reading::Exact);
        round_decimals(2.675_f64, 2, Mode::HalfUp, Reading::Shortest);
        round_decimals(1.005_f64, 2, Mode::HalfEven, Reading::Exact);
        round_decimals(0.1234567891234_f64, 7, Mode::HalfEven, Reading::Shortest);
        round_decimals(-8.345_f64, 2, Mode::Floor, Reading::Exact);
        round_decimals(-8.345_f64, 2, Mode::Ceiling, Reading::Exact);
        round_decimals(1234.5678_f64, -2, Mode::Up, Reading::Exact);
        round_decimals(1234.5678_f64, -2, Mode::Down, Reading::Shortest);
        round_decimals(0.285_f64, 2, Mode::HalfDown, Reading::Exact);
        round_decimals(2.675_f32, 2, Mode::HalfUp, Reading::Exact);
        round_decimals(0.1_f32, 8, Mode::HalfEven, Reading::Shortest);
        round_decimals(1.0e300_f64, 3, Mode::HalfEven, Reading::Exact);
        round_decimals(5.0e-324_f64, 320, Mode::Up, Reading::Exact);
        round_decimals(f64::NAN, 2, Mode::HalfUp, Reading::Exact);
        round_decimals(1.5_f64, 1101, Mode::HalfUp, Reading::Exact);
    }
    .to_vec()
}

fn figure_calls() -> Vec<(&'static str, String)> {
    pins! {
        round_significant(9.987_654_321_f64, 3, Mode::HalfEven, Reading::Exact);
        round_significant(9.987_654_321_f64, 3, Mode::HalfEven, Reading::Shortest);
        round_significant(0.001_234_567_f64, 4, Mode::HalfUp, Reading::Exact);
        round_significant(123_456.789_f64, 2, Mode::Down, Reading::Shortest);
        round_significant(-123_456.789_f64, 5, Mode::Floor, Reading::Exact);
        round_significant(-0.000_314_159_f64, 3, Mode::Up, Reading::Shortest);
        round_significant(1250.0_f32, 2, Mode::HalfUp, Reading::Exact);
        round_significant(0.7_f32, 5, Mode::HalfEven, Reading::Exact);
        round_significant(1.7976931348623157e308_f64, 5, Mode::Up, Reading::Exact);
        round_significant(0.3_f64, 0, Mode::Up, Reading::Exact);
    }
    .to_vec()
}

fn multiple_calls() -> Vec<(&'static str, String)> {
    pins! {
        round_to_multiple(0.7_f64, 0.25, Mode::Up, Reading::Exact);
        round_to_multiple(-2.513_f64, 0.05, Mode::Ceiling, Reading::Exact);
        round_to_multiple(17.3_f64, 0.1, Mode::HalfEven, Reading::Shortest);
        round_to_multiple(17.3_f64, 0.1, Mode::HalfEven, Reading::Exact);
        round_to_multiple(123.456_f64, 7.0, Mode::HalfUp, Reading::Exact);
        round_to_multiple(0.333_f32, 0.05, Mode::HalfDown, Reading::Exact);
        round_to_multiple(1.0e20_f64, 3.0e-5, Mode::Down, Reading::Shortest);
        round_to_multiple(1.5_f64, 0.0, Mode::Down, Reading::Exact);
        divide_rounded(7, 2, Mode::HalfEven);
        divide_rounded(-25, 10, Mode::HalfEven);
        divide_rounded(-25, 3, Mode::Floor);
        divide_rounded(15, -2, Mode::Ceiling);
        divide_rounded(i64::MIN, -1, Mode::Up);
        divide_rounded(i64::MAX, 7, Mode::HalfUp);
        divide_rounded(1, 0, Mode::Up);
    }
    .to_vec()
}

fn text_calls() -> Vec<(&'static str, String)> {
    pins! {
        fixed(2.675_f64, 2, Mode::HalfEven, Reading::Exact);
        fixed(2.675_f64, 2, Mode::HalfEven, Reading::Shortest);
        fixed(-0.004_f64, 2, Mode::HalfEven, Reading::Exact);
        fixed(1234.5678_f64, 0, Mode::Up, Reading::Exact);
        fixed(0.1_f32, 12, Mode::HalfUp, Reading::Exact);
        fixed(f64::INFINITY, 2, Mode::HalfUp, Reading::Exact);
        scientific(123_456.789_f64, 3, Mode::HalfEven, Reading::Exact);
        scientific(0.000_123_456_789_f64, 4, Mode::HalfUp, Reading::Shortest);
        scientific(-9.9996_f64, 3, Mode::HalfUp, Reading::Exact);
        scientific(0.3_f32, 9, Mode::Down, Reading::Exact);
        scientific(5.0e-324_f64, 5, Mode::Ceiling, Reading::Exact);
        scientific(f64::NAN, 2, Mode::HalfUp, Reading::Exact);
    }
    .to_vec()
}

fn calls() -> String {
    let mut out = String::new();
    let all = [
        decimal_calls(),
        figure_calls(),
        multiple_calls(),
        text_calls(),
    ]
    .concat();
    for (call, result) in all {
        let call: Vec<&str> = call.split_whitespace().collect();
        out += &(call.join(" ") + "\t" + &result + "\n");
    }
    out
}

#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(path, calls()).unwrap();
    }
    let changed = changes(&std::fs::read_to_string(path).unwrap(), &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(
        changes("f(1.0)\t2.0\n", "f(1.0)\t2.0\ng(1.0)\t3.0\n"),
        [""; 0]
    );
    for new in ["f(1.0)\t2.0000000000000004\n", ""] {
        assert!(changes("f(1.0)\t2.0\n", new)[0].starts_with("f(1.0): was 2.0"));
    }
}
