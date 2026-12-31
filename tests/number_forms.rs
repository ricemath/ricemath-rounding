//! Number forms retain the plain rounding rules and reject invalid exact inputs.
#![cfg(test)]

use ricemath_rounding::{
    Error, Mode, Reading, round_decimals, round_significant, round_to_multiple,
    round_to_multiple_ratio, write_fixed, write_scientific,
};
use std::process::Command;

#[test]
fn integer_forms_follow_plain_rounding() {
    for value in [
        round_to_multiple_ratio(7_i32, 2_i64, Mode::HalfEven, Reading::Exact),
        round_to_multiple_ratio(7_i64, 2_i32, Mode::HalfEven, Reading::Exact),
        round_to_multiple_ratio(7_u32, 2_u64, Mode::HalfEven, Reading::Exact),
        round_to_multiple_ratio(7_u64, 2_u32, Mode::HalfEven, Reading::Exact),
    ] {
        assert_eq!(value.map(f64::to_bits), Ok(8.0_f64.to_bits()));
    }
}

#[test]
fn exact_ratios_follow_both_readings_and_every_mode() {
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
            for numerator in [-7_i32, 0, 7] {
                let exact =
                    round_to_multiple_ratio((i64::from(numerator), 10), (1, 4), mode, reading);
                let plain = round_to_multiple(f64::from(numerator) / 10.0, 0.25, mode, reading);
                assert_eq!(exact.map(f64::to_bits), plain.map(f64::to_bits));
            }
        }
    }
}

#[test]
fn invalid_exact_inputs_name_the_argument() {
    for value in [
        round_to_multiple_ratio((1, 0), 1, Mode::HalfEven, Reading::Exact),
        round_to_multiple_ratio(9_007_199_254_740_993_i64, 1, Mode::HalfEven, Reading::Exact),
    ] {
        assert!(matches!(value, Err(Error::InvalidInput { name: "x", .. })));
    }
    for value in [
        round_to_multiple_ratio(1, (1, 0), Mode::HalfEven, Reading::Exact),
        round_to_multiple_ratio(1, 0, Mode::HalfEven, Reading::Exact),
        round_to_multiple_ratio(1, -1, Mode::HalfEven, Reading::Exact),
        round_to_multiple_ratio(1, 9_007_199_254_740_993_i64, Mode::HalfEven, Reading::Exact),
    ] {
        assert!(matches!(
            value,
            Err(Error::InvalidInput { name: "step", .. })
        ));
    }
}

#[test]
fn exact_number_conversion_refuses_inexact_integers_and_zero_denominators() {
    use ricemath_rounding::{ExactNumber, Fraction};

    let limit = 9_007_199_254_740_992_i64;
    assert_eq!(limit.to_f64(), Some(9_007_199_254_740_992.0));
    assert_eq!(9_007_199_254_740_993_i64.to_f64(), None);
    assert_eq!(u64::MAX.to_f64(), None);
    assert_eq!(i32::MIN.to_f64(), Some(-2_147_483_648.0));
    assert_eq!(7_u32.to_f64(), Some(7.0));
    assert_eq!(
        (1, 3).to_f64(),
        Fraction::new(1, 3).and_then(Fraction::to_float)
    );
    assert_eq!((1, 0).to_f64(), None);
}

#[test]
fn plain_functions_keep_native_f32_forms() {
    assert_eq!(
        round_decimals(1.25_f32, 1, Mode::HalfEven, Reading::Exact).map(f32::to_bits),
        Ok(1.2_f32.to_bits()),
    );
    assert_eq!(
        round_significant(1250.0_f32, 2, Mode::HalfUp, Reading::Exact).map(f32::to_bits),
        Ok(1300.0_f32.to_bits()),
    );
    assert_eq!(
        round_to_multiple(7.0_f32, 2.0, Mode::HalfEven, Reading::Exact).map(f32::to_bits),
        Ok(8.0_f32.to_bits()),
    );
    let mut text = String::new();
    write_fixed(1.25_f32, 1, Mode::HalfEven, Reading::Exact, &mut text).unwrap();
    assert_eq!(text, "1.2");
    text.clear();
    write_scientific(1250.0_f32, 1, Mode::HalfEven, Reading::Exact, &mut text).unwrap();
    assert_eq!(text, "1.2e3");
}

#[test]
fn manifests_are_complete_and_current() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/gen_number_forms.py").is_file() {
        return;
    }
    for module in ["decimals", "figures", "format", "multiple"] {
        let manifest = root.join(format!("docs/number-forms/{module}.tsv"));
        let text = std::fs::read_to_string(manifest).expect("module has a number form list");
        assert!(!text.split_whitespace().any(|cell| cell == "?"));
    }
    let result = Command::new("python3")
        .args(["-I", "tools/gen_number_forms.py", "--check", "--complete"])
        .current_dir(root)
        .output()
        .expect("number form check runs");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}
