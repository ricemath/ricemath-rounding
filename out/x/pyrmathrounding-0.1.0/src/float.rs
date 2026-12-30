//! The float trait of the crate: `f32` and `f64`.

use core::fmt::{Debug, Display};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
pub trait Float: Copy + Debug + Display + PartialOrd + private::Sealed {
    /// The value of a decimal text, with one correct rounding to the nearest value.
    #[must_use]
    fn parse(text: &str) -> Option<Self>;
    /// True when the value is neither infinite nor NaN.
    #[must_use]
    fn is_finite(self) -> bool;
    /// True when the sign bit is set.
    #[must_use]
    fn is_negative(self) -> bool;
    /// The absolute value.
    #[must_use]
    fn abs(self) -> Self;
    /// The value with the other sign.
    #[must_use]
    fn negate(self) -> Self;
}

macro_rules! impl_float {
    ($t:ty, $bits:ty) => {
        impl Float for $t {
            #[inline]
            fn parse(text: &str) -> Option<Self> {
                text.parse().ok()
            }
            #[inline]
            fn is_finite(self) -> bool {
                <$t>::is_finite(self)
            }
            #[inline]
            fn is_negative(self) -> bool {
                <$t>::is_sign_negative(self)
            }
            #[inline]
            fn abs(self) -> Self {
                <$t>::from_bits(self.to_bits() & !(1 << (<$bits>::BITS - 1)))
            }
            #[inline]
            fn negate(self) -> Self {
                -self
            }
        }
    };
}

impl_float!(f32, u32);
impl_float!(f64, u64);
