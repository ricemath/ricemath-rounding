# ricemath-rounding

Languages: [Rust](README.md) · [C](docs/c-api.md) · [Python](python/README.md) · [JavaScript](wasm/js/README.md) · [R](r/README.md) · [Fortran](fortran/README.md) · [COBOL](cobol/README.md) · [Java](java/README.md) · [C# and .NET](csharp/README.md)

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

<!-- bibliography:start -->
Sources: 0 of 6 documented functions have a complete source and method; 6 are in the gap list. See [the bibliography](docs/pages/bibliography.md).
<!-- bibliography:end -->

## Status

Started. Nothing is published. `PLAN.md` lists the functions that follow.

## Example

```rust
use ricemath_rounding::{Mode, Reading, round_decimals};
assert_eq!(round_decimals(2.675, 2, Mode::HalfUp, Reading::Exact), Ok(2.67));
assert_eq!(round_decimals(2.675, 2, Mode::HalfUp, Reading::Shortest), Ok(2.68));
```

## Functions

- `round_significant`
- `round_to_multiple`, `divide_rounded`
- `write_fixed`, `write_scientific`
- `round_decimals`, types `Mode` and `Reading`

## C library

All six functions have C exports. Float functions support `double` and `float`.
See [the C API guide](docs/c-api.md) for build steps and errors.

A pure Go port of every function is in `go/` (package `rounding`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).
A native Ada 2022 port of every function is in `ada/` (Alire crate `ricemath_rounding`, standard library only); see [docs/ada.md](docs/ada.md).
A Perl binding of the C library (`Math::RiceMath::Rounding`, over FFI::Platypus) is in `perl/`; see [docs/perl.md](docs/perl.md).
- The MATLAB and Octave functions `ricemath.rounding` call the C library through one MEX file; see [docs/matlab.md](docs/matlab.md).
- [Excel XLL](docs/excel-xll.md)
- [Excel add-in](docs/excel.md)

## Fortran module

`fortran/` provides all eleven C exports through `iso_c_binding`.
See [the Fortran guide](fortran/README.md) for fpm build steps, functions and errors.

## COBOL binding

`cobol/` calls the C library from GnuCOBOL with copybooks for the constants and the detail record.
See [the COBOL guide](cobol/README.md) for build steps, functions and errors.

## WebAssembly package

`wasm/` builds `@ricemath/rounding` for Node and web pages. See `wasm/js/README.md`.

## Limits

No decimal number type, no money type, no locale text and no random rounding.

## Licence

MIT OR Apache-2.0. See `PROVENANCE.md` for the sources.
