//! SVERIF-2: fresh oracle points and the checks of docs/sverif/dod.md that had no test.

#[cfg(test)]
mod common;

use core::fmt::{self, Write};

use ricemath_rounding::{
    Error, Float, MAX_DECIMALS, Mode, Reading, divide_rounded, round_decimals, round_significant,
    round_to_multiple, write_fixed, write_scientific,
};

/// The generated points: function, type, x, param, mode, reading, oracle, upstream.
#[cfg(test)]
const POINTS: &str = include_str!("sverif/generated/fresh_points.tsv");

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

/// Keeps `list` of the shared helpers in use.
#[cfg(test)]
const _: fn(&str) -> Vec<u8> = common::list::<u8>;

#[cfg(test)]
fn mode(name: &str) -> Mode {
    MODES.iter().find(|m| m.0 == name).expect("mode").1
}

#[cfg(test)]
fn reading(name: &str) -> Reading {
    match name {
        "exact" => Reading::Exact,
        "shortest" => Reading::Shortest,
        other => panic!("reading {other}"),
    }
}

#[cfg(test)]
fn points(function: &str) -> Vec<Vec<&'static str>> {
    let found: Vec<Vec<&str>> = POINTS
        .lines()
        .skip(2)
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(|c| c[0] == function)
        .collect();
    assert!(!found.is_empty(), "no points for {function}");
    found
}

/// Bit-exact compare of a float result with the oracle text (`Display` shows the sign of 0).
#[cfg(test)]
fn same<T: Float>(got: Result<T, Error>, oracle: &str, what: &[&str]) {
    if oracle == "overflow" {
        assert!(
            matches!(got, Err(Error::Overflow { .. })),
            "{what:?} {got:?}"
        );
    } else {
        let want = T::parse(oracle).unwrap();
        assert_eq!(got.unwrap().to_string(), want.to_string(), "{what:?}");
    }
}

#[cfg(test)]
fn float_replay<T: Float>(ty: &str, function: &str) {
    let mut count = 0;
    for c in points(function).iter().filter(|c| c[1] == ty) {
        let x = T::parse(c[2]).unwrap();
        let (m, r) = (mode(c[4]), reading(c[5]));
        let got = match function {
            "round_decimals" => round_decimals(x, c[3].parse().unwrap(), m, r),
            "round_significant" => round_significant(x, c[3].parse().unwrap(), m, r),
            _ => round_to_multiple(x, T::parse(c[3]).unwrap(), m, r),
        };
        same(got, c[6], c);
        count += 1;
    }
    assert!(count >= 100, "{function} {ty}: {count} points");
}

#[test]
fn fresh_round_decimals_f64_and_f32() {
    float_replay::<f64>("f64", "round_decimals");
    float_replay::<f32>("f32", "round_decimals");
}

#[test]
fn fresh_round_significant_f64_and_f32() {
    float_replay::<f64>("f64", "round_significant");
    float_replay::<f32>("f32", "round_significant");
}

#[test]
fn fresh_round_to_multiple_f64_and_f32() {
    float_replay::<f64>("f64", "round_to_multiple");
    float_replay::<f32>("f32", "round_to_multiple");
}

#[test]
fn fresh_divide_rounded() {
    let rows = points("divide_rounded");
    assert!(rows.len() >= 50);
    for c in &rows {
        let got = divide_rounded(c[2].parse().unwrap(), c[3].parse().unwrap(), mode(c[4]));
        if c[6] == "overflow" {
            assert!(matches!(got, Err(Error::Overflow { .. })), "{c:?}");
        } else {
            assert_eq!(got, Ok(c[6].parse().unwrap()), "{c:?}");
        }
    }
}

#[cfg(test)]
fn text_replay<T: Float>(ty: &str, function: &str) {
    let mut count = 0;
    for c in points(function).iter().filter(|c| c[1] == ty) {
        let x = T::parse(c[2]).unwrap();
        let mut out = String::new();
        let (d, m, r) = (c[3].parse().unwrap(), mode(c[4]), reading(c[5]));
        if function == "write_fixed" {
            write_fixed(x, d, m, r, &mut out).unwrap();
        } else {
            write_scientific(x, d, m, r, &mut out).unwrap();
        }
        assert_eq!(out, c[6], "{c:?}");
        count += 1;
    }
    assert!(count >= 100, "{function} {ty}: {count} points");
}

#[test]
fn fresh_write_fixed_text() {
    text_replay::<f64>("f64", "write_fixed");
    text_replay::<f32>("f32", "write_fixed");
}

#[test]
fn fresh_write_scientific_text() {
    text_replay::<f64>("f64", "write_scientific");
    text_replay::<f32>("f32", "write_scientific");
}

#[test]
fn fresh_points_are_not_fixture_rows() {
    let head = POINTS.lines().next().unwrap();
    assert!(
        head.starts_with("# generator: tools/sverif/fresh_points.py 20"),
        "{head}"
    );
    assert!(head.contains(" mpmath "), "{head}");
    let divide: std::collections::HashSet<[&str; 3]> = common::rows("divide_rounded")
        .iter()
        .map(|r| [r.args[0], r.args[1], r.args[2]])
        .collect();
    for c in points("divide_rounded") {
        assert!(!divide.contains(&[c[2], c[3], c[4]]), "{c:?}");
    }
    let float: std::collections::HashSet<(&str, u64, &str, &str, &str)> =
        common::rows("round_decimals")
            .iter()
            .map(|r| {
                let bits = r.args[1].parse::<f64>().unwrap().to_bits();
                (r.args[0], bits, r.args[2], r.args[3], r.args[4])
            })
            .collect();
    for c in points("round_decimals") {
        let bits = c[2].parse::<f64>().unwrap().to_bits();
        assert!(!float.contains(&(c[1], bits, c[3], c[4], c[5])), "{c:?}");
    }
}

// F2: each float function has 300 or more fresh points per type and mode, with both readings.
#[test]
fn fresh_counts_per_function_type_and_mode() {
    let functions = [
        "round_decimals",
        "round_significant",
        "round_to_multiple",
        "write_fixed",
        "write_scientific",
    ];
    for function in functions {
        let rows = points(function);
        for ty in ["f64", "f32"] {
            for (name, _) in MODES {
                let mut counts = [0usize; 2];
                for c in rows.iter().filter(|c| c[1] == ty && c[4] == name) {
                    counts[usize::from(c[5] == "shortest")] += 1;
                }
                assert!(
                    counts[0] > 0 && counts[1] > 0,
                    "{function} {ty} {name}: {counts:?}"
                );
                assert!(
                    counts[0] + counts[1] >= 300,
                    "{function} {ty} {name}: {counts:?}"
                );
            }
        }
    }
}

