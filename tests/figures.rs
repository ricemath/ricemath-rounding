//! Significant-figure rounding and its input rules.

#[cfg(test)]
mod common;

use ricemath_rounding::{Error, Mode, Reading, round_significant};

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
fn round_significant_replays_the_fixtures() {
    let rows = common::rows("round_significant");
    assert_eq!(rows.len(), 2940);
    for row in rows {
        assert_eq!(row.args[0], "f64");
        let reading = match row.args[4] {
            "exact" => Reading::Exact,
            "shortest" => Reading::Shortest,
            other => panic!("reading {other}"),
        };
        let got = round_significant(
            row.args[1].parse::<f64>().unwrap(),
            row.args[2].parse().unwrap(),
            mode(row.args[3]),
            reading,
        );
        if row.error == "overflow" {
            assert_eq!(
                got,
                Err(Error::Overflow {
                    function: "round_significant"
                })
            );
        } else {
            assert_eq!(
                got.unwrap().to_bits(),
                row.value.parse::<f64>().unwrap().to_bits(),
                "{:?}",
                row.args
            );
        }
    }
}

#[test]
fn input_rules_name_the_argument() {
    for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            round_significant(x, 1, Mode::HalfEven, Reading::Exact),
            Err(Error::InvalidInput { name: "x", .. })
        ));
    }
    for x in [0.0, -0.0, 1.0, f64::MAX] {
        assert!(matches!(
            round_significant(x, 0, Mode::HalfEven, Reading::Shortest),
            Err(Error::InvalidInput {
                name: "figures",
                ..
            })
        ));
    }
}

#[test]
fn zero_carry_and_large_precisions() {
    for reading in [Reading::Exact, Reading::Shortest] {
        for x in [0.0_f64, -0.0] {
            assert_eq!(
                round_significant(x, 1, Mode::Up, reading)
                    .unwrap()
                    .to_bits(),
                x.to_bits()
            );
        }
        assert_eq!(
            round_significant(9.99, 2, Mode::HalfEven, reading),
            Ok(10.0)
        );
        assert_eq!(
            round_significant(-9.99_f32, 2, Mode::HalfEven, reading),
            Ok(-10.0)
        );
        for figures in [309, 1000, 1074, 1400, u32::MAX] {
            assert_eq!(
                round_significant(f64::MAX, figures, Mode::Down, reading),
                Ok(f64::MAX)
            );
            let tiny = f64::from_bits(1);
            assert_eq!(
                round_significant(tiny, figures, Mode::HalfEven, reading),
                Ok(tiny)
            );
        }
    }
}

#[test]
fn integer_rounding_is_idempotent_for_both_float_sizes() {
    // Integer results in this range are exact in both float sizes and both readings.
    for mode in [
        Mode::HalfEven,
        Mode::HalfUp,
        Mode::HalfDown,
        Mode::Up,
        Mode::Down,
        Mode::Ceiling,
        Mode::Floor,
    ] {
        for reading in [Reading::Exact, Reading::Shortest] {
            for n in -160_i16..=160 {
                let x = f64::from(n) * 137.0;
                let single = f32::from(n) * 137.0;
                for figures in [1, 2, 3, 4, 5, 8, 16, 100, u32::MAX] {
                    let first = round_significant(x, figures, mode, reading).unwrap();
                    assert_eq!(round_significant(first, figures, mode, reading), Ok(first));
                    let first = round_significant(single, figures, mode, reading).unwrap();
                    assert_eq!(round_significant(first, figures, mode, reading), Ok(first));
                }
            }
        }
    }
}

#[test]
fn finite_bit_patterns_and_extreme_precisions_do_not_panic() {
    let mut bits = 0x1234_5678_9abc_def0_u64;
    for _ in 0..256 {
        bits = bits.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        let x = f64::from_bits(bits);
        let single = f32::from_bits(u32::try_from(bits >> 32).unwrap());
        for reading in [Reading::Exact, Reading::Shortest] {
            for mode in [
                Mode::HalfEven,
                Mode::HalfUp,
                Mode::HalfDown,
                Mode::Up,
                Mode::Down,
                Mode::Ceiling,
                Mode::Floor,
            ] {
                for figures in [1, 7, 17, 1100, u32::MAX] {
                    for (finite, result) in [
                        (
                            x.is_finite(),
                            round_significant(x, figures, mode, reading).map(f64::is_finite),
                        ),
                        (
                            single.is_finite(),
                            round_significant(single, figures, mode, reading).map(f32::is_finite),
                        ),
                    ] {
                        match result {
                            Ok(is_finite) => assert!(finite && is_finite),
                            Err(Error::InvalidInput { name, .. }) => {
                                assert!(!finite);
                                assert_eq!(name, "x");
                            }
                            Err(error) => assert_eq!(
                                error,
                                Error::Overflow {
                                    function: "round_significant"
                                }
                            ),
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn shortest_nearest_rounding_is_idempotent_across_bit_patterns() {
    let mut bits = 0xfedc_ba98_7654_3210_u64;
    for _ in 0..512 {
        bits = bits.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        let x = f64::from_bits(bits);
        let single = f32::from_bits(u32::try_from(bits >> 32).unwrap());
        for figures in [1, 2, 4, 5, 7, 8, 16, 17, 100, u32::MAX] {
            if let Ok(first) = round_significant(x, figures, Mode::HalfEven, Reading::Shortest) {
                assert_eq!(
                    round_significant(first, figures, Mode::HalfEven, Reading::Shortest),
                    Ok(first)
                );
            }
            if let Ok(first) = round_significant(single, figures, Mode::HalfEven, Reading::Shortest)
            {
                assert_eq!(
                    round_significant(first, figures, Mode::HalfEven, Reading::Shortest),
                    Ok(first)
                );
            }
        }
    }
}

#[test]
fn exact_directed_rounding_reads_the_binary_result_again() {
    // 1.2 is stored below the exact decimal, so a second downward rounding changes it.
    let first = round_significant(1.25_f64, 2, Mode::Down, Reading::Exact).unwrap();
    assert_eq!(first, 1.2);
    assert_eq!(
        round_significant(first, 2, Mode::Down, Reading::Exact),
        Ok(1.1)
    );
}
