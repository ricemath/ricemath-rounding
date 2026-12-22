//! Tests for the C boundary.
use ricemath_rounding_capi::{Detail, rm_rounding_round_decimals};

#[test]
fn invalid_input_keeps_output() {
    let mut out = 19.0;
    let mut detail = Detail::default();
    // SAFETY: Both output pointers refer to separate live values.
    let status =
        unsafe { rm_rounding_round_decimals(f64::NAN, 2, 0, 0, &raw mut out, &raw mut detail) };
    assert_eq!(status, 1);
    assert_eq!(out.to_bits(), 19.0_f64.to_bits());
    assert_eq!(detail.kind, 1);
    assert_eq!(detail.argument[0], b'x');
}

#[cfg(test)]
fn check_detail(status: i32, detail: &Detail, kind: i32, argument: &str, reason: &str) {
    assert_eq!(status, kind);
    assert_eq!(detail.kind, kind);
    let name = detail.argument.split(|&b| b == 0).next().unwrap();
    let rule = detail.reason.split(|&b| b == 0).next().unwrap();
    assert_eq!(name, argument.as_bytes());
    assert_eq!(rule, reason.as_bytes());
}

macro_rules! ffi {
    ($call:expr) => {{
        // SAFETY: Each test supplies disjoint writable output regions, or a null error input.
        unsafe { $call }
    }};
}

macro_rules! scalar_errors {
    ($test:ident, $float:ty, $dec:ident, $sig:ident, $mult:ident) => {
        #[test]
        fn $test() {
            use ricemath_rounding_capi::{$dec, $mult, $sig};
            let mut out: $float = 19.0;
            let mut d = Detail::default();
            let s = ffi!($dec(1.0, 0, 0, 0, core::ptr::null_mut(), &raw mut d));
            check_detail(s, &d, 4, "out", "must not be null");
            let s = ffi!($dec(1.0, 0, 7, 0, &raw mut out, &raw mut d));
            check_detail(s, &d, 1, "mode", "must be from 0 to 6");
            let s = ffi!($dec(1.0, 0, 0, -1, &raw mut out, &raw mut d));
            check_detail(s, &d, 1, "reading", "must be 0 or 1");
            let s = ffi!($dec(1.0, i32::MIN, 0, 0, &raw mut out, &raw mut d));
            check_detail(s, &d, 1, "decimals", "must be from -1100 to 1100");
            let s = ffi!($sig(1.0, 0, 0, 0, &raw mut out, &raw mut d));
            check_detail(s, &d, 1, "figures", "must be positive");
            let s = ffi!($sig(<$float>::INFINITY, 1, 0, 0, &raw mut out, &raw mut d));
            check_detail(s, &d, 1, "x", "must be finite");
            let s = ffi!($sig(1.0, 1, 0, 0, core::ptr::null_mut(), &raw mut d));
            check_detail(s, &d, 4, "out", "must not be null");
            let s = ffi!($mult(1.0, 0.0, 0, 0, &raw mut out, &raw mut d));
            check_detail(s, &d, 1, "step", "must be finite and greater than zero");
            let s = ffi!($mult(<$float>::NAN, 1.0, 0, 0, &raw mut out, &raw mut d));
            check_detail(s, &d, 1, "x", "must be finite");
            let s = ffi!($mult(1.0, 1.0, 0, 0, core::ptr::null_mut(), &raw mut d));
            check_detail(s, &d, 4, "out", "must not be null");
            let sentinel: $float = 19.0;
            assert_eq!(out.to_bits(), sentinel.to_bits());
        }
    };
}
scalar_errors!(
    scalar_f64_errors,
    f64,
    rm_rounding_round_decimals,
    rm_rounding_round_significant,
    rm_rounding_round_to_multiple
);
scalar_errors!(
    scalar_f32_errors,
    f32,
    rm_rounding_round_decimals_f32,
    rm_rounding_round_significant_f32,
    rm_rounding_round_to_multiple_f32
);