// D3.1, D3.2: not a number and infinity are InvalidInput for each function and type.
#[cfg(test)]
fn bad_x(e: Result<(), Error>) -> bool {
    matches!(e, Err(Error::InvalidInput { name: "x", .. }))
}

#[cfg(test)]
fn non_finite_x<T: Float>(x: T, one: T) {
    let (m, r) = (Mode::HalfEven, Reading::Exact);
    let mut s = String::new();
    assert!(bad_x(round_decimals(x, 1, m, r).map(drop)));
    assert!(bad_x(round_significant(x, 1, m, r).map(drop)));
    assert!(bad_x(round_to_multiple(x, one, m, r).map(drop)));
    assert!(bad_x(write_fixed(x, 1, m, r, &mut s)));
    assert!(bad_x(write_scientific(x, 1, m, r, &mut s)));
    assert_eq!(s, "");
}

#[test]
fn non_finite_x_is_invalid_input_for_every_function() {
    for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        non_finite_x(x, 1.0_f64);
    }
    for x in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        non_finite_x(x, 1.0_f32);
    }
}

// D3.3, D3.4, D3.5, D3.8: argument ranges.
#[test]
fn argument_ranges_name_the_argument() {
    let (m, r) = (Mode::HalfEven, Reading::Exact);
    let name = |e: Result<f64, Error>| match e {
        Err(Error::InvalidInput { name, .. }) => Some(name),
        _ => None,
    };
    assert!(round_decimals(1.5, MAX_DECIMALS, m, r).is_ok());
    assert!(round_decimals(1.5, -MAX_DECIMALS, m, r).is_ok());
    for d in [MAX_DECIMALS + 1, -MAX_DECIMALS - 1, i32::MIN, i32::MAX] {
        assert_eq!(name(round_decimals(1.5, d, m, r)), Some("decimals"), "{d}");
    }
    assert_eq!(name(round_significant(1.5, 0, m, r)), Some("figures"));
    assert!(round_significant(1.5, 1, m, r).is_ok());
    assert_eq!(round_significant(1.5, u32::MAX, m, r), Ok(1.5));
    for step in [0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            name(round_to_multiple(1.5, step, m, r)),
            Some("step"),
            "{step}"
        );
    }
    let mut s = String::new();
    assert!(write_fixed(1.5, 1100, m, r, &mut s).is_ok());
    assert!(write_scientific(1.5, 1100, m, r, &mut s).is_ok());
    assert!(write_fixed(1.5, 1101, m, r, &mut s).is_err());
    assert!(write_scientific(1.5, 1101, m, r, &mut s).is_err());
}

#[test]
fn divide_rounded_ranges() {
    for mode in MODES.map(|p| p.1) {
        assert!(matches!(
            divide_rounded(7, 0, mode),
            Err(Error::InvalidInput { name: "b", .. })
        ));
        assert!(matches!(
            divide_rounded(i64::MIN, -1, mode),
            Err(Error::Overflow { .. })
        ));
        assert_eq!(divide_rounded(i64::MIN, 1, mode), Ok(i64::MIN));
        assert_eq!(divide_rounded(i64::MAX, -1, mode), Ok(-i64::MAX));
    }
}

// D3.9: a writer that fails after N bytes gives Error::Write.
#[cfg(test)]
struct FailAfter(usize);

#[cfg(test)]
impl Write for FailAfter {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        if s.len() > self.0 {
            return Err(fmt::Error);
        }
        self.0 -= s.len();
        Ok(())
    }
}

#[test]
fn writer_errors_are_reported_at_each_position() {
    for n in [0, 1, 5] {
        let (m, r) = (Mode::Down, Reading::Exact);
        assert_eq!(
            write_fixed(123_456.789, 3, m, r, &mut FailAfter(n)),
            Err(Error::Write),
            "{n}"
        );
        assert_eq!(
            write_scientific(123_456.789, 3, m, r, &mut FailAfter(n)),
            Err(Error::Write),
            "{n}"
        );
    }
}

// D3.12: the text of each error.
#[test]
fn error_text_names_the_argument_and_the_rule() {
    let e = round_decimals(1.0, 5000, Mode::Up, Reading::Exact).unwrap_err();
    assert!(e.to_string().starts_with("decimals: "), "{e}");
    let e = divide_rounded(i64::MIN, -1, Mode::Up).unwrap_err();
    assert!(e.to_string().starts_with("divide_rounded"), "{e}");
    assert_ne!(Error::Write.to_string(), "");
}

// D3.13, D2.10, D2.17, D2.19: zero keeps its sign.
#[test]
fn zero_keeps_its_sign_in_every_function() {
    for (_, m) in MODES {
        for z in [0.0_f64, -0.0] {
            let want = z.to_string();
            let r = Reading::Exact;
            assert_eq!(round_decimals(z, 2, m, r).unwrap().to_string(), want);
            assert_eq!(round_significant(z, 5, m, r).unwrap().to_string(), want);
            assert_eq!(round_to_multiple(z, 0.25, m, r).unwrap().to_string(), want);
            let (mut a, mut b) = (String::new(), String::new());
            write_fixed(z, 2, m, r, &mut a).unwrap();
            write_scientific(z, 2, m, r, &mut b).unwrap();
            let sign = if z.is_sign_negative() { "-" } else { "" };
            assert_eq!(a, format!("{sign}0.00"));
            assert_eq!(b, format!("{sign}0.00e0"));
        }
    }
}

// D3.23: the two readings differ for 2.675.
#[test]
fn exact_and_shortest_differ_for_2_675() {
    let m = Mode::HalfEven;
    assert_eq!(round_decimals(2.675_f64, 2, m, Reading::Exact), Ok(2.67));
    assert_eq!(round_decimals(2.675_f64, 2, m, Reading::Shortest), Ok(2.68));
}

// D3.25: carries over a power of ten.
#[test]
fn carry_over_a_power_of_ten() {
    assert_eq!(
        round_decimals(9.995_f64, 2, Mode::Up, Reading::Shortest),
        Ok(10.0)
    );
    assert_eq!(
        round_decimals(99.99_f64, 1, Mode::HalfUp, Reading::Exact),
        Ok(100.0)
    );
    assert_eq!(
        round_decimals(0.9995_f64, 3, Mode::Up, Reading::Shortest),
        Ok(1.0)
    );
    assert_eq!(
        round_significant(9.96_f64, 2, Mode::HalfUp, Reading::Exact),
        Ok(10.0)
    );
}

// D3.17, D3.19: overflow when the result is not finite.
#[test]
fn overflow_when_the_result_is_not_finite() {
    let up = (Mode::Up, Reading::Exact);
    assert!(matches!(
        round_decimals(f32::MAX, -38, up.0, up.1),
        Err(Error::Overflow { .. })
    ));
    assert!(matches!(
        round_decimals(f64::MAX, -308, up.0, up.1),
        Err(Error::Overflow { .. })
    ));
    assert!(matches!(
        round_significant(f32::MAX, 1, up.0, up.1),
        Err(Error::Overflow { .. })
    ));
    assert!(matches!(
        round_significant(f64::MAX, 1, up.0, up.1),
        Err(Error::Overflow { .. })
    ));
}

