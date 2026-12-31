//! Fixture replay through the C ABI and the Rust API.
#[cfg(test)]
#[path = "../../tests/common/mod.rs"]
mod common;

use core::ptr;
use ricemath_rounding::{Mode, Reading};
use ricemath_rounding_capi::*;

#[cfg(test)]
fn mode(name: &str) -> (i32, Mode) {
    match name {
        "half_even" => (0, Mode::HalfEven),
        "half_up" => (1, Mode::HalfUp),
        "half_down" => (2, Mode::HalfDown),
        "up" => (3, Mode::Up),
        "down" => (4, Mode::Down),
        "ceiling" => (5, Mode::Ceiling),
        "floor" => (6, Mode::Floor),
        _ => panic!("unknown fixture mode"),
    }
}

#[cfg(test)]
fn reading(name: &str) -> (i32, Reading) {
    match name {
        "exact" => (0, Reading::Exact),
        "shortest" => (1, Reading::Shortest),
        _ => panic!("unknown fixture reading"),
    }
}

macro_rules! scalar_replay {
    ($test:ident, $float:ty, $dec:ident, $sig:ident, $mult:ident) => {
        #[test]
        fn $test() {
            for name in ["round_decimals", "round_significant", "round_to_multiple"] {
                for row in common::rows(name) {
                    if row.args[0] != stringify!($float) {
                        continue;
                    }
                    let x: $float = row.args[1].parse().unwrap();
                    let (m, rust_m) = mode(row.args[3]);
                    let (r, rust_r) = reading(row.args[4]);
                    let mut out: $float = 19.0;
                    let (status, expected) = match name {
                        "round_decimals" => {
                            let d = row.args[2].parse().unwrap();
                            // SAFETY: out is writable and aligned; detail is null.
                            let s = unsafe { $dec(x, d, m, r, &raw mut out, ptr::null_mut()) };
                            (s, ricemath_rounding::round_decimals(x, d, rust_m, rust_r))
                        }
                        "round_significant" => {
                            let d = row.args[2].parse().unwrap();
                            // SAFETY: out is writable and aligned; detail is null.
                            let s = unsafe { $sig(x, d, m, r, &raw mut out, ptr::null_mut()) };
                            (
                                s,
                                ricemath_rounding::round_significant(x, d, rust_m, rust_r),
                            )
                        }
                        _ => {
                            let step = row.args[2].parse().unwrap();
                            // SAFETY: out is writable and aligned; detail is null.
                            let s = unsafe { $mult(x, step, m, r, &raw mut out, ptr::null_mut()) };
                            (
                                s,
                                ricemath_rounding::round_to_multiple(x, step, rust_m, rust_r),
                            )
                        }
                    };
                    match expected {
                        Ok(expected) => {
                            assert_eq!(status, 0, "{name} {:?}", row.args);
                            assert_eq!(out.to_bits(), expected.to_bits(), "{name} {:?}", row.args);
                            if row.scale.is_empty() {
                                assert_eq!(
                                    out.to_bits(),
                                    row.value.parse::<$float>().unwrap().to_bits()
                                );
                            }
                        }
                        Err(_) => {
                            assert_ne!(status, 0);
                            assert!(!row.error.is_empty());
                            let sentinel: $float = 19.0;
                            assert_eq!(out.to_bits(), sentinel.to_bits());
                        }
                    }
                }
            }
        }
    };
}

scalar_replay!(
    scalar_f64_fixtures,
    f64,
    rm_rounding_round_decimals,
    rm_rounding_round_significant,
    rm_rounding_round_to_multiple
);
scalar_replay!(
    scalar_f32_fixtures,
    f32,
    rm_rounding_round_decimals_f32,
    rm_rounding_round_significant_f32,
    rm_rounding_round_to_multiple_f32
);

#[test]
fn integer_fixtures() {
    for row in common::rows("divide_rounded") {
        let a = row.args[0].parse().unwrap();
        let b = row.args[1].parse().unwrap();
        let (m, rust_m) = mode(row.args[2]);
        let mut out = 19;
        // SAFETY: out is writable and aligned; detail is null.
        let status = unsafe { rm_rounding_divide_rounded(a, b, m, &raw mut out, ptr::null_mut()) };
        assert_eq!(status, 0);
        assert_eq!(Ok(out), ricemath_rounding::divide_rounded(a, b, rust_m));
        assert_eq!(out, row.value.parse::<i64>().unwrap());
    }
}

macro_rules! text_replay {
    ($test:ident, $float:ty, $fixed:ident, $sci:ident) => {
        #[test]
        fn $test() {
            for (fixture, scientific) in [("format_fixed", false), ("format_scientific", true)] {
                for row in common::rows(fixture) {
                    let x: $float = row.args[0].parse().unwrap();
                    let d = row.args[1].parse().unwrap();
                    let (m, rust_m) = mode(row.args[2]);
                    let (r, rust_r) = (0, Reading::Exact);
                    let mut out = [0_u8; 1420];
                    let mut needed = 0;
                    let call = if scientific { $sci } else { $fixed };
                    // SAFETY: Output and size regions are writable and disjoint; detail is null.
                    let status = unsafe {
                        call(
                            x,
                            d,
                            m,
                            r,
                            out.as_mut_ptr(),
                            out.len(),
                            &raw mut needed,
                            ptr::null_mut(),
                        )
                    };
                    let mut expected = String::new();
                    let rust = if scientific {
                        ricemath_rounding::write_scientific(x, d, rust_m, rust_r, &mut expected)
                    } else {
                        ricemath_rounding::write_fixed(x, d, rust_m, rust_r, &mut expected)
                    };
                    if rust.is_err() {
                        assert_eq!(status, 1);
                        assert_eq!(needed, 0);
                        assert!(out.iter().all(|&byte| byte == 0));
                        continue;
                    }
                    assert_eq!(status, 0);
                    assert_eq!(&out[..needed], expected.as_bytes());
                    if stringify!($float) == "f64" {
                        assert_eq!(expected, row.value);
                    }
                }
            }
        }
    };
}

text_replay!(
    text_f64_fixtures,
    f64,
    rm_rounding_write_fixed,
    rm_rounding_write_scientific
);
text_replay!(
    text_f32_inputs_match_rust,
    f32,
    rm_rounding_write_fixed_f32,
    rm_rounding_write_scientific_f32
);

#[test]
fn every_public_function_has_exports() {
    // Generated forms follow their plain function in separate language tasks.
    let sources = [
        include_str!("../../src/decimals.rs"),
        include_str!("../../src/figures.rs"),
        include_str!("../../src/multiple.rs"),
        include_str!("../../src/format.rs"),
    ];
    let exports = include_str!("../src/lib.rs");
    let header = include_str!("../include/ricemath_rounding.h");
    let mut count = 0;
    for source in sources {
        for declaration in source.split("\npub fn ").skip(1) {
            let end = declaration.find(['<', '(']).unwrap();
            let name = &declaration[..end];
            for suffix in if name == "divide_rounded" {
                &[""][..]
            } else {
                &["", "_f32"][..]
            } {
                let c_name = format!("rm_rounding_{name}{suffix}(");
                assert!(exports.contains(&c_name), "missing export {c_name}");
                assert!(header.contains(&c_name), "missing declaration {c_name}");
                count += 1;
            }
        }
    }
    assert_eq!(count, 11);
}
