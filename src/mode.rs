//! The rounding modes and the two ways to read a binary float as a decimal number.

use core::cmp::Ordering;

/// What to do with a value that is between two results.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Mode {
    /// To the nearest result; a tie goes to the even digit (banker's rounding).
    HalfEven,
    /// To the nearest result; a tie goes away from 0 (the school rule).
    HalfUp,
    /// To the nearest result; a tie goes toward 0.
    HalfDown,
    /// Away from 0.
    Up,
    /// Toward 0.
    Down,
    /// Toward positive infinity.
    Ceiling,
    /// Toward negative infinity.
    Floor,
}

/// Which decimal number a binary float stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Reading {
    /// The exact binary value: `2.675_f64` is a little less than 2.675.
    Exact,
    /// The shortest decimal text that gives the same float: `2.675_f64` is 2.675.
    Shortest,
}

impl Mode {
    /// True when the kept digits go up by one unit in size. `odd`: the last kept digit is odd;
    /// `half`: the dropped part against one half; `zero`: the dropped part is 0.
    pub(crate) fn increments(self, negative: bool, odd: bool, half: Ordering, zero: bool) -> bool {
        match self {
            Self::HalfEven => half.is_gt() || (half.is_eq() && odd),
            Self::HalfUp => half.is_ge(),
            Self::HalfDown => half.is_gt(),
            Self::Up => !zero,
            Self::Down => false,
            Self::Ceiling => !zero && !negative,
            Self::Floor => !zero && negative,
        }
    }
}