// D3.16: the largest finite value is unchanged for decimals >= 0.
#[test]
fn largest_finite_value_is_unchanged() {
    for (_, m) in MODES {
        assert_eq!(round_decimals(f64::MAX, 0, m, Reading::Exact), Ok(f64::MAX));
        assert_eq!(round_decimals(f32::MAX, 3, m, Reading::Exact), Ok(f32::MAX));
    }
}

// D2.9: figures larger than the digits leave x unchanged.
#[test]
fn many_figures_leave_x_unchanged() {
    let mut state: u64 = 0x2545_F491_4F6C_DD1D;
    for _ in 0..2000 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let x = f64::from_bits(state);
        if !x.is_finite() {
            continue;
        }
        for figures in [800, 1100] {
            let got = round_significant(x, figures, Mode::HalfEven, Reading::Exact).unwrap();
            assert_eq!(got.to_bits(), x.to_bits(), "{x}");
        }
    }
}

// D3.26: each shard covers 1000 fresh random patterns of each type, all five functions.
#[cfg(test)]
fn no_panic_shard(shard: u64) {
    let mut state = 0x9E37_79B9_7F4A_7C15 ^ shard;
    for i in 0..1000 {
        let bits = draw(&mut state);
        let x = f64::from_bits(bits);
        let y = f32::from_bits(u32::try_from(bits >> 32).unwrap());
        let step_bits = draw(&mut state);
        let step64 = f64::from_bits(step_bits);
        let step32 = f32::from_bits(u32::try_from(step_bits >> 32).unwrap());
        let (_, m) = MODES[usize::try_from(bits % 7).unwrap()];
        let r = if bits & 1 == 0 {
            Reading::Exact
        } else {
            Reading::Shortest
        };
        let d = if i % 10 == 0 {
            i32::MAX
        } else {
            i32::try_from(bits % 17).unwrap() - 8
        };
        let figures = u32::try_from(bits % 20).unwrap();
        let places = if i % 10 == 0 { u32::MAX } else { figures };
        let _ = round_decimals(x, d, m, r);
        let _ = round_decimals(y, d, m, r);
        let _ = round_significant(x, figures, m, r);
        let _ = round_significant(y, figures, m, r);
        let _ = round_to_multiple(x, step64, m, r);
        let _ = round_to_multiple(y, step32, m, r);
        let _ = write_fixed(x, places, m, r, &mut FailAfter(0));
        let _ = write_fixed(y, places, m, r, &mut FailAfter(0));
        let _ = write_scientific(x, places, m, r, &mut FailAfter(0));
        let _ = write_scientific(y, places, m, r, &mut FailAfter(0));
        let _ = divide_rounded(
            i64::from_ne_bytes(bits.to_ne_bytes()),
            i64::from_ne_bytes(step_bits.to_ne_bytes()),
            m,
        );
    }
}

macro_rules! panic_shards {
    ($($name:ident: $seed:literal),+ $(,)?) => {$(
        // D3.26: 100 shards give 100000 patterns per type; no call may panic.
        #[test]
        fn $name() { no_panic_shard($seed); }
    )+};
}

panic_shards!(
    no_panic_00: 0,
    no_panic_01: 1,
    no_panic_02: 2,
    no_panic_03: 3,
    no_panic_04: 4,
    no_panic_05: 5,
    no_panic_06: 6,
    no_panic_07: 7,
    no_panic_08: 8,
    no_panic_09: 9,
    no_panic_10: 10,
    no_panic_11: 11,
    no_panic_12: 12,
    no_panic_13: 13,
    no_panic_14: 14,
    no_panic_15: 15,
    no_panic_16: 16,
    no_panic_17: 17,
    no_panic_18: 18,
    no_panic_19: 19,
    no_panic_20: 20,
    no_panic_21: 21,
    no_panic_22: 22,
    no_panic_23: 23,
    no_panic_24: 24,
    no_panic_25: 25,
    no_panic_26: 26,
    no_panic_27: 27,
    no_panic_28: 28,
    no_panic_29: 29,
    no_panic_30: 30,
    no_panic_31: 31,
    no_panic_32: 32,
    no_panic_33: 33,
    no_panic_34: 34,
    no_panic_35: 35,
    no_panic_36: 36,
    no_panic_37: 37,
    no_panic_38: 38,
    no_panic_39: 39,
    no_panic_40: 40,
    no_panic_41: 41,
    no_panic_42: 42,
    no_panic_43: 43,
    no_panic_44: 44,
    no_panic_45: 45,
    no_panic_46: 46,
    no_panic_47: 47,
    no_panic_48: 48,
    no_panic_49: 49,
    no_panic_50: 50,
    no_panic_51: 51,
    no_panic_52: 52,
    no_panic_53: 53,
    no_panic_54: 54,
    no_panic_55: 55,
    no_panic_56: 56,
    no_panic_57: 57,
    no_panic_58: 58,
    no_panic_59: 59,
    no_panic_60: 60,
    no_panic_61: 61,
    no_panic_62: 62,
    no_panic_63: 63,
    no_panic_64: 64,
    no_panic_65: 65,
    no_panic_66: 66,
    no_panic_67: 67,
    no_panic_68: 68,
    no_panic_69: 69,
    no_panic_70: 70,
    no_panic_71: 71,
    no_panic_72: 72,
    no_panic_73: 73,
    no_panic_74: 74,
    no_panic_75: 75,
    no_panic_76: 76,
    no_panic_77: 77,
    no_panic_78: 78,
    no_panic_79: 79,
    no_panic_80: 80,
    no_panic_81: 81,
    no_panic_82: 82,
    no_panic_83: 83,
    no_panic_84: 84,
    no_panic_85: 85,
    no_panic_86: 86,
    no_panic_87: 87,
    no_panic_88: 88,
    no_panic_89: 89,
    no_panic_90: 90,
    no_panic_91: 91,
    no_panic_92: 92,
    no_panic_93: 93,
    no_panic_94: 94,
    no_panic_95: 95,
    no_panic_96: 96,
    no_panic_97: 97,
    no_panic_98: 98,
    no_panic_99: 99,
);

// D3.27: an error leaves `out` unchanged.
#[test]
fn error_leaves_out_unchanged() {
    let mut s = String::from("abc");
    assert!(write_fixed(f64::NAN, 2, Mode::Up, Reading::Exact, &mut s).is_err());
    assert!(write_scientific(1.0, 2000, Mode::Up, Reading::Exact, &mut s).is_err());
    assert_eq!(s, "abc");
}

