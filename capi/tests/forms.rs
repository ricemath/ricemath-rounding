//! The `_f32`, `_ratio` and `_i64` forms of the C functions: one call each, the limits, and the list.

use ricemath_rounding_capi::forms::{
    rm_rounding_round_to_multiple_i64, rm_rounding_round_to_multiple_ratio,
};
use ricemath_rounding_capi::{
    Detail, Ratio, rm_rounding_round_to_multiple, rm_rounding_round_to_multiple_f32,
};

const FLOOR: i32 = 6;
const UP: i32 = 3;
const EXACT: i32 = 0;
const TWO_53: i64 = 1 << 53;

#[cfg(test)]
fn ratio(num: i64, den: i64) -> Ratio {
    Ratio { num, den }
}

#[cfg(test)]
fn by_ratio(x: Ratio, step: Ratio, mode: i32) -> (i32, Detail, Ratio) {
    let mut out = ratio(-7, -7);
    let mut info = Detail::default();
    // SAFETY: out and info are aligned, writable and disjoint.
    let status = unsafe {
        rm_rounding_round_to_multiple_ratio(x, step, mode, EXACT, &raw mut out, &raw mut info)
    };
    (status, info, out)
}

#[cfg(test)]
fn by_i64(x: i64, step: i64) -> (i32, Detail, Ratio) {
    let mut out = ratio(-7, -7);
    let mut info = Detail::default();
    // SAFETY: out and info are aligned, writable and disjoint.
    let status = unsafe {
        rm_rounding_round_to_multiple_i64(x, step, FLOOR, EXACT, &raw mut out, &raw mut info)
    };
    (status, info, out)
}

/// The value of a small ratio.
#[cfg(test)]
fn value(r: Ratio) -> f64 {
    f64::from(i32::try_from(r.num).unwrap()) / f64::from(i32::try_from(r.den).unwrap())
}

#[cfg(test)]
fn plain(x: f64, step: f64) -> f64 {
    let mut out = 0.0;
    // SAFETY: out is aligned and writable; detail is null.
    let status = unsafe {
        rm_rounding_round_to_multiple(x, step, FLOOR, EXACT, &raw mut out, core::ptr::null_mut())
    };
    assert_eq!(status, 0);
    out
}

#[test]
fn ratio_form_matches_the_plain_function() {
    let (status, _, out) = by_ratio(ratio(15, 2), ratio(1, 2), FLOOR);
    assert_eq!((status, out.num, out.den), (0, 15, 2));
    assert!((value(out) - plain(7.5, 0.5)).abs() < f64::EPSILON);
    let (status, _, out) = by_ratio(ratio(-15, 2), ratio(1, 2), FLOOR);
    assert_eq!((status, out.num, out.den), (0, -15, 2));
}

#[test]
fn integer_form_matches_the_plain_function() {
    let (status, _, out) = by_i64(7, 2);
    assert_eq!((status, out.num, out.den), (0, 6, 1));
    assert!((value(out) - plain(7.0, 2.0)).abs() < f64::EPSILON);
}

#[test]
fn two_to_the_53_plus_1_is_an_error() {
    let (status, info, out) = by_i64(TWO_53 + 1, 2);
    assert_eq!((status, info.kind, out.num, out.den), (1, 1, -7, -7));
    assert_eq!(by_i64(TWO_53, 2).0, 0);
    assert_eq!(by_i64(1, TWO_53 + 1).0, 1);
    let (status, info, out) = by_ratio(ratio(TWO_53 + 1, 1), ratio(2, 1), FLOOR);
    assert_eq!((status, info.kind, out.num, out.den), (1, 1, -7, -7));
    assert_eq!(by_ratio(ratio(1, 1), ratio(TWO_53 + 1, 1), FLOOR).0, 1);
    assert_eq!(
        by_ratio(ratio((TWO_53 + 1) * 2, 2), ratio(2, 1), FLOOR).0,
        1
    );
    assert_eq!(by_ratio(ratio(-TWO_53 - 1, 1), ratio(2, 1), FLOOR).0, 1);
    assert_eq!(by_ratio(ratio(TWO_53, 1), ratio(2, 1), FLOOR).0, 0);
    let (_, _, out) = by_ratio(ratio(TWO_53 + 1, TWO_53 + 1), ratio(1, 1), FLOOR);
    assert_eq!((out.num, out.den), (1, 1));
}

#[test]
fn a_denominator_of_0_is_an_error() {
    let (status, info, out) = by_ratio(ratio(1, 0), ratio(1, 2), FLOOR);
    assert_eq!((status, info.kind, out.num), (1, 1, -7));
    assert_eq!(by_ratio(ratio(1, 2), ratio(1, 0), FLOOR).0, 1);
}

#[test]
fn a_result_that_does_not_fit_is_an_error() {
    let tiny = ratio(1, i64::MAX);
    let (status, info, out) = by_ratio(tiny, tiny, UP);
    assert_eq!((status, info.kind, out.num), (3, 3, -7));
}

#[test]
fn a_value_above_the_range_of_f32_is_an_error() {
    let big = f32::INFINITY; // the C value of a double above the range of `f32`
    let mut out = 0.0_f32;
    let mut info = Detail::default();
    // SAFETY: out and info are aligned, writable and disjoint.
    let status = unsafe {
        rm_rounding_round_to_multiple_f32(big, 1.0, FLOOR, EXACT, &raw mut out, &raw mut info)
    };
    assert_ne!(status, 0);
    let mut ok = 0.0_f32;
    // SAFETY: ok is aligned and writable; detail is null.
    let status = unsafe {
        rm_rounding_round_to_multiple_f32(
            7.5,
            0.5,
            FLOOR,
            EXACT,
            &raw mut ok,
            core::ptr::null_mut(),
        )
    };
    assert_eq!((status, ok.to_bits()), (0, 7.5_f32.to_bits()));
}

/// The coverage test: each form of the list is in the C header.
#[test]
fn each_form_of_the_list_is_in_the_header() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let list = std::fs::read_to_string(root.join("docs/number-forms.tsv")).unwrap();
    let header = std::fs::read_to_string(root.join("capi/include/ricemath_rounding.h")).unwrap();
    let mut rows = list.lines();
    let columns: Vec<&str> = rows.next().unwrap().split('\t').collect();
    let at = |name: &str| columns.iter().position(|c| *c == name).unwrap();
    let (function, f32_form, ratio_form, integer) =
        (at("function"), at("f32"), at("ratio"), at("integer"));
    let mut seen = 0;
    for row in rows {
        let cells: Vec<&str> = row.split('\t').collect();
        for (cell, ending) in [
            (f32_form, "_f32"),
            (ratio_form, "_ratio"),
            (integer, "_i64"),
        ] {
            let name = format!("rm_rounding_{}{ending}(", cells[function]);
            if cells[cell] != "-" {
                assert!(header.contains(&name), "the header has no {name}");
                seen += 1;
            } else if ending != "_f32" || cells[function] == "divide_rounded" {
                assert!(
                    !header.contains(&name),
                    "the header has {name}, the list has -"
                );
            }
        }
    }
    assert!(seen >= 7, "the list has too few forms: {seen}");
}
