//! A lab reports a concentration of 0.0123456 mol/L with three significant figures.

use std::io::Write as _;

use ricemath_rounding::{Mode, Reading, round_significant, write_scientific};

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let moles_per_litre = 0.012_345_6_f64;
    let kept = round_significant(moles_per_litre, 3, Mode::HalfEven, Reading::Shortest)?;
    let mut text = String::new();
    write_scientific(kept, 2, Mode::HalfEven, Reading::Shortest, &mut text)?;
    writeln!(
        std::io::stdout(),
        "value: {kept} mol/L, as text: {text} mol/L"
    )?;
    Ok(())
}
