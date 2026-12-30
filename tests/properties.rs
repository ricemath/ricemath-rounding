//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_rounding::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

const MODES: [Mode; 7] = [
    Mode::HalfEven,
    Mode::HalfUp,
    Mode::HalfDown,
    Mode::Up,
    Mode::Down,
    Mode::Ceiling,
    Mode::Floor,
];

/// The number of decimals, from a random number in `0..7`.
fn places(d: f64) -> i32 {
    i32::try_from(whole(d)).unwrap()
}

/// The whole number below `x` (`x` is not negative).
fn whole(x: f64) -> i64 {
    format!("{:.0}", x.floor()).parse().unwrap()
}

/// The exact power of ten, as the nearest `f64`.
fn ten(d: i32) -> f64 {
    format!("1e{d}").parse().unwrap()
}

#[test]
fn rounding_to_decimals_is_idempotent() {
    law(1, [(-1.0e6, 1.0e6), (0.0, 7.0)], |[x, d]| {
        let d = places(d);
        for mode in MODES {
            let once = round_decimals(x, d, mode, Reading::Exact).unwrap();
            // The result is the nearest `f64` of a decimal number, so its shortest text is that number.
            let twice = round_decimals(once, d, mode, Reading::Shortest).unwrap();
            assert_eq!(once.to_bits(), twice.to_bits(), "{x:e} {d} {mode:?}");
        }
    });
}

#[test]
fn rounding_to_decimals_is_odd_for_symmetric_modes_and_mirrors_ceiling_and_floor() {
    law(2, [(-1.0e6, 1.0e6), (0.0, 7.0)], |[x, d]| {
        let d = places(d);
        let r = |x, mode| round_decimals(x, d, mode, Reading::Exact).unwrap();
        for mode in [
            Mode::HalfEven,
            Mode::HalfUp,
            Mode::HalfDown,
            Mode::Up,
            Mode::Down,
        ] {
            assert_eq!(r(-x, mode), -r(x, mode), "{x:e} {d} {mode:?}");
        }
        assert_eq!(r(-x, Mode::Ceiling), -r(x, Mode::Floor), "{x:e} {d}");
    });
}

#[test]
fn rounding_to_decimals_keeps_the_order_and_the_error_bound() {
    law(
        3,
        [(-1.0e5, 1.0e5), (0.0, 1.0e3), (0.0, 7.0)],
        |[x, dx, d]| {
            let d = places(d);
            let y = x + dx;
            for mode in MODES {
                let (a, b) = (
                    round_decimals(x, d, mode, Reading::Exact).unwrap(),
                    round_decimals(y, d, mode, Reading::Exact).unwrap(),
                );
                assert!(a <= b, "order: {x:e} {y:e} {d} {mode:?}");
            }
            // The error of a half rule is at most half a unit; the 1e-9 share covers the final `f64` rounding.
            let r = round_decimals(x, d, Mode::HalfEven, Reading::Exact).unwrap();
            assert!((r - x).abs() <= 0.5 * ten(-d) * (1.0 + 1e-9), "{x:e} {d}");
            let down = round_decimals(x, d, Mode::Floor, Reading::Exact).unwrap();
            let up = round_decimals(x, d, Mode::Ceiling, Reading::Exact).unwrap();
            let slack = 1e-15 * x.abs();
            assert!(down <= x + slack && up >= x - slack, "{x:e} {d}");
        },
    );
}

#[test]
fn significant_figures_are_idempotent_and_bound_the_relative_error() {
    law(
        4,
        [(1.0e-3, 1.0e6), (1.0, 9.0), (0.0, 2.0)],
        |[x, n, sign]| {
            let x = if sign < 1.0 { -x } else { x };
            let n = u32::try_from(whole(n)).unwrap();
            let r = round_significant(x, n, Mode::HalfEven, Reading::Exact).unwrap();
            let again = round_significant(r, n, Mode::HalfEven, Reading::Shortest).unwrap();
            assert_eq!(r.to_bits(), again.to_bits(), "{x:e} {n}");
            let bound = 0.5 * ten(1 - i32::try_from(n).unwrap()) * (1.0 + 1e-9);
            assert!((r - x).abs() <= bound * x.abs(), "{x:e} {n}");
            let mirrored = round_significant(-x, n, Mode::HalfEven, Reading::Exact).unwrap();
            assert_eq!(mirrored, -r, "{x:e} {n}");
        },
    );
}

