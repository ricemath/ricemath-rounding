//! Decimal rounding of f32 and f64 with a stated rule: decimal places, significant figures, multiples and integer division, with seven modes that include banker's rounding, on the exact binary value or on the shortest decimal text. `no_std`, no allocation.
//!
//! The seed has `round_decimals`, types `Mode` and `Reading`. `PLAN.md` lists the functions that follow.
#![no_std]
#![forbid(unsafe_code)]

mod decimals;
mod error;
mod figures;
mod float;
mod format;
mod mode;
mod multiple;

pub use decimals::{MAX_DECIMALS, round_decimals};
pub use error::Error;
pub use figures::round_significant;
pub use float::Float;
pub use format::{write_fixed, write_scientific};
pub use mode::{Mode, Reading};
pub use multiple::{divide_rounded, round_to_multiple};
