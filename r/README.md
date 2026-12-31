# ricemathrounding for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-rounding/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-rounding/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-rounding/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-rounding/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-rounding/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-rounding/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-rounding/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-rounding/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-rounding/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-rounding/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-rounding/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-rounding/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-rounding/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-rounding/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-rounding/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-rounding/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-rounding/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-rounding/blob/main/vb/README.md)









This library rounds a decimal number in the way you choose, and it tells you the rule.
It works on 32-bit and 64-bit floats and on signed 64-bit whole numbers.
It calls the C library of `ricemath-rounding`.

## Install

Install the package:

```r
install.packages("ricemathrounding")
```

If the registry does not have this version, build it from the source. You need R, a C compiler and Rust with Cargo.
From the root of the checkout, run:

```sh
cargo build --release --manifest-path capi/Cargo.toml
R CMD INSTALL r
```

The R package links the C static library. The installed package needs no Rust tools.
For a source archive or a separate C build, set `RICEMATH_ROUNDING_INCLUDE` to the
absolute path of the C header folder. Set `RICEMATH_ROUNDING_ARCHIVE` to the
absolute path of `libricemath_rounding_capi.a` before you run `R CMD INSTALL`.
The supplied link flags support Unix systems.

## Example

```r
library(ricemathrounding)
print(round_decimals(2.5, 0, "half_even", "exact"))
cat(write_fixed(2.675, 2, "half_up", "shortest"), "\n", sep = "")
```

Output:

```text
[1] 2
2.68
```

## Modes and readings

Choose `half_even`, `half_up`, `half_down`, `up`, `down`, `ceiling` or `floor`.
The default is `half_even`. It sends a tie to the even digit.
`half_up` sends a tie away from zero. `half_down` sends it toward zero.
`up` rounds away from zero. `down` rounds toward zero.
`ceiling` rounds toward positive infinity. `floor` rounds toward negative infinity.
The three half modes choose the nearest result outside a tie.

Choose `exact` for the exact stored binary value, or `shortest` for the shortest
decimal text that gives the same float. The default is `exact`.

## Inputs, units and results

Each function takes one value at a time. Use `vapply` for a vector.
`x` must be finite. NaN, NA and infinity give an error.
`mode` and `reading` take the names above.
Each float function has an `_f32` form. It first converts `x` and `step` to 32-bit
floats. Its numeric result is that 32-bit float stored in an R double.
The other forms use R doubles, which are 64-bit floats.
All counts are whole numbers. A count has no physical unit.
`x` and `step` use the same units. A numeric result keeps the units of `x`.
Text shows the number only; it adds no unit label.

### `round_decimals(x, decimals, mode = "half_even", reading = "exact")`

Rounds a number to a chosen count of decimal places. Use it for a price, a measurement or any value that must have a fixed number of digits after the point. A negative count rounds to tens, hundreds and so on.

`decimals` is from -1100 to 1100. A negative count rounds to tens, hundreds and so on. The result is the float nearest to the exact decimal result. Zero keeps its sign.

The 32-bit form is `round_decimals_f32(x, decimals, mode = "half_even", reading = "exact")`.

### `round_significant(x, figures, mode = "half_even", reading = "exact")`

Rounds a number to a chosen count of significant figures. Use it when a result must keep only the digits that mean something, such as 3 figures of a lab value.

`figures` is from 1 to 4294967295. Leading zeros do not count. The result is the float nearest to the decimal result. Zero keeps its sign. A count larger than the digits of `x` leaves `x` unchanged.

The 32-bit form is `round_significant_f32(x, figures, mode = "half_even", reading = "exact")`.

### `round_to_multiple(x, step, mode = "half_even", reading = "exact")`

Rounds a number to the nearest multiple of a step. Use it to snap a value to 0.25, 0.05 or any other step greater than zero.

`step` is finite and greater than zero. The result is the float nearest to the exact multiple of `step`. Zero keeps the sign of `x`.

The 32-bit form is `round_to_multiple_f32(x, step, mode = "half_even", reading = "exact")`.

### `divide_rounded(a, b, mode = "half_even")`

Divides one whole number by another and rounds the quotient to a whole number with a mode. Use it when you must split a count without a float, for example an average of integer counts.

`a` and `b` are signed 64-bit whole numbers as decimal strings. `b` must not be zero. Numeric input is also accepted for whole numbers with absolute value at most 9007199254740991. The result is a decimal string. This keeps every integer bit. The units are the units of `a` divided by the units of `b`.

### `write_fixed(x, decimals, mode = "half_even", reading = "exact")`

Writes a number as fixed decimal text with a chosen count of places, such as `1.50`. Use it to show a number to a person or to a file.

`decimals` is from 0 to 1100. The result is a character string with trailing zeros and the sign, also `-0.00`. With zero places there is no point.

The 32-bit form is `write_fixed_f32(x, decimals, mode = "half_even", reading = "exact")`.

### `write_scientific(x, decimals, mode = "half_even", reading = "exact")`

Writes a number in scientific notation with a chosen count of places after the first digit, such as `1.23e3`. Use it for very large or very small values.

`decimals` is from 0 to 1100, counted after the first digit. The result is a character string with trailing zeros and the sign. The exponent has no plus sign or leading zeros. For example, 1.5 with two places is `1.50e0`.

The 32-bit form is `write_scientific_f32(x, decimals, mode = "half_even", reading = "exact")`.

## Errors

A bad call raises an R error. Its message names the argument and the rule.
For example, `round_significant(1, 0)` reports `figures: must be positive (status 1)`.
C status 1 means bad input. Status 2 means a short buffer. Status 3 means overflow.
Status 4 means a null pointer. Status 5 means an internal error.
R input checks report the argument and rule without a C status.

Use `tryCatch` to handle an error and continue:

```r
message <- tryCatch(round_significant(1, 0), error = conditionMessage)
stopifnot(grepl("figures:", message, fixed = TRUE))
```

## Release notes

Version 0.1.0 adds the eleven C functions as R functions.
It includes the 32-bit forms, decimal text output and exact 64-bit integer division.

[Source folder](https://github.com/ricemath/ricemath-rounding/tree/main/r).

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
