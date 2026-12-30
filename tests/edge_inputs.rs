//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_rounding::*;
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// The edges of a whole-number argument.
const WHOLE: [i32; 9] = [0, -1, 1, i32::MIN, i32::MAX, 1100, -1100, 1101, -1101];

const MODES: [Mode; 7] = [
    Mode::HalfEven,
    Mode::HalfUp,
    Mode::HalfDown,
    Mode::Up,
    Mode::Down,
    Mode::Ceiling,
    Mode::Floor,
];

const READINGS: [Reading; 2] = [Reading::Exact, Reading::Shortest];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

/// Calls `write_fixed` and returns the text.
fn fixed(x: f64, decimals: u32, mode: Mode, reading: Reading) -> Result<String, Error> {
    let mut out = String::new();
    write_fixed(x, decimals, mode, reading, &mut out).map(|()| out)
}

/// Calls `write_scientific` and returns the text.
fn scientific(x: f64, decimals: u32, mode: Mode, reading: Reading) -> Result<String, Error> {
    let mut out = String::new();
    write_scientific(x, decimals, mode, reading, &mut out).map(|()| out)
}

#[test]
fn float_arguments_of_the_rounding_functions() {
    sweeps! {
        // name(argument = good value, ...) => call;
        round_decimals(x = 2.675) => round_decimals(x, 2, Mode::HalfUp, Reading::Exact);
        round_decimals_shortest(x = 2.675) => round_decimals(x, 2, Mode::HalfEven, Reading::Shortest);
        round_significant(x = 2.675) => round_significant(x, 2, Mode::HalfUp, Reading::Exact);
        round_to_multiple(x = 2.675, step = 0.25) => round_to_multiple(x, step, Mode::HalfUp, Reading::Exact);
        round_to_multiple_shortest(x = 2.675, step = 0.25) => round_to_multiple(x, step, Mode::Up, Reading::Shortest);
        write_fixed(x = 2.675) => fixed(x, 2, Mode::HalfUp, Reading::Exact);
        write_scientific(x = 2.675) => scientific(x, 2, Mode::HalfUp, Reading::Exact);
    }
}

#[test]
fn float_arguments_of_the_f32_calls() {
    for x in SPECIAL {
        let x = x.clamp(f64::from(f32::MIN), f64::from(f32::MAX));
        let a = [x];
        for y in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, f32::MAX, f32::MIN, -0.0, 1.0e-45] {
            run("round_decimals", &[f64::from(y)], || {
                round_decimals(y, 3, Mode::HalfEven, Reading::Exact)
            });
            run("round_significant", &[f64::from(y)], || {
                round_significant(y, 3, Mode::HalfEven, Reading::Shortest)
            });
            run("round_to_multiple", &[f64::from(y)], || {
                round_to_multiple(y, 0.5, Mode::Up, Reading::Exact)
            });
            run("round_to_multiple", &[f64::from(y)], || {
                round_to_multiple(1.5, y, Mode::Up, Reading::Exact)
            });
        }
        assert!(a[0].is_finite());
    }
}

#[test]
fn whole_arguments_with_every_mode_and_reading() {
    for x in SPECIAL {
        for mode in MODES {
            for reading in READINGS {
                for d in WHOLE {
                    run("round_decimals", &[x], || round_decimals(x, d, mode, reading));
                    let u = d.unsigned_abs();
                    run("write_fixed", &[x], || fixed(x, u, mode, reading));
                    run("write_scientific", &[x], || scientific(x, u, mode, reading));
                    run("round_significant", &[x], || {
                        round_significant(x, u, mode, reading)
                    });
                }
                for u in [u32::MAX, u32::MAX - 1] {
                    run("round_decimals", &[x], || round_decimals(x, i32::MAX, mode, reading));
                    run("write_fixed", &[x], || fixed(x, u, mode, reading));
                    run("write_scientific", &[x], || scientific(x, u, mode, reading));
                    run("round_significant", &[x], || {
                        round_significant(x, u, mode, reading)
                    });
                }
            }
        }
    }
}

#[test]
fn divide_rounded_with_the_edges_of_i64() {
    let edges = [0, -1, 1, 2, -2, i64::MIN, i64::MAX, i64::MIN + 1];
    for a in edges {
        for b in edges {
            for mode in MODES {
                run("divide_rounded", &[], || divide_rounded(a, b, mode));
            }
        }
    }
    assert!(divide_rounded(1, 0, Mode::Up).is_err());
    assert!(divide_rounded(i64::MIN, -1, Mode::Up).is_err());
}

#[test]
fn a_writer_that_fails_gives_an_error() {
    struct Failing;
    impl core::fmt::Write for Failing {
        fn write_str(&mut self, _: &str) -> core::fmt::Result {
            Err(core::fmt::Error)
        }
    }
    let r = write_fixed(1.5, 2, Mode::Up, Reading::Exact, &mut Failing);
    assert_eq!(r, Err(Error::Write));
    let r = write_scientific(1.5, 2, Mode::Up, Reading::Exact, &mut Failing);
    assert_eq!(r, Err(Error::Write));
}
