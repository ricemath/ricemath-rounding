//! Tests for the C boundary.
use ricemath_rounding_capi::{Detail, rm_rounding_round_decimals};

#[test]
fn invalid_input_keeps_output() {
    let mut out = 19.0;
    let mut detail = Detail::default();
    // SAFETY: Both output pointers refer to separate live values.
    let status = unsafe {
        rm_rounding_round_decimals(f64::NAN, 2, 0, 0, &raw mut out, &raw mut detail)
    };
    assert_eq!(status, 1);
    assert_eq!(out.to_bits(), 19.0_f64.to_bits());
    assert_eq!(detail.kind, 1);
    assert_eq!(detail.argument[0], b'x');
}