#[test]
fn significant_figures_agree_with_decimals_at_the_same_place() {
    law(5, [(1.0, 9.9999), (0.0, 7.0)], |[x, d]| {
        let d = places(d);
        let figures = u32::try_from(d + 1).unwrap();
        for mode in MODES {
            let a = round_significant(x, figures, mode, Reading::Exact).unwrap();
            let b = round_decimals(x, d, mode, Reading::Exact).unwrap();
            assert_eq!(a.to_bits(), b.to_bits(), "{x:e} {d} {mode:?}");
        }
    });
}

#[test]
fn a_multiple_is_near_x_and_a_whole_step_count_away_from_zero() {
    law(6, [(-1.0e4, 1.0e4), (0.01, 50.0)], |[x, step]| {
        let r = round_to_multiple(x, step, Mode::HalfEven, Reading::Exact).unwrap();
        assert!(
            (r - x).abs() <= 0.5 * step * (1.0 + 1e-12),
            "{x:e} {step:e}"
        );
        let count = r / step;
        assert!(
            (count - count.round()).abs() <= 1e-9 * count.abs().max(1.0),
            "{x:e} {step:e}"
        );
        let mirrored = round_to_multiple(-x, step, Mode::HalfEven, Reading::Exact).unwrap();
        assert_eq!(mirrored, -r, "{x:e} {step:e}");
        let once = round_to_multiple(r, step, Mode::HalfEven, Reading::Exact).unwrap();
        assert!(
            (once - r).abs() <= 1e-12 * r.abs().max(step),
            "{x:e} {step:e}"
        );
    });
}

#[test]
fn a_step_of_a_power_of_ten_gives_rounding_to_decimals() {
    law(7, [(-1.0e4, 1.0e4), (1.0, 5.0)], |[x, d]| {
        let d = places(d);
        let a = round_to_multiple(x, ten(-d), Mode::HalfEven, Reading::Shortest).unwrap();
        let b = round_decimals(x, d, Mode::HalfEven, Reading::Shortest).unwrap();
        assert_eq!(a.to_bits(), b.to_bits(), "{x:e} {d}");
    });
}

#[test]
fn integer_division_leaves_a_rest_within_half_the_divisor() {
    law(
        8,
        [(-1.0e12, 1.0e12), (1.0, 1.0e6), (0.0, 2.0)],
        |[a, b, sign]| {
            let (a, b) = (whole(a), if sign < 1.0 { -whole(b) } else { whole(b) });
            for mode in MODES {
                let q = divide_rounded(a, b, mode).unwrap();
                let rest = i128::from(a) - i128::from(q) * i128::from(b);
                let limit = i128::from(b).abs();
                match mode {
                    Mode::HalfEven | Mode::HalfUp | Mode::HalfDown => {
                        assert!(2 * rest.abs() <= limit, "{a} {b} {mode:?}");
                    }
                    _ => assert!(rest.abs() < limit, "{a} {b} {mode:?}"),
                }
            }
            let flip = divide_rounded(-a, b, Mode::HalfEven).unwrap();
            assert_eq!(
                flip,
                -divide_rounded(a, b, Mode::HalfEven).unwrap(),
                "{a} {b}"
            );
        },
    );
}

#[test]
fn fixed_text_reads_back_as_the_rounded_value() {
    law(9, [(-1.0e6, 1.0e6), (0.0, 7.0)], |[x, d]| {
        let d = places(d);
        let mut text = String::new();
        write_fixed(
            x,
            u32::try_from(d).unwrap(),
            Mode::HalfEven,
            Reading::Exact,
            &mut text,
        )
        .unwrap();
        let read: f64 = text.parse().unwrap();
        let want = round_decimals(x, d, Mode::HalfEven, Reading::Exact).unwrap();
        assert_eq!(read.to_bits(), want.to_bits(), "{x:e} {d} {text}");
    });
}

#[test]
fn scientific_text_reads_back_as_the_rounded_figures() {
    law(10, [(1.0e-8, 1.0e8), (0.0, 7.0)], |[x, d]| {
        let d = u32::try_from(places(d)).unwrap();
        let mut text = String::new();
        write_scientific(x, d, Mode::HalfEven, Reading::Exact, &mut text).unwrap();
        let read: f64 = text.parse().unwrap();
        let want = round_significant(x, d + 1, Mode::HalfEven, Reading::Exact).unwrap();
        assert_eq!(read.to_bits(), want.to_bits(), "{x:e} {d} {text}");
    });
}
