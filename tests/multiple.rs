//! Rounding to a multiple and integer division: fixtures, properties and input rules.

#[cfg(test)]
mod common;

use ricemath_rounding::{Error, Mode, Reading, divide_rounded, round_to_multiple};

const MODES: [Mode; 7] = [
    Mode::HalfEven,
    Mode::HalfUp,
    Mode::HalfDown,
    Mode::Up,
    Mode::Down,
    Mode::Ceiling,
    Mode::Floor,
];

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

#[test]
fn round_to_multiple_replays_the_fixtures() {
    for row in common::rows("round_to_multiple") {
        assert_eq!(row.args[0], "f64");
        let reading = match row.args[4] {
            "exact" => Reading::Exact,
            "shortest" => Reading::Shortest,
            other => panic!("reading {other}"),
        };
        let got = round_to_multiple(
            row.args[1].parse::<f64>().unwrap(),
            row.args[2].parse::<f64>().unwrap(),
            mode(row.args[3]),
            reading,
        );
        assert_eq!(
            got.unwrap().to_bits(),
            row.value.parse::<f64>().unwrap().to_bits(),
            "{:?}",
            row.args
        );
    }
}

#[test]
fn divide_rounded_replays_the_fixtures() {
    for row in common::rows("divide_rounded") {
        let got = divide_rounded(
            row.args[0].parse().unwrap(),
            row.args[1].parse().unwrap(),
            mode(row.args[2]),
        );
        assert_eq!(got, Ok(row.value.parse().unwrap()), "{:?}", row.args);
    }
}

#[test]
fn input_rules_name_the_argument() {
    for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            round_to_multiple(x, 1.0, Mode::HalfEven, Reading::Exact),
            Err(Error::InvalidInput { name: "x", .. })
        ));
    }
    for step in [0.0, -0.0, -1.0, f64::NAN, f64::INFINITY] {
        for reading in [Reading::Exact, Reading::Shortest] {
            assert!(matches!(
                round_to_multiple(1.0, step, Mode::HalfEven, reading),
                Err(Error::InvalidInput { name: "step", .. })
            ));
        }
    }
    assert!(matches!(
        divide_rounded(5, 0, Mode::Up),
        Err(Error::InvalidInput { name: "b", .. })
    ));
    for mode in MODES {
        assert_eq!(divide_rounded(i64::MIN, 1, mode), Ok(i64::MIN));
        assert_eq!(
            divide_rounded(i64::MIN, -1, mode),
            Err(Error::Overflow {
                function: "divide_rounded"
            })
        );
        assert!(divide_rounded(i64::MIN, i64::MIN, mode).is_ok());
        assert!(divide_rounded(i64::MAX, i64::MIN, mode).is_ok());
    }
}

#[test]
fn zero_keeps_its_sign_and_overflow_is_an_error() {
    for reading in [Reading::Exact, Reading::Shortest] {
        for x in [0.0_f64, -0.0] {
            let got = round_to_multiple(x, 0.5, Mode::Up, reading).unwrap();
            assert_eq!(got.to_bits(), x.to_bits());
        }
        let got = round_to_multiple(-0.3_f64, 5.0, Mode::Down, reading).unwrap();
        assert_eq!(got.to_bits(), (-0.0_f64).to_bits());
        assert_eq!(
            round_to_multiple(f64::MAX, f64::MAX, Mode::Up, reading),
            Ok(f64::MAX)
        );
        assert_eq!(
            round_to_multiple(f64::MAX, 1.0e308, Mode::Up, reading),
            Err(Error::Overflow {
                function: "round_to_multiple"
            })
        );
        let tiny = f64::from_bits(1);
        assert_eq!(round_to_multiple(tiny, tiny, Mode::Up, reading), Ok(tiny));
        assert_eq!(
            round_to_multiple(f64::MAX, tiny, Mode::Down, reading),
            Ok(f64::MAX)
        );
        assert_eq!(
            round_to_multiple(tiny, f64::MAX, Mode::Down, reading),
            Ok(0.0)
        );
        assert_eq!(
            round_to_multiple(1.5_f32, 0.5, Mode::Down, reading),
            Ok(1.5)
        );
    }
}