// D4.1, D4.4: idempotence and monotonicity on a grid.
#[test]
fn idempotent_and_monotonic_on_a_grid() {
    for (_, m) in MODES {
        let mut last = f64::NEG_INFINITY;
        for i in -2000..2000 {
            let x = f64::from(i) * 0.0137;
            let once = round_decimals(x, 2, m, Reading::Shortest).unwrap();
            let twice = round_decimals(once, 2, m, Reading::Shortest).unwrap();
            assert_eq!(once.to_bits(), twice.to_bits(), "{x}");
            assert!(once >= last, "{x}");
            last = once;
        }
    }
}

// D4.7, D4.14: bracketing and symmetry of divide_rounded by an integer rule.
#[test]
fn divide_rounded_brackets_and_mirrors() {
    for a in -60_i64..60 {
        for b in [-7_i64, -4, -3, 2, 3, 4, 10] {
            let floor = divide_rounded(a, b, Mode::Floor).unwrap();
            let ceil = divide_rounded(a, b, Mode::Ceiling).unwrap();
            assert_eq!(floor, floor_rule(a, b), "{a} {b}");
            assert_eq!(ceil - floor, i64::from(a % b != 0), "{a} {b}");
            assert_eq!(
                divide_rounded(-a, b, Mode::Ceiling).unwrap(),
                -divide_rounded(a, b, Mode::Floor).unwrap()
            );
            for (_, m) in MODES {
                let q = divide_rounded(a, b, m).unwrap();
                assert!(floor <= q && q <= ceil);
            }
        }
    }
}

/// The floor quotient by an integer rule: truncate, then step down when the sign differs.
#[cfg(test)]
fn floor_rule(a: i64, b: i64) -> i64 {
    let q = a / b;
    if a % b != 0 && ((a < 0) != (b < 0)) {
        q - 1
    } else {
        q
    }
}

// D3.20, D3.21: the extremes of the multiple buffer.
#[test]
fn multiple_at_the_extremes() {
    let (up, ex) = (Mode::Up, Reading::Exact);
    assert!(matches!(
        round_to_multiple(f64::MAX, 1e308, up, ex),
        Err(Error::Overflow { .. })
    ));
    assert!(matches!(
        round_to_multiple(f32::MAX, 3e38_f32, up, ex),
        Err(Error::Overflow { .. })
    ));
    for (_, m) in MODES {
        assert!(round_to_multiple(f64::MAX, 5e-324, m, ex).is_ok());
        assert!(round_to_multiple(5e-324, f64::MAX, m, ex).is_ok());
        assert!(round_to_multiple(f32::MAX, 1e-45_f32, m, ex).is_ok());
        assert!(round_to_multiple(1e-45_f32, f32::MAX, m, ex).is_ok());
    }
}

// D4.19: a step of one equals zero decimal places.
#[test]
fn step_one_equals_zero_places() {
    let mut state: u64 = 0xD1B5_4A32_D192_ED03;
    for i in 0..1500_u32 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let x = f64::from(i32::try_from(state >> 40).unwrap() - 8_388_608) / 97.0;
        for (_, m) in MODES {
            for r in [Reading::Exact, Reading::Shortest] {
                let a = round_to_multiple(x, 1.0, m, r).unwrap();
                let b = round_decimals(x, 0, m, r).unwrap();
                assert_eq!(a.to_string(), b.to_string(), "{x} {m:?} {r:?} {i}");
            }
        }
    }
}

// D4.18: past the digits of x the result is x.
#[test]
fn many_decimals_leave_x_unchanged() {
    for x in [0.1_f64, 1e-7, 123.456, 5e-324, -2.675] {
        let got = round_decimals(x, 1100, Mode::Up, Reading::Exact).unwrap();
        assert_eq!(got.to_bits(), x.to_bits());
    }
    for x in [0.1_f32, 1e-7, 1.4e-45] {
        let got = round_decimals(x, 200, Mode::Up, Reading::Exact).unwrap();
        assert_eq!(got.to_bits(), x.to_bits());
    }
}

// D2.6: a result of zero has the sign of x.
#[test]
fn zero_result_has_the_sign_of_x() {
    let got = round_decimals(-0.0004_f64, 2, Mode::HalfEven, Reading::Exact).unwrap();
    assert_eq!(got.to_bits(), (-0.0_f64).to_bits());
    let got = round_decimals(-0.0004_f64, 2, Mode::Up, Reading::Exact).unwrap();
    assert_eq!(got.to_bits(), (-0.01_f64).to_bits());
    let mut s = String::new();
    write_fixed(-0.001_f64, 2, Mode::HalfEven, Reading::Exact, &mut s).unwrap();
    assert_eq!(s, "-0.00");
}

macro_rules! mode_cases {
    ($helper:ident, $ids:literal, $($name:ident: $mode:expr),+ $(,)?) => {$(
        // The doc attribute names each DOD statement directly above its test.
        #[doc = $ids]
        #[test]
        fn $name() { $helper($mode); }
    )+};
}

/// Independent integer quotient rule from `spec/divide_rounded.yaml`.
#[cfg(test)]
fn integer_rule(a: i64, b: i64, m: Mode) -> i64 {
    let (q, r) = (a / b, a % b);
    let sign = if (a < 0) == (b < 0) { 1 } else { -1 };
    let twice = 2 * r.abs();
    let increment = match m {
        Mode::Down => false,
        Mode::Up => r != 0,
        Mode::Floor => r != 0 && sign < 0,
        Mode::Ceiling => r != 0 && sign > 0,
        Mode::HalfUp => twice >= b.abs(),
        Mode::HalfDown => twice > b.abs(),
        Mode::HalfEven => twice > b.abs() || (twice == b.abs() && q % 2 != 0),
        _ => panic!("unknown mode"),
    };
    q + if increment { sign } else { 0 }
}

