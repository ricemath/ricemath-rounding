# Excel XLL

**Languages:** [Rust](https://github.com/ricemath/ricemath-rounding/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-rounding/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-rounding/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-rounding/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-rounding/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-rounding/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-rounding/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-rounding/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-rounding/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-rounding/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-rounding/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-rounding/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-rounding/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-rounding/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-rounding/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-rounding/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-rounding/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-rounding/blob/main/vb/README.md)









The Excel XLL is an add-in for Excel on Windows. It gives you the rounding functions as worksheet functions. You write `=ROUNDING.DECIMALS(A1, 2, 1, 1)` in a cell. The XLL uses the same C library as the other languages, so the results are the same.

Use the Office.js add-in when you work in Excel on the web or on a Mac. Use the XLL when you work in Excel for Windows (64-bit) and you want speed on large sheets. The two add-ins have the same function names, `ROUNDING.<ID>`. Load only one of them.

The XLL is not signed. It is not published. You build it yourself.

## Install

Do these steps by hand on your computer.

1. Build the XLL (see [Build](#build)). The file is `target/xll/ricemath_rounding.xll`.
2. Copy the file to a trusted folder.
3. The XLL is never signed. If you got the file from a download, right-click the file, choose **Properties**, tick **Unblock**, and choose **OK**.
4. In Excel, choose **File > Options > Add-ins**. At **Manage**, choose **Excel Add-ins** and choose **Go**. Choose **Browse** and select the file.
5. Windows SmartScreen or Excel can show a warning about an unsigned add-in. Read the warning, and continue only if you trust the file.

The build has no signing step and no certificate placeholder.

## Quick start

Write these formulas in cells:

```text
=ROUNDING.DECIMALS(2.675, 2, 1, 1)
=ROUNDING.MULTIPLE(2.675, 0.05, 99, 1)
```

The first cell shows `2.68`. The second cell shows `#NUM!`, because mode 99 does not exist.

## Functions

| Excel name | Arguments | C function |
| --- | --- | --- |
| `ROUNDING.DECIMALS` | x, decimals, mode, reading | `rm_rounding_round_decimals` |
| `ROUNDING.FIGURES` | x, figures, mode, reading | `rm_rounding_round_significant` |
| `ROUNDING.FIXED` | x, decimals, mode, reading | `rm_rounding_write_fixed` |
| `ROUNDING.SCIENTIFIC` | x, decimals, mode, reading | `rm_rounding_write_scientific` |
| `ROUNDING.MULTIPLE` | x, step, mode, reading | `rm_rounding_round_to_multiple` |
| `ROUNDING.DIVIDE` | a, b, mode | `rm_rounding_divide_rounded` |

**Mode numbers:** 0 halfEven, 1 halfUp, 2 halfDown, 3 up, 4 down, 5 ceiling, 6 floor.

**Reading numbers:** 0 exact binary value, 1 shortest decimal text.

### `ROUNDING.DECIMALS`

**In plain words:** Round a number to a number of decimal places.

**Call:** `=ROUNDING.DECIMALS(x, decimals, mode, reading)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | number | none | The number to round | any finite number |
| decimals | whole number | places | Decimal places | -2147483648 to 2147483647 |
| mode | whole number | code | Mode number | 0 to 6 |
| reading | whole number | code | Reading number | 0 or 1 |

**Result:** A number.

**Errors:** `#NUM!` when an argument is outside its limits. Fix the argument.

**Example:** `=ROUNDING.DECIMALS(2.675, 2, 1, 1)` shows `2.68`.

**Method:** The XLL calls the C function `rm_rounding_round_decimals`.

### `ROUNDING.FIGURES`

**In plain words:** Round a number to a number of significant figures.

**Call:** `=ROUNDING.FIGURES(x, figures, mode, reading)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | number | none | The number to round | any finite number |
| figures | whole number | figures | Significant figures | 0 to 4294967295 |
| mode | whole number | code | Mode number | 0 to 6 |
| reading | whole number | code | Reading number | 0 or 1 |

**Result:** A number.

**Errors:** `#NUM!` when an argument is outside its limits. Fix the argument.

**Example:** `=ROUNDING.FIGURES(123456, 3, 0, 0)` shows `123000`.

**Method:** The XLL calls the C function `rm_rounding_round_significant`.

### `ROUNDING.FIXED`

**In plain words:** Write a number as fixed point text.

**Call:** `=ROUNDING.FIXED(x, decimals, mode, reading)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | number | none | The number to write | any finite number |
| decimals | whole number | places | Decimal places | 0 to 4294967295 |
| mode | whole number | code | Mode number | 0 to 6 |
| reading | whole number | code | Reading number | 0 or 1 |

**Result:** Text.

**Errors:** `#NUM!` when an argument is outside its limits. Fix the argument.

**Example:** `=ROUNDING.FIXED(2.675, 2, 1, 1)` shows `2.68`.

**Method:** The XLL calls the C function `rm_rounding_write_fixed`.

### `ROUNDING.SCIENTIFIC`

**In plain words:** Write a number in scientific form.

**Call:** `=ROUNDING.SCIENTIFIC(x, decimals, mode, reading)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | number | none | The number to write | any finite number |
| decimals | whole number | places | Decimal places of the mantissa | 0 to 4294967295 |
| mode | whole number | code | Mode number | 0 to 6 |
| reading | whole number | code | Reading number | 0 or 1 |

**Result:** Text.

**Errors:** `#NUM!` when an argument is outside its limits. Fix the argument.

**Example:** `=ROUNDING.SCIENTIFIC(123456, 2, 0, 0)` shows text in scientific form.

**Method:** The XLL calls the C function `rm_rounding_write_scientific`.

### `ROUNDING.MULTIPLE`

**In plain words:** Round a number to a multiple of a step.

**Call:** `=ROUNDING.MULTIPLE(x, step, mode, reading)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | number | none | The number to round | any finite number |
| step | number | none | The step | finite, not zero |
| mode | whole number | code | Mode number | 0 to 6 |
| reading | whole number | code | Reading number | 0 or 1 |

**Result:** A number.

**Errors:** `#NUM!` when an argument is outside its limits. Fix the argument.

**Example:** `=ROUNDING.MULTIPLE(2.675, 0.05, 1, 1)` shows `2.7`.

**Method:** The XLL calls the C function `rm_rounding_round_to_multiple`.

### `ROUNDING.DIVIDE`

**In plain words:** Divide two whole numbers and round the quotient to a whole number.

**Call:** `=ROUNDING.DIVIDE(a, b, mode)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| a | whole number | none | The dividend | absolute value up to 2^53 |
| b | whole number | none | The divisor | absolute value up to 2^53, not zero |
| mode | whole number | code | Mode number | 0 to 6 |

**Result:** A whole number.

**Errors:** `#NUM!` when an argument is outside its limits, or when the divisor is zero. Fix the argument.

**Example:** `=ROUNDING.DIVIDE(7, 2, 1)` shows `4`.

**Method:** The XLL calls the C function `rm_rounding_divide_rounded`.

## Errors

| Error | Cause |
| --- | --- |
| `#NUM!` | An argument is outside its limits, or the C library reports an error. A whole number above 2^53 also gives `#NUM!`. |
| `#VALUE!` | The C library reports another error, or the text result is too long for Excel. |

## Number types

Excel numbers are doubles (64-bit floating point). The XLL has no `f32` function. A whole-number argument must be exact: Excel cannot hold a whole number above 2^53 exactly.

## Accuracy

Each UDF returns the bits of the C function. The harness replays every fixture row through the XLL and compares the bits.

## Release notes

This is the first version. It is not signed and it is not published.

## Help

Read [the C API guide](c-api.md) for the rules of each mode. Read the document of the Office.js add-in if you use Excel on the web.

## Technical notes

### Build

Run `tools/gate.sh`. It builds the C library for the `x86_64-pc-windows-gnu` target and links `target/xll/ricemath_rounding.xll` with mingw-w64.

### The declarations

The XLL has its own declarations of the Excel C API in `excel-xll/src/xll_abi.h`. The text is written new from the public reference. No Microsoft SDK file is in the tree, and none is fetched. Size checks in the build pin the layout of each type.

### Lint and tests

- gcc flags: `-std=c11 -Wall -Wextra -Wpedantic -Werror -Wconversion` and more (see `tools/gate.sh`).
- `clang-tidy` and `cppcheck` check the XLL sources and the harness.
- The harness `target/xll/harness.exe` plays the Excel host under wine. It loads the XLL, checks each registration, calls each UDF and replays the fixture rows.
- The wine prefix is `target/xll/wine`. The gate sets `WINEDLLOVERRIDES="mscoree,mshtml="` so that wine does not ask for extra components.
- A lint exception is written as `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.
- The harness also checks this document: it names every Excel id, and the example below equals the output of the XLL.

### Example

The harness prints three results of different modules (decimals, fixed text, multiple) and one `#NUM!` case. Numbers have 12 significant digits.

<!-- expected output of the XLL harness example -->
```text
ROUNDING.DECIMALS(2.675, 2, 1, 1) = 2.68
ROUNDING.FIXED(2.675, 2, 1, 1) = 2.68
ROUNDING.MULTIPLE(2.675, 0.05, 1, 1) = 2.7
ROUNDING.MULTIPLE(2.675, 0.05, 99, 1) = #NUM!
```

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
