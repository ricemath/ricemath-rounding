# ricemath-rounding

**Languages:** [Rust](https://github.com/ricemath/ricemath-rounding/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-rounding/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-rounding/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-rounding/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-rounding/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-rounding/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-rounding/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-rounding/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-rounding/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-rounding/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-rounding/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-rounding/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-rounding/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-rounding/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-rounding/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-rounding/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-rounding/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-rounding/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-rounding/blob/main/blood/README.md)










## In plain words

This library rounds a decimal number in the way you choose, and it tells you the rule. It works on `f32` and `f64` numbers and on whole numbers (`i64`).

**What you can do with it:**

- Round a price or a measurement to a number of decimal places: [round_decimals](#round_decimals).
- Round to tens, hundreds or thousands with a negative number of places: [round_decimals](#round_decimals).
- Keep a number of significant figures, for example 3 figures of a lab result: [round_significant](#round_significant).
- Snap a value to the nearest step, such as 0.25 or 0.05: [round_to_multiple](#round_to_multiple).
- Divide two whole numbers and round the quotient with a rule you choose: [divide_rounded](#divide_rounded).
- Print a rounded number as fixed text such as `1.50`: [write_fixed](#write_fixed).
- Print a rounded number in scientific notation such as `1.23e3`: [write_scientific](#write_scientific).
- Decide how a tie like 2.5 is treated, with seven modes, including banker's rounding.

**Who uses it:**

- Scientists and lab technicians. They report a result with the right number of [significant figures](https://en.wikipedia.org/wiki/Significant_figures).
- Accountants and shop software authors. They round an amount to cents with a rule that the law or the contract names.
- Embedded engineers. The library is <abbr title="The code does not need an operating system library">no_std</abbr> and makes no allocation, so it runs on a small chip.
- Data and test engineers. They need the same rounded result on every machine, not a result that depends on a float quirk.

**Main topics:**

- [Rounding](https://en.wikipedia.org/wiki/Rounding): replace a number by a nearby simpler number. A *mode* says which neighbour wins.
- [Round half to even](https://en.wikipedia.org/wiki/Rounding#Rounding_half_to_even) (banker's rounding): a tie goes to the even digit, so errors do not pile up in one direction.
- [Floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic): a computer stores most decimal numbers as a nearby binary value. This causes the best-known surprise in rounding.
- [Significant figures](https://en.wikipedia.org/wiki/Significant_figures): the digits that carry meaning, counted from the first nonzero digit.
- [Scientific notation](https://en.wikipedia.org/wiki/Scientific_notation): a number written as digits times a power of ten, such as `1.23e3`.
- [Integer division](https://en.wikipedia.org/wiki/Euclidean_division): divide whole numbers and round the quotient.

**A small worked example.** The number 2.675 is stored as 2.67499999999999982236431605997495353221893310546875, a little less than 2.675. The library lets you pick which reading you want:

```rust
use ricemath_rounding::{Mode, Reading, round_decimals};
assert_eq!(round_decimals(2.675, 2, Mode::HalfUp, Reading::Exact), Ok(2.67));
assert_eq!(round_decimals(2.675, 2, Mode::HalfUp, Reading::Shortest), Ok(2.68));
assert_eq!(round_decimals(1250.0, -2, Mode::HalfEven, Reading::Exact), Ok(1200.0));
```

![A number line from 2.67 to 2.68. The stored float of 2.675 lies just below the halfway point, so Exact gives 2.67. The text 2.675 lies on the halfway point, so Shortest with HalfUp gives 2.68.](../images/rounding-exact-vs-shortest.svg)

## Words to know

- **Mode**: the rule for a value that sits between two results. There are seven: `HalfEven`, `HalfUp`, `HalfDown`, `Up`, `Down`, `Ceiling` and `Floor`. See [Rounding](https://en.wikipedia.org/wiki/Rounding).
- **Tie**: a value that is exactly halfway between two results, such as 2.5 between 2 and 3. See [Rounding half to even](https://en.wikipedia.org/wiki/Rounding#Rounding_half_to_even) and [round half away from zero](https://en.wikipedia.org/wiki/Rounding#Rounding_half_away_from_zero).
- **Banker's rounding**: another name for `HalfEven`. A tie goes to the even digit.
- **Reading**: which decimal number a binary float stands for. `Exact` uses the exact binary value. `Shortest` uses the shortest decimal text that gives the same float.
- **Float**: a number in [binary floating-point](https://en.wikipedia.org/wiki/Floating-point_arithmetic) form. The library accepts [`f32`](https://en.wikipedia.org/wiki/Single-precision_floating-point_format) and [`f64`](https://en.wikipedia.org/wiki/Double-precision_floating-point_format).
- **Significant figures**: see [Significant figures](https://en.wikipedia.org/wiki/Significant_figures). Leading zeros do not count.
- **Decimal places**: the digits after the [decimal point](https://en.wikipedia.org/wiki/Decimal_separator).
- **Scientific notation**: see [Scientific notation](https://en.wikipedia.org/wiki/Scientific_notation). The library writes `1.23e3` for 1230.
- **Ceiling and floor**: round toward positive or negative [infinity](https://en.wikipedia.org/wiki/Infinity). See [Floor and ceiling functions](https://en.wikipedia.org/wiki/Floor_and_ceiling_functions).
- **Remainder**: what is left after a division of whole numbers. See [Remainder](https://en.wikipedia.org/wiki/Remainder).
- **Overflow**: a result is too big for its type. See [Integer overflow](https://en.wikipedia.org/wiki/Integer_overflow).
- **Signed zero**: a float zero that has a sign, `-0.0`. See [Signed zero](https://en.wikipedia.org/wiki/Signed_zero). The library keeps the sign.
- **NaN**: "not a number", a float that is no number. See [NaN](https://en.wikipedia.org/wiki/NaN). The library rejects NaN and infinity.
- **no_std**: <abbr title="The code does not need an operating system library">no_std</abbr>. The library works on a bare chip.
- **Allocation**: <abbr title="A request for new memory while the program runs">allocation</abbr>. The library makes none. You give it a writer or buffer when it needs one.
- **Sealed trait**: <abbr title="A Rust trait that other crates cannot implement">sealed trait</abbr>. `Float` is sealed, so only `f32` and `f64` can use it.
- **`MAX_DECIMALS`**: the constant 1100. A number of decimal places must be from -1100 to 1100.

Each function `name` takes `f64`. `name_f32` takes `f32` and rounds one time. `name_u` takes measured numbers. `name_ratio` takes integers and exact ratios. A ratio result is exact when its calculation fits the exact integer fraction; otherwise the function returns an overflow error. A 64-bit integer that `f64` cannot hold is an error. The complete list is in `docs/number-forms.tsv`. For example, `round_decimals(1.25, 1, Mode::HalfEven, Reading::Exact)` gives `1.2`; `round_decimals_f32(1.25_f32, 1, Mode::HalfEven, Reading::Exact)` gives `1.2_f32`; `round_to_multiple_u(7.0, 2.0, Mode::HalfEven, Reading::Exact)` gives `8.0`; and `round_to_multiple_ratio((7, 1), (2, 1), Mode::HalfEven, Reading::Exact)` gives `8.0`.

## How the parts fit together

![A map of the functions. A float and a rule (Mode plus Reading) feed round_decimals, round_significant and round_to_multiple, which return a float, and write_fixed and write_scientific, which write text. Two integers and a Mode feed divide_rounded, which returns an i64.](../images/rounding-call-map.svg)

- **The rule** comes first. Every function takes a `Mode`. Each float function also takes a `Reading`, except `divide_rounded`, which works on whole numbers.
- **Rounding to a float:** [round_decimals](#round_decimals) counts places after the point, [round_significant](#round_significant) counts digits from the first nonzero digit, and [round_to_multiple](#round_to_multiple) rounds to a step.
- **Rounding to text:** [write_fixed](#write_fixed) and [write_scientific](#write_scientific) round once and write the digits. Use them to show a number, because a float cannot hold `1.50` with its trailing zero.
- **Rounding whole numbers:** [divide_rounded](#divide_rounded) needs no float and no `Reading`.
- **Usual order:** pick a `Mode`; pick a `Reading` (`Exact` when the stored binary value matters, `Shortest` when the decimal text you typed matters); call a rounding function; use the float, or call a writer to print it.
- **Use one instead of another:** to show a number, use a writer. To use it in a later calculation, use a rounding function. A function that cannot give a result returns an `Error`. No function panics.

![A table of the seven modes with their results for 2.5 and -2.5 rounded to a whole number.](../images/rounding-modes-on-a-tie.svg)

## Functions that round to a float

### round_decimals

**Sources:** none: the code is the reference.

**In plain words:** Rounds a number to a chosen count of decimal places. Use it for a price, a measurement or any value that must have a fixed number of digits after the point. A negative count rounds to tens, hundreds and so on.

**Inputs:** `x`: an `f32` or `f64` that is finite (not infinite and not NaN). `decimals`: an `i32` from -1100 to 1100; a negative value rounds to the left of the point. `mode`: one of the seven `Mode` values. `reading`: `Reading::Exact` or `Reading::Shortest`.

**Result:** The float nearest to the exact decimal result, with the sign of `x` kept when the result is 0.

**It fails when:** `x` is not finite or `decimals` is outside -1100 to 1100 (`InvalidInput`), or the result is not finite (`Overflow`).

**Method:** The function writes the decimal digits of `x`, cuts them at the chosen place, lets the mode decide whether to add one, and converts the digits back to a float.

**More detail:** The result is the float closest to the rounded decimal number. The reading matters because most decimal numbers are not exact in binary. The float 2.675 is a little below 2.675, so `Exact` rounds it down to 2.67 and `Shortest` sees the text 2.675 as a tie and, with `HalfUp`, gives 2.68. The mode only sees the digits that the reading gives, so the decision is exact and uses no float division. The method follows the rules of [rounding](https://en.wikipedia.org/wiki/Rounding). A negative `decimals` such as -2 turns 1250 into 1200 with `HalfEven`.

**How it fits:** Use [round_significant](#round_significant) when you want to count digits and not places. Use [write_fixed](#write_fixed) to show the result as text. Use [round_to_multiple](#round_to_multiple) for steps that are not powers of ten.

### round_significant

**Sources:** none: the code is the reference.

**In plain words:** Rounds a number to a chosen count of significant figures. Use it when a result must keep only the digits that mean something, such as 3 figures of a lab value.

**Inputs:** `x`: an `f32` or `f64` that is finite. `figures`: a `u32` greater than 0. `mode` and `reading` as in [round_decimals](#round_decimals).

**Result:** The float nearest to the decimal result. Zero keeps its sign. A carry can add an integer digit (9.99 to two figures gives 10). A `figures` count larger than the digits of `x` leaves `x` unchanged.

**It fails when:** `x` is not finite or `figures` is 0 (`InvalidInput`), or the result is not finite (`Overflow`).

**Method:** The function finds the first nonzero digit, cuts after `figures` digits, and lets the mode decide whether to add one.

**More detail:** [Significant figures](https://en.wikipedia.org/wiki/Significant_figures) count from the first nonzero digit, so 0.0125 to two figures is 0.012 with `HalfEven` and `Shortest`. With `Shortest`, a second rounding with the same arguments changes nothing for `HalfEven`, `HalfUp` and `HalfDown`. With `Exact` and a directed mode (`Up`, `Down`, `Ceiling`, `Floor`) a second rounding can change the result. The reason is that the float nearest to a decimal can sit a little above or below it. For example, 1.25 to two figures with `Down` gives 1.2, but the float 1.2 is 1.1999999999999999556 in binary, so the same call on it gives 1.1.

**How it fits:** It is the "count digits" version of [round_decimals](#round_decimals). Use [write_scientific](#write_scientific) to show the result in scientific notation.

### round_to_multiple

**Sources:** none: the code is the reference.

**In plain words:** Rounds a number to the nearest multiple of a step. Use it to snap a value to 0.25, 0.05 or any other step greater than zero.

**Inputs:** `x`: an `f32` or `f64` that is finite. `step`: the same float type, finite and greater than 0. `mode` and `reading` as in [round_decimals](#round_decimals).

**Result:** The float nearest to the exact multiple of `step`. Zero keeps the sign of `x`, and so does a result that rounds to zero.

**It fails when:** `x` is not finite, or `step` is not finite or not greater than 0 (`InvalidInput`), or the result is too large for the float type (`Overflow`).

**Method:** The function splits both numbers into digits, divides with integer arithmetic on a fixed 6144-bit buffer, and applies the mode to the exact remainder.

**More detail:** The quotient `x / step` is a ratio of two decimal numbers, either the exact binary values or the shortest decimal texts. The mode decides on that exact ratio, never on a float division, so a tie is a true tie. The method is [long division](https://en.wikipedia.org/wiki/Long_division) of big integers. Every finite `f32` and `f64` fits the buffer. For example 0.7 to a multiple of 0.25 with `Up` gives 0.75, and -2.5 to a multiple of 0.05 with `Ceiling` gives -2.45.

**How it fits:** For steps that are powers of ten, [round_decimals](#round_decimals) does the same job. For whole numbers use [divide_rounded](#divide_rounded). Use [write_fixed](#write_fixed) to show the result.

## Function that rounds whole numbers

### divide_rounded

**Sources:** none: the code is the reference.

**In plain words:** Divides one whole number by another and rounds the quotient to a whole number with a mode. Use it when you must split a count without a float, for example an average of integer counts.

**Inputs:** `a`: an `i64`, the dividend. `b`: an `i64` that is not 0, the divisor. `mode`: one of the seven `Mode` values.

**Result:** The rounded quotient as an `i64`.

**It fails when:** `b` is 0 (`InvalidInput`), or the result does not fit in `i64`, which happens only for `i64::MIN / -1` (`Overflow`).

**Method:** The function takes the integer quotient and the exact remainder of the absolute values, and the mode decides whether to add one.

**More detail:** The decision uses the exact [remainder](https://en.wikipedia.org/wiki/Remainder). A tie is a remainder of exactly half of `b`. `Up` goes away from zero, `Down` toward zero, `Ceiling` toward positive and `Floor` toward negative infinity. For example 7 divided by 2 is 3.5, a tie, and `HalfEven` gives 4. For -25 divided by 3 (about -8.33), `Floor` gives -9. The method is [integer division](https://en.wikipedia.org/wiki/Euclidean_division) with a chosen rounding of the quotient.

**How it fits:** It is the whole-number partner of [round_to_multiple](#round_to_multiple). It uses the same modes as [round_decimals](#round_decimals).

## Functions that write text

### write_fixed

**Sources:** none: the code is the reference.

**In plain words:** Writes a number as fixed decimal text with a chosen count of places, such as `1.50`. Use it to show a number to a person or to a file.

**Inputs:** `x`: an `f32` or `f64` that is finite. `decimals`: a `u32` from 0 to 1100. `mode` and `reading` as in [round_decimals](#round_decimals). `out`: a writer (`core::fmt::Write`) that you give.

**Result:** Nothing (`Ok(())`). The rounded text is in `out`, with trailing zeros and the sign (also `-0.00`). With 0 places there is no point.

**It fails when:** `x` is not finite or `decimals` is more than 1100 (`InvalidInput`), the digits do not fit the internal buffer (`Overflow`), or `out` reports an error (`Write`). In the first two cases `out` is unchanged. In the last case part of the text can be in `out`.

**Method:** The function writes the digits of `x`, rounds them once at the chosen place, and writes the result.

**More detail:** The text is the exact result of one rounding. The library never rounds a float and then prints it, so no second rounding can change a digit. For example 2.675 with 2 places, `HalfUp` and `Exact` is `2.67`, and 1.5 with 2 places is `1.50`. A tiny negative value such as -0.004 gives `-0.00`, because the sign stays. The method is [rounding](https://en.wikipedia.org/wiki/Rounding) applied to the decimal digits.

**How it fits:** Use [round_decimals](#round_decimals) when you need a float for a later calculation. Use [write_scientific](#write_scientific) for scientific notation.

### write_scientific

**Sources:** none: the code is the reference.

**In plain words:** Writes a number in scientific notation with a chosen count of places after the first digit, such as `1.23e3`. Use it for very large or very small values.

**Inputs:** `x`: an `f32` or `f64` that is finite. `decimals`: a `u32` from 0 to 1100, counted after the first digit. `mode`, `reading` and `out` as in [write_fixed](#write_fixed).

**Result:** Nothing (`Ok(())`). The text is in `out`, with trailing zeros, the sign, no plus sign and no leading zeros in the exponent. 1.5 with two places is `1.50e0`, and 0.05 with no place is `5e-2`. Zero is `0e0`, `0.00e0` and so on.

**It fails when:** The same as [write_fixed](#write_fixed).

**Method:** The function finds the first nonzero digit, rounds once at the chosen place, and writes the digit, the fraction and the exponent.

**More detail:** [Scientific notation](https://en.wikipedia.org/wiki/Scientific_notation) writes a number as digits times a power of ten. A carry can move the exponent: 9.99 with one place and `HalfUp` is `1.0e1`. The text is the exact result of one rounding. 1234.5 with two places and `HalfEven` is `1.23e3`.

**How it fits:** It is the scientific partner of [write_fixed](#write_fixed). To keep the digits as a float, use [round_significant](#round_significant).

<!-- user-page -->

## Language coverage

Each language folder has each function of the C header. The gate checks this with `tools/check_language_functions.py`. The exceptions are in [language-coverage.md](../language-coverage.md). The Go, Ada, Excel and XLL folders have no separate `f32` function: Go and Ada are generic over the float type, and an Excel number is a double.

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

## Functions with uncertainty

### round_decimals_u

**Sources:** none: same as `round_decimals`.

Takes measured `f64` inputs and the plain settings. Returns an `Uncertain<f64>`.
The value is the plain result. The standard deviation uses checked local slopes.
A plain error or an unavailable slope returns `PropagationError`.
A local constant region has zero standard deviation.
This estimate does not model a distribution across a rounding boundary.

```rust
use ricemath_rounding::{Measured, Mode, Reading, round_decimals_u};
let x = Measured::new(1.23, 0.001).unwrap();
let result = round_decimals_u(x, 1, Mode::HalfEven, Reading::Exact).unwrap();
assert_eq!(result.std_dev, 0.0);
```

### round_significant_u

**Sources:** none: same as `round_significant`.

Takes measured `f64` inputs and the plain settings. Returns an `Uncertain<f64>`.
The value is the plain result. The standard deviation uses checked local slopes.
A plain error or an unavailable slope returns `PropagationError`.
A local constant region has zero standard deviation.
This estimate does not model a distribution across a rounding boundary.

```rust
use ricemath_rounding::{Measured, Mode, Reading, round_significant_u};
let x = Measured::new(1.23, 0.001).unwrap();
let result = round_significant_u(x, 2, Mode::HalfEven, Reading::Exact).unwrap();
assert_eq!(result.std_dev, 0.0);
```

### round_to_multiple_u

**Sources:** none: same as `round_to_multiple`.

Takes measured `f64` inputs and the plain settings. Returns an `Uncertain<f64>`.
The value is the plain result. The standard deviation uses checked local slopes.
A plain error or an unavailable slope returns `PropagationError`.
A local constant region has zero standard deviation.
This estimate does not model a distribution across a rounding boundary.

```rust
use ricemath_rounding::{Measured, Mode, Reading, round_to_multiple_u};
let x = Measured::new(1.23, 0.001).unwrap();
let result = round_to_multiple_u(x, Measured::exact(0.5), Mode::HalfEven, Reading::Exact).unwrap();
assert_eq!(result.std_dev, 0.0);
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-rounding/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-rounding/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