#[cfg(test)]
fn draw(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

// D2.1: 300 distinct exact binary rational inputs per mode, with integer expectations.
#[test]
fn decimal_integer_oracle_300_points_per_mode() {
    let fixture: std::collections::HashSet<(u64, &str)> = common::rows("round_decimals")
        .iter()
        .filter(|row| row.args[0] == "f64" && row.args[2] == "0" && row.args[4] == "exact")
        .map(|row| (row.args[1].parse::<f64>().unwrap().to_bits(), row.args[3]))
        .collect();
    for (name, m) in MODES {
        let mut count = 0;
        for index in 0..600 {
            let n = if index % 2 == 0 {
                index / 2
            } else {
                -(index / 2) - 1
            };
            let numerator = n * 37 + 11;
            let x = f64::from(numerator) / 8.0;
            if fixture.contains(&(x.to_bits(), name)) {
                continue;
            }
            let want = f64::from(i32::try_from(integer_rule(i64::from(numerator), 8, m)).unwrap());
            let want = if want.to_bits() == 0 {
                want.copysign(x)
            } else {
                want
            };
            assert_eq!(
                round_decimals(x, 0, m, Reading::Exact).unwrap().to_bits(),
                want.to_bits()
            );
            count += 1;
            if count == 300 {
                break;
            }
        }
        assert_eq!(count, 300, "{name}");
    }
}

// D2.5: every negative place from -300 through -1, each mode and reading.
#[test]
fn negative_places_cover_the_full_range() {
    for d in 1..=300 {
        let unit = format!("1e{d}").parse::<f64>().unwrap();
        let x = format!("3e{}", d - 1).parse::<f64>().unwrap();
        for (_, m) in MODES {
            let want = if matches!(m, Mode::Up | Mode::Ceiling) {
                unit
            } else {
                0.0
            };
            for r in [Reading::Exact, Reading::Shortest] {
                assert_eq!(
                    round_decimals(x, -d, m, r).unwrap().to_bits(),
                    want.to_bits()
                );
                assert_eq!(
                    round_decimals(-x, -d, m, r).unwrap(),
                    if matches!(m, Mode::Up | Mode::Floor) {
                        -unit
                    } else {
                        -0.0
                    }
                );
            }
        }
    }
}

// D2.14, D2.15: 2000 fresh pairs and the complete signed grid, all seven modes.
#[test]
fn divide_integer_oracle_and_full_grid() {
    let mut state = 0xA372_9831_7177_8465;
    let random = (0..2000).map(|_| {
        let a = i64::try_from(draw(&mut state) % 2_000_001).unwrap() - 1_000_000;
        let b = i64::try_from(draw(&mut state) % 2000).unwrap() - 1000;
        (a, if b == 0 { 1 } else { b })
    });
    let grid = (-40..=40).flat_map(|a| (-9..=9).filter(|b| *b != 0).map(move |b| (a, b)));
    for (a, b) in random.chain(grid) {
        for (_, m) in MODES {
            assert_eq!(
                divide_rounded(a, b, m),
                Ok(integer_rule(a, b, m)),
                "{a}/{b} {m:?}"
            );
        }
    }
}

// D4.2: significant rounding is idempotent in Shortest, and on Exact integers, both types.
#[test]
fn significant_idempotence_both_types() {
    for n in -2500..2500 {
        let (_, m) = MODES[usize::try_from((n + 2500) % 7).unwrap()];
        {
            for (r, divisor) in [(Reading::Shortest, 8), (Reading::Exact, 1)] {
                let x = f64::from(n) / f64::from(divisor);
                let a = round_significant(x, 2, m, r).unwrap();
                assert_eq!(
                    round_significant(a, 2, m, r).unwrap().to_bits(),
                    a.to_bits()
                );
                let x = f32::from(i16::try_from(n).unwrap())
                    / f32::from(i16::try_from(divisor).unwrap());
                let a = round_significant(x, 2, m, r).unwrap();
                assert_eq!(
                    round_significant(a, 2, m, r).unwrap().to_bits(),
                    a.to_bits()
                );
            }
        }
    }
}

// D4.3: exactly representable multiple grids are idempotent.
#[test]
fn multiple_idempotence_binary_steps() {
    for n in -2500_i32..2500 {
        let x = f64::from(n) / 8.0;
        let (_, m) = MODES[usize::try_from(n.rem_euclid(7)).unwrap()];
        let step = [0.25, 0.5, 2.0, 1024.0][usize::try_from(n.rem_euclid(4)).unwrap()];
        let r = if n.rem_euclid(8) < 4 {
            Reading::Exact
        } else {
            Reading::Shortest
        };
        let a = round_to_multiple(x, step, m, r).unwrap();
        assert_eq!(
            round_to_multiple(a, step, m, r).unwrap().to_bits(),
            a.to_bits()
        );
    }
}

// D4.4: 5000 ordered pairs per mode for significant rounding.
#[test]
fn significant_monotonicity() {
    for (_, m) in MODES {
        let mut last = f64::NEG_INFINITY;
        for n in -2500..=2500 {
            let a = round_significant(f64::from(n) / 8.0, 2, m, Reading::Exact).unwrap();
            assert!(a >= last);
            last = a;
        }
    }
}

// D4.4: 5000 ordered pairs per mode for multiple rounding.
#[cfg(test)]
fn multiple_monotonicity(m: Mode) {
    {
        let mut last = f64::NEG_INFINITY;
        for n in -2500..=2500 {
            let a = round_to_multiple(f64::from(n) / 8.0, 0.5, m, Reading::Exact).unwrap();
            assert!(a >= last);
            last = a;
        }
    }
}

// D4.4: 5000 ordered pairs per mode for both text rounding functions.
#[cfg(test)]
fn text_monotonicity(m: Mode) {
    {
        let (mut fixed, mut scientific) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
        for n in -2500..=2500 {
            let x = f64::from(n) / 8.0;
            let (mut a, mut b) = (String::new(), String::new());
            write_fixed(x, 1, m, Reading::Exact, &mut a).unwrap();
            write_scientific(x, 1, m, Reading::Exact, &mut b).unwrap();
            let a = a.parse::<f64>().unwrap();
            let b = b.parse::<f64>().unwrap();
            assert!(a >= fixed && b >= scientific);
            (fixed, scientific) = (a, b);
        }
    }
}

// D4.5, D4.6, D4.8, D4.16: exact binary grids need no float tolerance.
#[cfg(test)]
fn unit_bounds_half_unit_bounds_and_conservation(m: Mode) {
    for n in -2500..2500 {
        let x = f64::from(n) / 8.0;
        {
            let a = round_decimals(x, 0, m, Reading::Exact).unwrap();
            let b = round_to_multiple(x, 0.5, m, Reading::Exact).unwrap();
            assert!((a - x).abs() <= 1.0);
            assert!((b - x).abs() <= 0.5);
            if matches!(m, Mode::HalfEven | Mode::HalfUp | Mode::HalfDown) {
                assert!((a - x).abs() <= 0.5);
                assert!((b - x).abs() <= 0.25);
            }
            if m == Mode::Down {
                assert!((x - b).abs() < 0.5);
                assert!(if x < 0.0 { x - b <= 0.0 } else { x - b >= 0.0 });
            }
        }
        let lo = round_decimals(x, 0, Mode::Floor, Reading::Exact).unwrap();
        let hi = round_decimals(x, 0, Mode::Ceiling, Reading::Exact).unwrap();
        assert_eq!(hi - lo, if n % 8 == 0 { 0.0 } else { 1.0 });
        let lo = round_to_multiple(x, 0.5, Mode::Floor, Reading::Exact).unwrap();
        let hi = round_to_multiple(x, 0.5, Mode::Ceiling, Reading::Exact).unwrap();
        assert_eq!(hi - lo, if n % 4 == 0 { 0.0 } else { 0.5 });
    }
}

// D4.12: both text formats have identical integer digits after shifting the decimal point.
#[test]
fn fixed_and_scientific_describe_the_same_decimal() {
    for n in -1000_i32..1000 {
        let x = f64::from(n) / 8.0;
        let decimals = if n.abs() >= 800 {
            4
        } else if n.abs() >= 80 {
            3
        } else if n.abs() >= 8 {
            2
        } else {
            1
        };
        for (_, m) in MODES {
            for r in [Reading::Exact, Reading::Shortest] {
                let (mut a, mut b) = (String::new(), String::new());
                write_fixed(x, 2, m, r, &mut a).unwrap();
                write_scientific(x, decimals, m, r, &mut b).unwrap();
                assert_eq!(decimal_parts(&a), decimal_parts(&b), "{x} {m:?} {r:?}");
            }
        }
    }
}

/// Canonical integer digits and power of ten, with no float parse or rounding.
#[cfg(test)]
fn decimal_parts(text: &str) -> (i64, i32) {
    let (mantissa, exponent) = text.split_once('e').unwrap_or((text, "0"));
    let fraction = mantissa
        .split_once('.')
        .map_or(0, |(_, digits)| digits.len());
    let mut coefficient = mantissa.replace('.', "").parse::<i64>().unwrap();
    let mut exponent = exponent.parse::<i32>().unwrap() - i32::try_from(fraction).unwrap();
    if coefficient == 0 {
        return (0, 0);
    }
    while coefficient % 10 == 0 {
        coefficient /= 10;
        exponent += 1;
    }
    (coefficient, exponent)
}

// D4.13, D4.21: signed remainder identity and half-mode differences only at exact ties.
#[test]
fn divide_remainder_identity_and_ties() {
    for n in 0..5000_i64 {
        let a = n * 37 - 92_500;
        let b = if n % 2 == 0 {
            n % 97 + 1
        } else {
            -(n % 97 + 1)
        };
        let q = divide_rounded(a, b, Mode::Down).unwrap();
        let r = a - b * q;
        assert_eq!(q, a / b);
        assert!(r.abs() < b.abs());
        assert!(r == 0 || r.signum() == a.signum());
        let floor = divide_rounded(a, b, Mode::Floor).unwrap();
        let ceil = divide_rounded(a, b, Mode::Ceiling).unwrap();
        assert_eq!(ceil - floor, i64::from(r != 0));
        for m in [Mode::HalfEven, Mode::HalfDown] {
            if r.abs() * 2 != b.abs() {
                assert_eq!(divide_rounded(a, b, m), divide_rounded(a, b, Mode::HalfUp));
            }
        }
    }
}

// D4.15: denominator identities in every mode, including the integer endpoints.
#[test]
fn divide_denominator_identities() {
    for a in (i64::MIN..=i64::MIN + 8).chain(-1..=8).chain([i64::MAX]) {
        for (_, m) in MODES {
            assert_eq!(divide_rounded(a, 1, m), Ok(a));
            if a != 0 {
                assert_eq!(divide_rounded(a, a, m), Ok(1));
            }
        }
    }
}

// D4.17: half-even rounding of an integer `v` to a multiple of `unit`, in exact integer arithmetic.
#[cfg(test)]
fn half_even_units(v: i128, unit: i128) -> i128 {
    let q = v.div_euclid(unit);
    let r = v.rem_euclid(unit);
    if 2 * r > unit || (2 * r == unit && q % 2 != 0) {
        (q + 1) * unit
    } else {
        q * unit
    }
}

// D4.17 (corrected): round_decimals(x * 10^k, d - k) equals round_decimals(x, d) * 10^k
// in decimal text, Shortest reading. The domain is x = n/8, which has at most 3 decimals,
// and x * 10^k is exact, so its shortest text is the shifted text of x.
// The oracle is exact integer arithmetic in units of 1e-3.
#[test]
fn shortest_scale_law_as_stated() {
    for n in 1..=1000_i128 {
        let x = f64::from(u16::try_from(n).unwrap()) / 8.0;
        let milli = n * 125;
        for d in 0..=3_i32 {
            for k in 0..=2_i32 {
                let p = 10_i32.pow(u32::try_from(k).unwrap());
                let scale = i128::from(p);
                let left_want = half_even_units(
                    milli * scale,
                    10_i128.pow(u32::try_from(3 - d + k).unwrap()),
                );
                let right_want =
                    half_even_units(milli, 10_i128.pow(u32::try_from(3 - d).unwrap())) * scale;
                assert_eq!(left_want, right_want, "oracle n={n} d={d} k={k}");
                let want = f64::from(i32::try_from(left_want).unwrap()) / 1000.0;
                let a = round_decimals(x * f64::from(p), d - k, Mode::HalfEven, Reading::Shortest)
                    .unwrap();
                let b = round_decimals(x, d, Mode::HalfEven, Reading::Shortest).unwrap();
                // The scale by 10^k is a decimal shift: compare b with right_want / 10^k.
                let b_want = f64::from(i32::try_from(right_want / scale).unwrap()) / 1000.0;
                assert_eq!(a, want, "left n={n} d={d} k={k}");
                assert_eq!(b, b_want, "right n={n} d={d} k={k}");
            }
        }
    }
}

// D4.17: the original d + k form is false. x=0.125, d=0, k=1 gives 1.2 versus 0.
#[test]
fn scale_law_with_d_plus_k_is_false() {
    let a = round_decimals(1.25_f64, 1, Mode::HalfEven, Reading::Shortest).unwrap();
    let b = round_decimals(0.125_f64, 0, Mode::HalfEven, Reading::Shortest).unwrap() * 10.0;
    assert_eq!(a, 1.2);
    assert_eq!(b, 0.0);
}

// D4.20: decimal steps agree with places in Shortest reading, d=1..6.
#[cfg(test)]
fn decimal_steps_equal_decimal_places(m: Mode) {
    for n in -1000..1000 {
        let x = f64::from(n) / 128.0;
        for d in 1..=6 {
            let step = format!("1e-{d}").parse::<f64>().unwrap();
            {
                assert_eq!(
                    round_to_multiple(x, step, m, Reading::Shortest),
                    round_decimals(x, d, m, Reading::Shortest)
                );
            }
        }
    }
}

// D3.14: sign reflection for all five float functions, every mode and reading.
#[cfg(test)]
fn float_functions_mirror_negative_inputs(m: Mode) {
    let mut state = 0x82A1_3378_BB49_9921;
    for _ in 0..1000 {
        let x = f64::from(u16::try_from(draw(&mut state) % 60_000 + 1).unwrap()) / 128.0;
        {
            let mirror = match m {
                Mode::Ceiling => Mode::Floor,
                Mode::Floor => Mode::Ceiling,
                _ => m,
            };
            for r in [Reading::Exact, Reading::Shortest] {
                assert_eq!(
                    round_decimals(-x, 1, m, r).unwrap().to_bits(),
                    (-round_decimals(x, 1, mirror, r).unwrap()).to_bits()
                );
                assert_eq!(
                    round_significant(-x, 2, m, r).unwrap().to_bits(),
                    (-round_significant(x, 2, mirror, r).unwrap()).to_bits()
                );
                assert_eq!(
                    round_to_multiple(-x, 0.25, m, r).unwrap().to_bits(),
                    (-round_to_multiple(x, 0.25, mirror, r).unwrap()).to_bits()
                );
                let (mut a, mut b) = (String::new(), String::new());
                write_fixed(-x, 1, m, r, &mut a).unwrap();
                write_fixed(x, 1, mirror, r, &mut b).unwrap();
                assert_eq!(a, format!("-{b}"));
                a.clear();
                b.clear();
                write_scientific(-x, 1, m, r, &mut a).unwrap();
                write_scientific(x, 1, mirror, r, &mut b).unwrap();
                assert_eq!(a, format!("-{b}"));
            }
        }
    }
}

// D3.18: decimal results 4e38, 5e38, 6e38 exceed f32, yet fit f64.
#[test]
fn f32_overflow_has_f64_counterparts() {
    for (x, step) in [
        (f32::MAX, 1e38_f32),
        (3e38_f32, 2.5e38_f32),
        (f32::MAX, 3e38_f32),
    ] {
        assert!(matches!(
            round_to_multiple(x, step, Mode::Up, Reading::Shortest),
            Err(Error::Overflow { .. })
        ));
        let x64 = x.to_string().parse::<f64>().unwrap();
        let step64 = step.to_string().parse::<f64>().unwrap();
        let numerator = if step64.to_bits() == 1e38_f64.to_bits() {
            4
        } else {
            2
        };
        assert_eq!(
            round_to_multiple(x64, step64, Mode::Up, Reading::Shortest),
            Ok(f64::from(numerator) * step64)
        );
    }
}

// D3.22: 40 ties per function, including places 0, 1, 2 and -1, all modes and types.
#[test]
fn forty_exact_ties_per_function() {
    for n in 10..50 {
        for (_, m) in MODES {
            for d in [-1, 0, 1, 2] {
                // Odd quarters and eighths give exact binary half-tenths and half-hundredths.
                let (numerator, divisor, unit) = match d {
                    -1 => (n * 10 + 5, 1, 10),
                    0 => (n * 2 + 1, 2, 1),
                    1 => (n * 4 + 1, 4, 1),
                    _ => (n * 8 + 1, 8, 1),
                };
                let scale = 10_i64.pow(u32::try_from(d.max(0)).unwrap());
                for sign in [-1, 1] {
                    let a = i64::from(sign * numerator) * scale;
                    let b = i64::from(divisor * unit);
                    let q = integer_rule(a, b, m);
                    let want = (q * i64::from(unit)).to_string().parse::<f64>().unwrap()
                        / scale.to_string().parse::<f64>().unwrap();
                    let x = f64::from(sign * numerator) / f64::from(divisor);
                    let step = f64::from(unit) / scale.to_string().parse::<f64>().unwrap();
                    assert_eq!(round_decimals(x, d, m, Reading::Exact), Ok(want));
                    assert_eq!(round_to_multiple(x, step, m, Reading::Shortest), Ok(want));
                    assert_eq!(divide_rounded(a, b, m), Ok(q));
                }
            }
            // 10.5..49.5 have two integer digits, so 2 figures is a unit tie.
            let x = f64::from(2 * n + 1) / 2.0;
            let want = f64::from(i32::try_from(integer_rule(i64::from(2 * n + 1), 2, m)).unwrap());
            assert_eq!(round_significant(x, 2, m, Reading::Exact), Ok(want));
            let x32 = f32::from(i16::try_from(2 * n + 1).unwrap()) / 2.0;
            let want32 = want.to_string().parse::<f32>().unwrap();
            assert_eq!(round_significant(x32, 2, m, Reading::Exact), Ok(want32));
            assert_eq!(round_decimals(x32, 0, m, Reading::Exact), Ok(want32));
            assert_eq!(round_to_multiple(x32, 1.0, m, Reading::Exact), Ok(want32));
        }
    }
}

// D3.24: compare both rounds with exact integer rules, and witness at least five changes.
#[test]
fn significant_directed_second_rounding_warning() {
    let mut changed = 0;
    for n in 9..80 {
        let x = f64::from(n) / 8.0;
        for m in [Mode::Down, Mode::Up] {
            let q = integer_rule(i64::from(n) * 10, 8, m);
            let want = q.to_string().parse::<f64>().unwrap() / 10.0;
            let once = round_significant(x, 2, m, Reading::Exact).unwrap();
            assert_eq!(once.to_bits(), want.to_bits());
            let bits = once.to_bits();
            let significand = i64::try_from((bits & ((1_u64 << 52) - 1)) | (1_u64 << 52)).unwrap();
            let exponent = i32::try_from((bits >> 52) & 0x7ff).unwrap() - 1023 - 52;
            let q2 = integer_rule(
                significand * 10,
                1_i64 << u32::try_from(-exponent).unwrap(),
                m,
            );
            let want2 = q2.to_string().parse::<f64>().unwrap() / 10.0;
            let twice = round_significant(once, 2, m, Reading::Exact).unwrap();
            assert_eq!(twice.to_bits(), want2.to_bits());
            changed += usize::from(once.to_bits() != twice.to_bits());
        }
    }
    assert!(changed >= 5, "only {changed} second-rounding witnesses");
}

// D2.20: exact binary input and an integer rule expose a second rounding.
#[test]
fn formatting_rounds_once_without_an_intermediate_float() {
    // 17/16 rounded up at tenths is 11/10; its nearest f64 lies above 11/10.
    let x = 17.0_f64 / 16.0;
    let q = integer_rule(17 * 10, 16, Mode::Up);
    let expected = format!("{}.{}", q / 10, q % 10);
    let mut direct = String::new();
    write_fixed(x, 1, Mode::Up, Reading::Exact, &mut direct).unwrap();
    assert_eq!(direct, expected);
    let rounded = round_decimals(x, 1, Mode::Up, Reading::Exact).unwrap();
    assert_eq!(rounded.to_bits(), (11.0_f64 / 10.0).to_bits());
    let mut through_float = String::new();
    write_fixed(rounded, 1, Mode::Up, Reading::Exact, &mut through_float).unwrap();
    let q2 = integer_rule(
        i64::try_from((rounded.to_bits() & ((1_u64 << 52) - 1)) | (1_u64 << 52)).unwrap() * 10,
        1_i64 << 52,
        Mode::Up,
    );
    assert_eq!(through_float, format!("{}.{}", q2 / 10, q2 % 10));
    assert_ne!(direct, through_float);
    // Near 1e22, the integer rule checks every output digit without a float display.
    let x = f64::from_bits(1e22_f64.to_bits() + 1);
    let bits = x.to_bits();
    let significand = u128::from((bits & ((1_u64 << 52) - 1)) | (1_u64 << 52));
    let shift = u32::try_from(((bits >> 52) & 0x7ff) - 1023 - 52).unwrap();
    let mut text = String::new();
    write_fixed(x, 0, Mode::HalfEven, Reading::Exact, &mut text).unwrap();
    assert_eq!(text, (significand << shift).to_string());
}

mode_cases!(unit_bounds_half_unit_bounds_and_conservation, "D4.5, D4.6, D4.8, D4.16",
    unit_bounds_half_unit_bounds_and_conservation_even: Mode::HalfEven,
    unit_bounds_half_unit_bounds_and_conservation_up: Mode::HalfUp,
    unit_bounds_half_unit_bounds_and_conservation_down: Mode::HalfDown,
    unit_bounds_half_unit_bounds_and_conservation_away: Mode::Up,
    unit_bounds_half_unit_bounds_and_conservation_zero: Mode::Down,
    unit_bounds_half_unit_bounds_and_conservation_ceil: Mode::Ceiling,
    unit_bounds_half_unit_bounds_and_conservation_floor: Mode::Floor,
);

mode_cases!(decimal_steps_equal_decimal_places, "D4.20",
    decimal_steps_equal_decimal_places_even: Mode::HalfEven,
    decimal_steps_equal_decimal_places_up: Mode::HalfUp,
    decimal_steps_equal_decimal_places_down: Mode::HalfDown,
    decimal_steps_equal_decimal_places_away: Mode::Up,
    decimal_steps_equal_decimal_places_zero: Mode::Down,
    decimal_steps_equal_decimal_places_ceil: Mode::Ceiling,
    decimal_steps_equal_decimal_places_floor: Mode::Floor,
);

mode_cases!(float_functions_mirror_negative_inputs, "D3.14",
    float_functions_mirror_negative_inputs_even: Mode::HalfEven,
    float_functions_mirror_negative_inputs_up: Mode::HalfUp,
    float_functions_mirror_negative_inputs_down: Mode::HalfDown,
    float_functions_mirror_negative_inputs_away: Mode::Up,
    float_functions_mirror_negative_inputs_zero: Mode::Down,
    float_functions_mirror_negative_inputs_ceil: Mode::Ceiling,
    float_functions_mirror_negative_inputs_floor: Mode::Floor,
);

mode_cases!(text_monotonicity, "D4.4",
    text_monotonicity_even: Mode::HalfEven,
    text_monotonicity_up: Mode::HalfUp,
    text_monotonicity_down: Mode::HalfDown,
    text_monotonicity_away: Mode::Up,
    text_monotonicity_zero: Mode::Down,
    text_monotonicity_ceil: Mode::Ceiling,
    text_monotonicity_floor: Mode::Floor,
);

mode_cases!(multiple_monotonicity, "D4.4",
    multiple_monotonicity_even: Mode::HalfEven,
    multiple_monotonicity_up: Mode::HalfUp,
    multiple_monotonicity_down: Mode::HalfDown,
    multiple_monotonicity_away: Mode::Up,
    multiple_monotonicity_zero: Mode::Down,
    multiple_monotonicity_ceil: Mode::Ceiling,
    multiple_monotonicity_floor: Mode::Floor,
);

// D7.4, D7.5, F6: error-category witnesses for every float type, outside the fixtures.
#[cfg(test)]
fn overflow<T>(r: &Result<T, Error>) -> bool {
    matches!(r, Err(Error::Overflow { .. }))
}

#[test]
fn overflow_is_reachable_for_each_rounding_function_and_float_type() {
    let (m, r) = (Mode::Up, Reading::Exact);
    assert!(overflow(&round_decimals(f64::MAX, -308, m, r)));
    assert!(overflow(&round_decimals(f32::MAX, -38, m, r)));
    assert!(overflow(&round_significant(f64::MAX, 1, m, r)));
    assert!(overflow(&round_significant(f32::MAX, 1, m, r)));
    assert!(overflow(&round_to_multiple(
        f64::MAX,
        f64::MAX / 3.0 * 2.0,
        m,
        r
    )));
    assert!(overflow(&round_to_multiple(
        f32::MAX,
        f32::MAX / 3.0 * 2.0,
        m,
        r
    )));
    assert!(overflow(&divide_rounded(i64::MIN, -1, m)));
}

#[test]
fn invalid_input_and_write_errors_hold_for_f32_and_f64_writers() {
    let (m, r) = (Mode::Down, Reading::Shortest);
    let mut s = String::new();
    assert!(write_fixed(1.5_f32, 1101, m, r, &mut s).is_err());
    assert!(write_scientific(1.5_f32, 1101, m, r, &mut s).is_err());
    assert!(matches!(
        round_to_multiple(1.5_f32, 0.0, m, r),
        Err(Error::InvalidInput { name: "step", .. })
    ));
    assert!(matches!(
        round_significant(1.5_f32, 0, m, r),
        Err(Error::InvalidInput {
            name: "figures",
            ..
        })
    ));
    for reading in [Reading::Exact, Reading::Shortest] {
        assert_eq!(
            write_fixed(123.5_f32, 2, m, reading, &mut FailAfter(0)),
            Err(Error::Write)
        );
        assert_eq!(
            write_scientific(123.5_f32, 2, m, reading, &mut FailAfter(0)),
            Err(Error::Write)
        );
        assert_eq!(
            write_fixed(123.5_f64, 2, m, reading, &mut FailAfter(0)),
            Err(Error::Write)
        );
        assert_eq!(
            write_scientific(123.5_f64, 2, m, reading, &mut FailAfter(0)),
            Err(Error::Write)
        );
    }
}

/// Each function, type and reading has fresh rows with a generated oracle value.
#[test]
fn fresh_points_cover_every_function_type_and_reading() {
    let funcs = [
        "round_decimals",
        "round_significant",
        "round_to_multiple",
        "write_fixed",
        "write_scientific",
    ];
    for f in funcs {
        for t in ["f64", "f32"] {
            for rd in ["exact", "shortest"] {
                let n = POINTS
                    .lines()
                    .filter(|l| !l.starts_with('#'))
                    .map(|l| l.split('\t').collect::<Vec<_>>())
                    .filter(|c| c.len() > 6 && c[0] == f && c[1] == t && c[5] == rd && c[6] != "-")
                    .count();
                assert!(n > 0, "{f} {t} {rd}");
            }
        }
    }
}
