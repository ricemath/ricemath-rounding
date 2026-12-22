//! `write_fixed` and `write_scientific` against the fixtures and against `round_decimals`.

#[cfg(test)]
mod common;

use core::fmt::{self, Write};

use ricemath_rounding::{Error, Mode, Reading, round_decimals, write_fixed, write_scientific};

#[cfg(test)]
const MODES: [(&str, Mode); 7] = [
    ("half_even", Mode::HalfEven),
    ("half_up", Mode::HalfUp),
    ("half_down", Mode::HalfDown),
    ("up", Mode::Up),
    ("down", Mode::Down),
    ("ceiling", Mode::Ceiling),
    ("floor", Mode::Floor),
];

#[cfg(test)]
fn mode(name: &str) -> Mode {
    MODES.iter().find(|m| m.0 == name).expect("mode").1
}

#[cfg(test)]
fn replay(function: &str, write: fn(f64, u32, Mode, Reading, &mut String) -> Result<(), Error>) {
    let rows = common::rows(function);
    assert!(rows.len() > 600);
    for r in &rows {
        let x: f64 = r.args[0].parse().unwrap();
        let mut text = String::new();
        write(
            x,
            r.args[1].parse().unwrap(),
            mode(r.args[2]),
            Reading::Exact,
            &mut text,
        )
        .unwrap();
        assert_eq!(text, r.value, "{:?}", r.args);
    }
}

#[test]
fn format_fixed_replays_the_fixtures() {
    replay("format_fixed", write_fixed::<f64, String>);
}

#[test]
fn format_scientific_replays_the_fixtures() {
    replay("format_scientific", write_scientific::<f64, String>);
}

#[test]
fn fixed_text_reads_back_as_round_decimals() {
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    for i in 0..4000_u32 {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let scale = f64::from(i32::try_from(state >> 59).unwrap() - 8);
        let mantissa = f64::from(u32::try_from((state >> 16) & 0xF_FFFF).unwrap()) - 524_288.0;
        let x = mantissa * 10f64.powf(scale) / 1000.0;
        let decimals = i % 9;
        let (name, m) = MODES[usize::try_from(i % 7).unwrap()];
        let reading = if i % 2 == 0 {
            Reading::Exact
        } else {
            Reading::Shortest
        };
        let mut text = String::new();
        write_fixed(x, decimals, m, reading, &mut text).unwrap();
        let expected = round_decimals(x, i32::try_from(decimals).unwrap(), m, reading).unwrap();
        let back: f64 = text.parse().unwrap();
        assert_eq!(
            back.to_string(),
            expected.to_string(),
            "{x} {decimals} {name}"
        );
        let places = text.split_once('.').map_or(0, |p| p.1.len());
        assert_eq!(places, usize::try_from(decimals).unwrap(), "{text}");
        let mut sci = String::new();
        write_scientific(x, decimals, m, reading, &mut sci).unwrap();
        let (digits, _) = sci.split_once('e').unwrap();
        assert_eq!(
            digits.split_once('.').map_or(0, |p| p.1.len()),
            usize::try_from(decimals).unwrap()
        );
    }
}

#[test]
fn edge_cases() {
    let fixed = |x: f64, d, m, r| {
        let mut t = String::new();
        write_fixed(x, d, m, r, &mut t).unwrap();
        t
    };
    let sci = |x: f64, d, m, r| {
        let mut t = String::new();
        write_scientific(x, d, m, r, &mut t).unwrap();
        t
    };
    assert_eq!(fixed(0.0, 2, Mode::HalfEven, Reading::Exact), "0.00");
    assert_eq!(fixed(-0.0, 1, Mode::HalfEven, Reading::Exact), "-0.0");
    assert_eq!(fixed(9.99, 1, Mode::HalfUp, Reading::Exact), "10.0");
    assert_eq!(fixed(0.5, 0, Mode::HalfUp, Reading::Exact), "1");
    assert_eq!(fixed(2.675, 2, Mode::HalfUp, Reading::Shortest), "2.68");
    assert_eq!(
        fixed(1e21, 0, Mode::Down, Reading::Shortest),
        "1000000000000000000000"
    );
    assert_eq!(sci(0.0, 2, Mode::Up, Reading::Exact), "0.00e0");
    assert_eq!(sci(-0.0, 0, Mode::Up, Reading::Exact), "-0e0");
    assert_eq!(sci(9.99, 1, Mode::HalfUp, Reading::Exact), "1.0e1");
    assert_eq!(sci(0.0999, 1, Mode::HalfUp, Reading::Exact), "1.0e-1");
    assert_eq!(sci(f64::MAX, 3, Mode::Down, Reading::Shortest), "1.797e308");
    assert!(sci(5e-324, 2, Mode::Down, Reading::Exact).ends_with("e-324"));
}

#[cfg(test)]
struct Failing;

#[cfg(test)]
impl Write for Failing {
    fn write_str(&mut self, _: &str) -> fmt::Result {
        Err(fmt::Error)
    }
}

#[test]
fn input_rules_and_no_panic() {
    let mut t = String::new();
    let bad = write_fixed(f64::NAN, 1, Mode::Up, Reading::Exact, &mut t);
    assert!(matches!(bad, Err(Error::InvalidInput { name: "x", .. })));
    let bad = write_scientific(f64::INFINITY, 1, Mode::Up, Reading::Exact, &mut t);
    assert!(matches!(bad, Err(Error::InvalidInput { name: "x", .. })));
    let bad = write_fixed(1.0, 1101, Mode::Up, Reading::Exact, &mut t);
    assert!(matches!(
        bad,
        Err(Error::InvalidInput {
            name: "decimals",
            ..
        })
    ));
    let bad = write_scientific(1.0, u32::MAX, Mode::Up, Reading::Exact, &mut t);
    assert!(matches!(
        bad,
        Err(Error::InvalidInput {
            name: "decimals",
            ..
        })
    ));
    assert_eq!(t, "");
    let bad = write_fixed(1.0, 2, Mode::Up, Reading::Exact, &mut Failing);
    assert_eq!(bad, Err(Error::Write));
    let bad = write_scientific(1.0, 2, Mode::Up, Reading::Exact, &mut Failing);
    assert_eq!(bad, Err(Error::Write));
    for x in [f64::MIN_POSITIVE, 5e-324, f64::MAX, -f64::MAX, 1e-5] {
        for d in [0, 1, 17, 1100] {
            let mut t = String::new();
            assert!(write_fixed(x, d, Mode::HalfEven, Reading::Exact, &mut t).is_ok());
            assert!(write_scientific(x, d, Mode::HalfEven, Reading::Shortest, &mut t).is_ok());
        }
    }
}
