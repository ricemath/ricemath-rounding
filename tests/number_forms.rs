//! Generated number forms keep the plain rounding rules.
#![cfg(test)]

use ricemath_rounding::{Mode, Reading, round_decimals_ratio, round_significant_ratio, round_to_multiple_ratio};

#[test]
fn integer_forms_follow_plain_rounding() {
    assert_eq!(round_decimals_ratio(1250_i32, -2, Mode::HalfEven, Reading::Exact), Ok(1200.0));
    assert_eq!(round_significant_ratio(1250_i64, 2, Mode::HalfUp, Reading::Exact), Ok(1300.0));
    assert_eq!(round_to_multiple_ratio(7_i32, 2_i64, Mode::HalfEven, Reading::Exact), Ok(8.0));
}
