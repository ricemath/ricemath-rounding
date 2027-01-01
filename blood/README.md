# Blood rounding

**Languages:** [Rust](https://github.com/ricemath/ricemath-rounding/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-rounding/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-rounding/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-rounding/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-rounding/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-rounding/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-rounding/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-rounding/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-rounding/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-rounding/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-rounding/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-rounding/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-rounding/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-rounding/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-rounding/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-rounding/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-rounding/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-rounding/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-rounding/blob/main/blood/README.md)




Round decimal numbers with a rule you choose, from Blood.
This package is a native port. It is written in Blood. It calls no C library and no Rust library.

**Blood itself is pre-alpha. It changes often and is not for production use. This package is tested with Blood 0.0.25 only.**

## Install

Blood has no package registry. Add the package from its Git address with `blood pkg add`.
Give a tag or a full commit, and the folder of the package with `--path`:

```sh
blood pkg add github:ricemath/ricemath-rounding@<full commit> --path blood/rounding
```

`blood pkg add --help` lists the flags `--tag`, `--branch`, `--rev` and `--path`.
This repository has no release tag for the Blood package yet, so use a full commit of 40 hex digits.
Run `blood guide packages` for the rules of packages. Then run `blood pkg lock`.

## Example

Save this complete program as `main.blood` in a package that depends on `ricemath_rounding`:

```blood
namespace example

pub fn main() fails { std.sys.IoError } {
    provide { std.sys.Host } {
        let a = ricemath_rounding.round_decimals(2.5, 0, .HalfEven, .Exact) catch { e => {
            std.sys.Stdio.write_out("error: ${std.text.show(e)}\n")?
            return
        } }
        std.sys.Stdio.write_out("${a}\n")?
        let text = ""
        ricemath_rounding.write_fixed(2.675, 2, .HalfUp, .Shortest, mut text) catch { e => {
            std.sys.Stdio.write_out("error: ${std.text.show(e)}\n")?
            return
        } }
        std.sys.Stdio.write_out("${text}\n")?
        let _ = ricemath_rounding.divide_rounded(1, 0, .HalfEven) catch { e => {
            std.sys.Stdio.write_out("error: ${std.text.show(e)}\n")?
            return
        } }
    }
}
```

Output:

```text
2.0
2.68
error: b: must not be zero
```

## Errors

A function that cannot give a result fails with `Error`. The program can continue: use `catch`.
`Error.InvalidInput` names the bad argument and the reason.
`Error.Length` gives the expected and the found length.
`Error.Overflow` names the function whose result does not fit.
`Error.Write` means that your writer reported an error.
`std.text.show(e)` turns an error into text, as the example above does for a zero divisor.

## Modes and readings

`Mode.HalfEven` chooses the nearest result; ties go to even.
`HalfUp` sends ties away from zero. `HalfDown` sends ties toward zero.
`Up` rounds away from zero. `Down` rounds toward zero.
`Ceiling` rounds toward positive infinity. `Floor` rounds toward negative infinity.
`Reading.Exact` uses the exact binary value.
`Reading.Shortest` uses the shortest decimal text that gives the same float.

## Functions

Each float function has a form `name` (`f64`) and a form `name_f32` (`f32`). All float inputs must be finite.
The constant `MAX_DECIMALS` is 1100.

### round_decimals

Rounds a number to a chosen count of decimal places. Use it for a price, a measurement or any value that must have a fixed number of digits after the point. A negative count rounds to tens, hundreds and so on.
Inputs: `x`, a finite float. `decimals`, an `i32` from -1100 to 1100. `mode` and `reading`.
Result: the float nearest to the exact decimal result, with the sign of `x` kept when the result is 0.
It fails when `x` is not finite or `decimals` is outside -1100 to 1100 (`InvalidInput`), or the result is not finite (`Overflow`).

### round_significant

Rounds a number to a chosen count of significant figures. Use it when a result must keep only the digits that mean something, such as 3 figures of a lab value.
Inputs: `x`, a finite float. `figures`, a `u32` greater than 0. `mode` and `reading`.
Result: the float nearest to the decimal result. Zero keeps its sign. A carry can add an integer digit (9.99 to two figures gives 10). A `figures` count larger than the digits of `x` leaves `x` unchanged.
It fails when `x` is not finite or `figures` is 0 (`InvalidInput`), or the result is not finite (`Overflow`).

### round_to_multiple

Rounds a number to the nearest multiple of a step. Use it to snap a value to 0.25, 0.05 or any other step greater than zero.
Inputs: `x`, a finite float. `step`, the same float type, finite and greater than 0. `mode` and `reading`.
Result: the float nearest to the exact multiple of `step`. Zero keeps the sign of `x`, and so does a result that rounds to zero.
It fails when `x` is not finite, or `step` is not finite or not greater than 0 (`InvalidInput`), or the result is too large for the float type (`Overflow`).

### divide_rounded

Divides one whole number by another and rounds the quotient to a whole number with a mode. Use it when you must split a count without a float.
Inputs: `a`, an `i64`, the dividend. `b`, an `i64` that is not 0, the divisor. `mode`.
Result: the rounded quotient as an `i64`.
It fails when `b` is 0 (`InvalidInput`), or the result does not fit in `i64`, which happens only for the smallest `i64` divided by -1 (`Overflow`).

### write_fixed

Writes a number as fixed decimal text with a chosen count of places, such as `1.50`. Use it to show a number to a person or to a file.
Inputs: `x`, a finite float. `decimals`, a `u32` from 0 to 1100. `mode` and `reading`. `out`, a writer that you give (a string works).
Result: nothing. The rounded text is in `out`, with trailing zeros and the sign (also `-0.00`). With 0 places there is no point.
It fails when `x` is not finite or `decimals` is more than 1100 (`InvalidInput`), the digits do not fit (`Overflow`), or `out` reports an error (`Write`).

### write_scientific

Writes a number in scientific notation with a chosen count of places after the first digit, such as `1.23e3`. Use it for very large or very small values.
Inputs: `x`, a finite float. `decimals`, a `u32` from 0 to 1100, counted after the first digit. `mode`, `reading` and `out` as in `write_fixed`.
Result: nothing. The text is in `out`, with trailing zeros, the sign, no plus sign and no leading zeros in the exponent. 1.5 with two places is `1.50e0`, and 0.05 with no place is `5e-2`. Zero is `0e0`, `0.00e0` and so on.
It fails in the same cases as `write_fixed`.

## What is missing

Not in this language: `round_decimals_batch`, `round_significant_batch`, `round_to_multiple_batch`, and `BatchError` have no Blood twin. This package has no batch API. Call the scalar functions for each row. The forms with the endings `_ratio`, `_i64`, `_u` and `_propagate` are not here, because they need the shared number types as a Blood package. These public names of the Rust library have no Blood twin: `round_to_multiple_ratio`, `round_decimals_u`, `round_significant_u`, `round_to_multiple_u`, `Float`, `ExactNumber`, `Fraction`, `Measured`, `Uncertain`, `UncertainError`, `PropagationError`.

Faults of the Blood compiler that the package works around are in [COMPILER-BUGS.md](COMPILER-BUGS.md).

## Release notes

First Blood package: the functions above, with tests and an exact replay of the values of the Rust library.

## Source

The source is in the folder [blood/rounding](https://github.com/ricemath/ricemath-rounding/tree/main/blood/rounding) of the repository.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-rounding/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-rounding/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