macro_rules! text_errors {
    ($pointers:ident, $inputs:ident, $sizes:ident, $float:ty, $fixed:ident, $sci:ident) => {
        #[test]
        fn $pointers() {
            use ricemath_rounding_capi::{$fixed, $sci};
            for call in [$fixed, $sci] {
                let mut out = [b'!'; 32];
                let mut needed = 99;
                let mut d = Detail::default();
                let s = ffi!(call(
                    1.25,
                    2,
                    0,
                    0,
                    out.as_mut_ptr(),
                    32,
                    core::ptr::null_mut(),
                    &raw mut d,
                ));
                check_detail(s, &d, 4, "needed", "must not be null");
                let s = ffi!(call(
                    1.25,
                    2,
                    0,
                    0,
                    core::ptr::null_mut(),
                    1,
                    &raw mut needed,
                    &raw mut d,
                ));
                check_detail(
                    s,
                    &d,
                    4,
                    "out",
                    "must not be null when capacity is not zero",
                );
                let s = ffi!(call(
                    1.25,
                    2,
                    0,
                    0,
                    out.as_mut_ptr(),
                    1,
                    &raw mut needed,
                    &raw mut d,
                ));
                check_detail(
                    s,
                    &d,
                    2,
                    "out",
                    "buffer is too short; query the needed size",
                );
                assert_eq!(out, [b'!'; 32]);
                assert_eq!(needed, 99);
            }
        }
        #[test]
        fn $inputs() {
            use ricemath_rounding_capi::{$fixed, $sci};
            for call in [$fixed, $sci] {
                let mut out = [b'!'; 32];
                let mut needed = 99;
                let mut d = Detail::default();
                let s = ffi!(call(
                    <$float>::NAN,
                    2,
                    0,
                    0,
                    out.as_mut_ptr(),
                    32,
                    &raw mut needed,
                    &raw mut d,
                ));
                check_detail(s, &d, 1, "x", "must be finite");
                let s = ffi!(call(
                    1.25,
                    u32::MAX,
                    0,
                    0,
                    out.as_mut_ptr(),
                    32,
                    &raw mut needed,
                    &raw mut d,
                ));
                check_detail(s, &d, 1, "decimals", "must be at most 1100");
                let s = ffi!(call(
                    1.25,
                    2,
                    i32::MIN,
                    0,
                    out.as_mut_ptr(),
                    32,
                    &raw mut needed,
                    &raw mut d,
                ));
                check_detail(s, &d, 1, "mode", "must be from 0 to 6");
                let s = ffi!(call(
                    1.25,
                    2,
                    0,
                    i32::MAX,
                    out.as_mut_ptr(),
                    32,
                    &raw mut needed,
                    &raw mut d,
                ));
                check_detail(s, &d, 1, "reading", "must be 0 or 1");
                assert_eq!(out, [b'!'; 32]);
                assert_eq!(needed, 99);
            }
        }
        #[test]
        fn $sizes() {
            use ricemath_rounding_capi::{$fixed, $sci};
            for call in [$fixed, $sci] {
                let mut out = [b'!'; 32];
                let mut needed = 99;
                let mut d = Detail::default();
                let s = ffi!(call(
                    1.25,
                    2,
                    0,
                    0,
                    core::ptr::null_mut(),
                    0,
                    &raw mut needed,
                    &raw mut d,
                ));
                assert_eq!(s, 0);
                assert_eq!(d.kind, 0);
                assert!(d.argument.iter().chain(d.reason.iter()).all(|&b| b == 0));
                let size = needed;
                let s = ffi!(call(
                    1.25,
                    2,
                    0,
                    0,
                    out.as_mut_ptr(),
                    size,
                    &raw mut needed,
                    core::ptr::null_mut(),
                ));
                assert_eq!(s, 0);
                assert_eq!(needed, size);
                assert_eq!(out[size], b'!');
                let s = ffi!(call(
                    -0.0,
                    1100,
                    0,
                    0,
                    core::ptr::null_mut(),
                    0,
                    &raw mut needed,
                    core::ptr::null_mut(),
                ));
                assert_eq!(s, 0);
                assert!(needed > 1100);
            }
        }
    };
}
text_errors!(
    text_f64_errors,
    text_f64_input_errors,
    text_f64_sizes,
    f64,
    rm_rounding_write_fixed,
    rm_rounding_write_scientific
);

text_errors!(
    text_f32_errors,
    text_f32_input_errors,
    text_f32_sizes,
    f32,
    rm_rounding_write_fixed_f32,
    rm_rounding_write_scientific_f32
);

#[test]
fn integer_errors_and_overflow() {
    use ricemath_rounding_capi::rm_rounding_divide_rounded;
    let mut out = 19;
    let mut d = Detail::default();
    let s = ffi!(rm_rounding_divide_rounded(
        1,
        1,
        0,
        core::ptr::null_mut(),
        &raw mut d
    ));
    check_detail(s, &d, 4, "out", "must not be null");
    let s = ffi!(rm_rounding_divide_rounded(
        1,
        0,
        0,
        &raw mut out,
        &raw mut d
    ));
    check_detail(s, &d, 1, "b", "must not be zero");
    let s = ffi!(rm_rounding_divide_rounded(
        i64::MIN,
        -1,
        0,
        &raw mut out,
        &raw mut d
    ));
    check_detail(s, &d, 3, "divide_rounded", "the value does not fit");
    let s = ffi!(rm_rounding_divide_rounded(
        1,
        1,
        -1,
        &raw mut out,
        &raw mut d
    ));
    check_detail(s, &d, 1, "mode", "must be from 0 to 6");
    assert_eq!(out, 19);
}

#[test]
fn four_threads_have_separate_outputs_and_details() {
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                for _ in 0..32 {
                    scalar_f64_errors();
                    scalar_f32_errors();
                    text_f64_errors();
                    text_f32_errors();
                    text_f64_sizes();
                    text_f32_sizes();
                    integer_errors_and_overflow();
                    let mut out = 0.0;
                    let mut d = Detail::default();
                    // SAFETY: Each thread owns separate aligned output regions.
                    let status = unsafe {
                        rm_rounding_round_decimals(2.675, 2, 1, 1, &raw mut out, &raw mut d)
                    };
                    assert_eq!(status, 0);
                    assert_eq!(out.to_bits(), 2.68_f64.to_bits());
                }
            });
        }
    });
}
