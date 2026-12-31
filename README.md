# ricemath-rounding

**Languages:** [Rust](https://github.com/ricemath/ricemath-rounding/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-rounding/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-rounding/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-rounding/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-rounding/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-rounding/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-rounding/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-rounding/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-rounding/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-rounding/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-rounding/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-rounding/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-rounding/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-rounding/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-rounding/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-rounding/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-rounding/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-rounding/blob/main/vb/README.md)








This library rounds a decimal number in the way you choose, and it tells you the rule. It works on `f32` and `f64` numbers and on whole numbers (`i64`).

**What you can do with it:**

- Round a price or a measurement to a number of decimal places: `round_decimals`.
- Round to tens, hundreds or thousands with a negative number of places: `round_decimals`.
- Keep a number of significant figures, for example 3 figures of a lab result: `round_significant`.
- Snap a value to the nearest step, such as 0.25 or 0.05: `round_to_multiple`.
- Divide two whole numbers and round the quotient with a rule you choose: `divide_rounded`.
- Print a rounded number as fixed text such as `1.50`: `write_fixed`.
- Print a rounded number in scientific notation such as `1.23e3`: `write_scientific`.
- Decide how a tie like 2.5 is treated, with seven modes, including banker's rounding.

Read the full guide with pictures in [docs/pages/functions.md](docs/pages/functions.md).

## Sources

The [bibliography](https://github.com/ricemath/ricemath-rounding/blob/main/docs/bibliography/README.md) names the source of each function.

## Install

Run `cargo add ricemath-rounding`.

For a system without the standard library, add this line to `Cargo.toml`:

```toml
ricemath-rounding = { version = "0.1.0", default-features = false }
```

The default `std` feature implements `std::error::Error` for the crate's error type. There are no other selectable features.

If the registry does not have this version, build it from the source:

```sh
cargo build --release
```

## Quick start

```rust
use ricemath_rounding::{Mode, Reading, round_decimals};

fn main() {
    let exact = round_decimals(2.675, 2, Mode::HalfUp, Reading::Exact).unwrap();
    let shortest = round_decimals(2.675, 2, Mode::HalfUp, Reading::Shortest).unwrap();
    println!("{exact}");
    println!("{shortest}");
}
```

It prints:

```text
2.67
2.68
```

The binary value of 2.675 is a little below 2.675, so `Reading::Exact` gives 2.67.
`Reading::Shortest` reads the number as the text 2.675 and gives 2.68.

## Functions

- `round_decimals`, with the types `Mode` and `Reading`
- `round_significant`
- `round_to_multiple`, `divide_rounded`
- `write_fixed`, `write_scientific`

See [docs/pages/functions.md](docs/pages/functions.md) for each function, with pictures.
See [docs/pages/examples.md](docs/pages/examples.md) for three examples from daily work, with output.
See the [task guides](docs/guide/index.md) to choose a function for your task.

Each function `name` takes `f64`. `name_f32` takes `f32` and rounds one time. `name_u` takes measured numbers. `name_ratio` takes integers and exact ratios. A ratio result is exact when its calculation fits the exact integer fraction; otherwise the function returns an overflow error. A 64-bit integer that `f64` cannot hold is an error. The complete list is in `docs/number-forms.tsv`.

For example, `round_decimals(1.25, 1, Mode::HalfEven, Reading::Exact)` gives `1.2`; `round_decimals_f32(1.25_f32, 1, Mode::HalfEven, Reading::Exact)` gives `1.2_f32`; `round_to_multiple_u(7.0, 2.0, Mode::HalfEven, Reading::Exact)` gives `8.0`; and `round_to_multiple_ratio((7, 1), (2, 1), Mode::HalfEven, Reading::Exact)` gives `8.0`.

## Other languages

All functions have C exports. See [the C API guide](docs/c-api.md) for build steps and errors.
The language line above links to the page of each language.
The Excel XLL is in [docs/excel-xll.md](docs/excel-xll.md).

## Limits

No decimal number type, no money type, no locale text and no random rounding.

## Release notes

Version 0.1.0 (2026-12-24) is the first version. It has all the functions above, bindings for many languages and C archives for six platforms.
See [CHANGELOG.md](CHANGELOG.d/) for the full list.

## Licence

MIT OR Apache-2.0.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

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