#[test]
fn exact_and_shortest_readings_differ_where_they_should() {
    // 0.3 is below the decimal 0.3 and 0.1 is above the decimal 0.1: the exact ratio is under 3.
    assert_eq!(
        round_to_multiple(0.3_f64, 0.1, Mode::Down, Reading::Exact),
        Ok(0.2)
    );
    assert_eq!(
        round_to_multiple(0.3_f64, 0.1, Mode::Down, Reading::Shortest),
        Ok(0.3)
    );
    // The f32 value of 0.7 is below seven times the f32 value of 0.1.
    assert_eq!(
        round_to_multiple(0.7_f32, 0.1, Mode::Down, Reading::Exact),
        Ok(0.6)
    );
    assert_eq!(
        round_to_multiple(0.7_f32, 0.1, Mode::Down, Reading::Shortest),
        Ok(0.7)
    );
}

#[test]
fn each_result_is_within_one_step_of_x() {
    let mut bits = 0x1234_5678_9abc_def0_u64;
    let mut next = move || {
        bits = bits.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        bits >> 8
    };
    for _ in 0..400 {
        // The result is a float, so the float difference can exceed the step by one ulp of x. Sizes that the fixtures lack: many binary exponents, both signs, both float sizes.
        let sign = (next() & 1) << 63;
        let x = f64::from_bits(sign | ((next() % 80 + 1000) << 52) | (next() & ((1 << 52) - 1)));
        let step = f64::from_bits(((next() % 80 + 1000) << 52) | (next() & ((1 << 52) - 1)));
        let single = f32::from_bits(u32::try_from(next() & 0x7fff).unwrap() | 0x3f80_0000);
        let step32 = f32::from_bits(u32::try_from(next() & 0x7fff).unwrap() | 0x3e80_0000);
        for reading in [Reading::Exact, Reading::Shortest] {
            for mode in MODES {
                let got = round_to_multiple(x, step, mode, reading).unwrap();
                let slack = x.abs() * f64::EPSILON;
                assert!((got - x).abs() <= step + slack, "{x} {step} {mode:?}");
                let got = round_to_multiple(single, step32, mode, reading).unwrap();
                let gap = (f64::from(got) - f64::from(single)).abs();
                let slack = f64::from(single.abs()) * f64::from(f32::EPSILON);
                assert!(gap <= f64::from(step32) + slack, "{single} {step32}");
            }
            let near = round_to_multiple(x, step, Mode::HalfEven, reading).unwrap();
            let up = round_to_multiple(x, step, Mode::Up, reading).unwrap();
            let down = round_to_multiple(x, step, Mode::Down, reading).unwrap();
            assert!(down.abs() <= near.abs() && near.abs() <= up.abs());
        }
    }
}

#[test]
fn integer_division_matches_the_exact_rule() {
    let mut state = 7_u64;
    let mut next = move || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        i64::from_ne_bytes(state.to_ne_bytes()) >> (state % 60)
    };
    for _ in 0..2000 {
        let (a, b) = (next(), next());
        if b == 0 {
            continue;
        }
        let (wa, wb) = (i128::from(a), i128::from(b));
        let down = i128::from(divide_rounded(a, b, Mode::Down).unwrap());
        assert_eq!(down, wa / wb);
        let low = i128::from(divide_rounded(a, b, Mode::Floor).unwrap());
        let high = i128::from(divide_rounded(a, b, Mode::Ceiling).unwrap());
        assert!(low <= high && high - low <= 1);
        for mode in MODES {
            let got = i128::from(divide_rounded(a, b, mode).unwrap());
            // The error is under one unit of b, and a half mode is at most a half unit.
            assert!((got * wb - wa).abs() < wb.abs());
            if matches!(mode, Mode::HalfEven | Mode::HalfUp | Mode::HalfDown) {
                assert!((got * wb - wa).abs() * 2 <= wb.abs());
            }
        }
    }
}
