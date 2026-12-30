//! A workshop cuts a board of 7.33 metres to the nearest 0.25 metre step, and three friends
//! share a bill of 1000 cents so that the share is a whole number of cents.

use std::io::Write as _;

use ricemath_rounding::{Mode, Reading, divide_rounded, round_to_multiple};

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let board_metres = round_to_multiple(7.33_f64, 0.25, Mode::HalfUp, Reading::Shortest)?;
    let share_cents = divide_rounded(1000, 3, Mode::HalfEven)?;
    writeln!(std::io::stdout(), "board: {board_metres} metres")?;
    writeln!(std::io::stdout(), "share: {share_cents} cents")?;
    Ok(())
}
