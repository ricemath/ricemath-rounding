# Examples from daily work

**Languages:** [Rust](https://github.com/ricemath/ricemath-rounding/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-rounding/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-rounding/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-rounding/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-rounding/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-rounding/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-rounding/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-rounding/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-rounding/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-rounding/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-rounding/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-rounding/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-rounding/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-rounding/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-rounding/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-rounding/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-rounding/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-rounding/blob/main/vb/README.md)




Each example below is a program in the folder `examples/`. The gate runs each program and compares its output with the text on this page.

## A price with tax

A shop adds 8.25 percent tax to a price of 19.99 dollars. The total goes to whole cents. A tie goes up, as the school rule says.

Program: `examples/daily_shop_price.rs`

```rust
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
```

It prints:

```text
total: 21.64 dollars
```

## A lab result

A lab measures 0.0123456 mol/L. The report keeps three significant figures. A tie goes to the even digit.

Program: `examples/daily_lab_result.rs`

```rust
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
```

It prints:

```text
value: 0.0123 mol/L, as text: 1.23e-2 mol/L
```

## A board and a bill

A workshop cuts a board of 7.33 metres to the nearest step of 0.25 metre. Three friends share a bill of 1000 cents.

Program: `examples/daily_cut_and_share.rs`

```rust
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
```

It prints:

```text
board: 7.25 metres
share: 333 cents
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-rounding/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-rounding/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
