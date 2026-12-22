//! The seed functions against the fixtures.

#[cfg(test)]
mod common;

use ricemath_rounding::{Error, Float, Mode, Reading, round_decimals};

#[cfg(test)]
fn mode(name: &str) -> Mode {
    match name {
        "half_even" => Mode::HalfEven,
        "half_up" => Mode::HalfUp,
        "half_down" => Mode::HalfDown,
        "up" => Mode::Up,
        "down" => Mode::Down,
        "ceiling" => Mode::Ceiling,
        "floor" => Mode::Floor,
        other => panic!("mode {other}"),
    }
}

#[cfg(test)]
fn check<T: Float>(r: &common::Row) {
    let reading = if r.args[4] == "exact" {
        Reading::Exact
    } else {
        Reading::Shortest
    };
    let x = T::parse(r.args[1]).unwrap();
    let got = round_decimals(x, r.args[2].parse().unwrap(), mode(r.args[3]), reading);
    if r.error == "overflow" {
        assert!(matches!(got, Err(Error::Overflow { .. })), "{:?}", r.args);
    } else {
        // `Display` of a float is unique for each value and shows the sign of 0.
        let expected = T::parse(r.value).unwrap();
        assert_eq!(
            got.unwrap().to_string(),
            expected.to_string(),
            "{:?}",
            r.args
        );
    }
}

#[test]
fn round_decimals_replays_the_fixtures() {
    let rows = common::rows("round_decimals");
    assert!(rows.len() > 6000);
    for r in &rows {
        if r.args[0] == "f32" {
            check::<f32>(r);
        } else {
            check::<f64>(r);
        }
    }
}

#[test]
fn input_rules() {
    let round = |x, d| round_decimals(x, d, Mode::HalfEven, Reading::Exact);
    assert!(round(f64::NAN, 0).is_err());
    assert!(round(f64::INFINITY, 0).is_err());
    assert!(round(1.0, 1101).is_err());
    assert!(round(1.0, i32::MIN).is_err());
}
