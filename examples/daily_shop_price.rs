//! A shop adds 8.25 percent tax to a price in dollars and rounds the total to whole cents.

use std::io::Write as _;

use ricemath_rounding::{Mode, Reading, round_decimals, write_fixed};

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let price_dollars = 19.99_f64;
    let total = round_decimals(price_dollars * 1.0825, 2, Mode::HalfUp, Reading::Shortest)?;
    let mut text = String::new();
    write_fixed(total, 2, Mode::HalfUp, Reading::Shortest, &mut text)?;
    writeln!(std::io::stdout(), "total: {text} dollars")?;
    Ok(())
}
