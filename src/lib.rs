//! Decimal rounding of f32 and f64 with a stated rule: decimal places, significant figures, multiples and integer division, with seven modes that include banker's rounding, on the exact binary value or on the shortest decimal text. `no_std`, no allocation.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! The seed has `round_decimals`, types `Mode` and `Reading`. `PLAN.md` lists the functions that follow.
//!
//! For a system without the standard library, add this line to `Cargo.toml`:
//!
//! ```toml
//! ricemath-rounding = { version = "0.1.0", default-features = false }
//! ```
//!
//! The default `std` feature implements `std::error::Error` for the crate's error type. There are no other selectable features.
#![no_std]
#![forbid(unsafe_code)]

mod batch;
mod decimals;
mod error;
mod figures;
mod float;
mod format;
mod mode;
mod multiple;
mod number;
mod numeric_slope;
mod uncertain;

pub use batch::{
    BatchError, round_decimals_batch, round_significant_batch, round_to_multiple_batch,
};
pub use decimals::{MAX_DECIMALS, round_decimals};
pub use error::Error;
pub use figures::round_significant;
pub use float::Float;
pub use format::{write_fixed, write_scientific};
pub use mode::{Mode, Reading};
pub use multiple::{divide_rounded, round_to_multiple, round_to_multiple_ratio};
pub use number::{ExactNumber, Fraction};

pub use uncertain::{
    Measured, PropagationError, Uncertain, UncertainError, round_decimals_u, round_significant_u,
    round_to_multiple_u,
};
