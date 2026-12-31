//! First-order uncertainty preserves the plain result and rejects rounding jumps.
#![cfg(test)]

use ricemath_rounding::{
    Measured, Mode, PropagationError, Reading, UncertainError, round_decimals, round_decimals_u,
    round_significant, round_significant_u, round_to_multiple, round_to_multiple_u,
};

#[test]
fn constant_regions_have_the_analytic_zero_slope() {
    for reading in [Reading::Exact, Reading::Shortest] {
        let x = Measured::new(1.23, 0.001).unwrap();
        let a = round_decimals_u(x, 1, Mode::HalfEven, reading).unwrap();
        let b = round_significant_u(x, 2, Mode::HalfEven, reading).unwrap();
        let c = round_to_multiple_u(x, Measured::exact(0.5), Mode::HalfEven, reading).unwrap();
        for (result, plain) in [
            (a, round_decimals(x.value(), 1, Mode::HalfEven, reading)),
            (b, round_significant(x.value(), 2, Mode::HalfEven, reading)),
            (
                c,
                round_to_multiple(x.value(), 0.5, Mode::HalfEven, reading),
            ),
        ] {
            assert_eq!(result.value.to_bits(), plain.unwrap().to_bits());
            assert_eq!(result.std_dev, 0.0);
        }
    }
}

#[test]
fn measured_step_has_the_analytic_multiplier_slope() {
    let result = round_to_multiple_u(
        Measured::new(7.1, 0.01).unwrap(),
        Measured::new(2.0, 0.001).unwrap(),
        Mode::HalfEven,
        Reading::Exact,
    )
    .unwrap();
    assert_eq!(result.value.to_bits(), 8.0_f64.to_bits());
    assert!((result.std_dev - 0.004).abs() <= 0.004e-6);
}

#[test]
fn rounding_jumps_are_unavailable() {
    let x = Measured::new(1.25, 0.01).unwrap();
    for result in [
        round_decimals_u(x, 1, Mode::HalfEven, Reading::Exact),
        round_significant_u(x, 2, Mode::HalfEven, Reading::Exact),
        round_to_multiple_u(x, Measured::exact(0.5), Mode::HalfEven, Reading::Exact),
    ] {
        assert!(matches!(
            result,
            Err(PropagationError::Uncertain(UncertainError::Unavailable(_)))
        ));
    }
}

#[test]
fn exact_inputs_keep_signed_zero_and_plain_errors() {
    for reading in [Reading::Exact, Reading::Shortest] {
        let x = Measured::exact(-0.0);
        for result in [
            round_decimals_u(x, 1, Mode::Floor, reading),
            round_significant_u(x, 2, Mode::Floor, reading),
            round_to_multiple_u(x, Measured::exact(0.5), Mode::Floor, reading),
        ] {
            let result = result.unwrap();
            assert_eq!(result.value.to_bits(), (-0.0_f64).to_bits());
            assert_eq!(result.std_dev, 0.0);
        }
    }
    assert!(matches!(
        round_significant_u(Measured::exact(1.0), 0, Mode::HalfEven, Reading::Exact),
        Err(PropagationError::Plain(_))
    ));
    assert!(matches!(
        round_to_multiple_u(
            Measured::exact(1.0),
            Measured::exact(0.0),
            Mode::HalfEven,
            Reading::Exact
        ),
        Err(PropagationError::Plain(_))
    ));
}

#[test]
fn exact_forms_match_all_plain_modes_and_readings_bit_for_bit() {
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
            for x in [-7.1_f64, -1.25, -0.0, 0.0, 1.25, 7.1] {
                for (result, plain) in [
                    (
                        round_decimals_u(Measured::exact(x), 1, mode, reading),
                        round_decimals(x, 1, mode, reading),
                    ),
                    (
                        round_significant_u(Measured::exact(x), 2, mode, reading),
                        round_significant(x, 2, mode, reading),
                    ),
                    (
                        round_to_multiple_u(
                            Measured::exact(x),
                            Measured::exact(0.5),
                            mode,
                            reading,
                        ),
                        round_to_multiple(x, 0.5, mode, reading),
                    ),
                ] {
                    let result = result.unwrap();
                    assert_eq!(result.value.to_bits(), plain.unwrap().to_bits());
                    assert_eq!(result.std_dev, 0.0);
                    assert_eq!(result.warning, None);
                }
            }
        }
    }
}

#[test]
fn uncertain_step_at_a_jump_is_unavailable_and_near_domain_warns() {
    let jump = round_to_multiple_u(
        Measured::exact(3.0),
        Measured::new(2.0, 0.01).unwrap(),
        Mode::HalfEven,
        Reading::Exact,
    );
    assert!(matches!(
        jump,
        Err(PropagationError::Uncertain(UncertainError::Unavailable(_)))
    ));
    let near = round_to_multiple_u(
        Measured::exact(7.1),
        Measured::new(2.0, 1.1).unwrap(),
        Mode::HalfEven,
        Reading::Exact,
    )
    .unwrap();
    assert_eq!(near.warning.unwrap().input, "step");
    assert!((near.std_dev - 4.4).abs() < 4.4e-6);
}
