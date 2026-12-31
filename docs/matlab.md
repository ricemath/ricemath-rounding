# MATLAB and Octave library

**Languages:** [Rust](https://github.com/ricemath/ricemath-rounding/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-rounding/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-rounding/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-rounding/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-rounding/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-rounding/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-rounding/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-rounding/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-rounding/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-rounding/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-rounding/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-rounding/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-rounding/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-rounding/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-rounding/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-rounding/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-rounding/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-rounding/blob/main/vb/README.md)









The package `ricemath.rounding` rounds a number with a rule that you choose.
It calls the C library of this project, so a result has the same bits as the Rust result.
It rounds to decimal places, to significant figures, and to a multiple of a step.
It writes fixed text and scientific text.
It divides whole numbers and rounds the quotient.
For the words that this page uses, see [the function guide](pages/functions.md).

## Install

Install the Octave package:

```matlab
pkg install -forge ricemath-rounding
```

If the registry does not have this version, build it from the source:

### Build with Octave

Run these commands from the root of the clone. Octave 8 or newer is needed.

```sh
cargo build --offline --locked --release -p ricemath-rounding-capi
mkdir -p target/matlab
mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_rounding_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_rounding_mex.mex
```

Then use the functions from the folders:

```matlab
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

To install an Octave package, build the tarball and install it:

```matlab
addpath('matlab/pkg');
tarball = build_pkg(tempname(), 'target/matlab/ricemath_rounding_mex.mex');
pkg install -local ricemath-rounding-0.1.0.tar.gz
pkg load ricemath-rounding
```

Give `pkg install` the full path that `build_pkg` returns.
`build_pkg` writes only into the folder that you give. It does not write into the clone.

### Build with MATLAB

Build the C library as above. Then run this line in MATLAB, from the root of the clone:

```matlab
mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_rounding_capi.a -outdir target/matlab
```

Running `checkcode` on the files is a check that you can run.

## Quick start

Read the full example in [Example](#example). A call gives the result:

```matlab
ricemath.rounding.round_decimals(2.675, 2, 1, 0)   % 2.67
ricemath.rounding.round_decimals(2.675, 2, 1, 1)   % 2.68
```

Ask for a second output to get an error as a value:

```matlab
[r, err] = ricemath.rounding.round_decimals(2.5, 2, 9, 0);
err.kind_name   % input
```

## Functions

| Function | C export | Result |
| --- | --- | --- |
| [`round_decimals`](#round_decimals) | `rm_rounding_round_decimals`, `_f32` | rounded array |
| [`round_significant`](#round_significant) | `rm_rounding_round_significant`, `_f32` | rounded array |
| [`round_to_multiple`](#round_to_multiple) | `rm_rounding_round_to_multiple`, `_f32` | rounded array |
| [`write_fixed`](#write_fixed) | `rm_rounding_write_fixed`, `_f32` | text (cell array for an array) |
| [`write_scientific`](#write_scientific) | `rm_rounding_write_scientific`, `_f32` | text (cell array for an array) |
| [`divide_rounded`](#divide_rounded) | `rm_rounding_divide_rounded` | `int64` array |
| [`version`](#version) | none (reads the library) | text |

All calls are `ricemath.rounding.<name>(...)`. The mode is a number from 0 to 6:

| Mode | Rule |
| --- | --- |
| 0 | Nearest; ties go to the even result. |
| 1 | Nearest; ties go away from zero. |
| 2 | Nearest; ties go toward zero. |
| 3 | Away from zero. |
| 4 | Toward zero. |
| 5 | Toward positive infinity. |
| 6 | Toward negative infinity. |

The reading is 0 for the exact binary value and 1 for the shortest decimal text.

### `round_decimals`

**In plain words:** Round to a number of decimal places. A negative number rounds to tens, hundreds and so on.

**Call:** `out = ricemath.rounding.round_decimals(x, decimals, mode, reading)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real `double` or `single` array | none | Numbers to round. | Finite. |
| `decimals` | integer | places | Places after the point. | -1100 to 1100; one value or the size of `x`. |
| `mode` | integer | none | The rule. | 0 to 6. |
| `reading` | integer | none | Which decimal value the float stands for. | 0 or 1. |

**Result:** An array of the size and class of `x`. With two outputs, the second output is `[]`.

**Errors:**

| Identifier | Cause | Fix |
| --- | --- | --- |
| `ricemath:rounding:input` | A mode, reading or `x` is not valid. | Use a mode from 0 to 6 and a finite `x`. |
| `ricemath:rounding:overflow` | The result is too big. | Use a smaller number of places. |
| `ricemath:rounding:length` | `decimals` and `x` have different sizes. | Give one value, or the same size. |

**Example:**

```matlab
ricemath.rounding.round_decimals(1250, -2, 0, 0)   % 1200
```

**Method:** The C library rounds the value once. No MATLAB code does arithmetic.

### `round_significant`

**In plain words:** Keep a number of significant figures.

**Call:** `out = ricemath.rounding.round_significant(x, figures, mode, reading)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real `double` or `single` array | none | Numbers to round. | Finite. |
| `figures` | integer | digits | Digits to keep. | At least 1; one value or the size of `x`. |
| `mode` | integer | none | The rule. | 0 to 6. |
| `reading` | integer | none | Which decimal value the float stands for. | 0 or 1. |

**Result:** An array of the size and class of `x`.

**Errors:**

| Identifier | Cause | Fix |
| --- | --- | --- |
| `ricemath:rounding:input` | An argument is not valid. | Check the limits above. |
| `ricemath:rounding:length` | The sizes differ. | Give one value, or the same size. |

**Example:**

```matlab
ricemath.rounding.round_significant(123456, 3, 0, 0)   % 123000
```

**Method:** The C library finds the first nonzero digit and rounds from there.

### `round_to_multiple`

**In plain words:** Snap a value to the nearest step, such as 0.5 or 0.05.

**Call:** `out = ricemath.rounding.round_to_multiple(x, step, mode, reading)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real `double` or `single` array | none | Numbers to round. | Finite. |
| `step` | real | same as `x` | The step. | Finite and not zero; one value or the size of `x`. |
| `mode` | integer | none | The rule. | 0 to 6. |
| `reading` | integer | none | Which decimal value the float stands for. | 0 or 1. |

**Result:** An array of the size and class of `x`.

**Errors:**

| Identifier | Cause | Fix |
| --- | --- | --- |
| `ricemath:rounding:input` | The step is zero, or an argument is not valid. | Use a nonzero step. |
| `ricemath:rounding:overflow` | The result is too big. | Use a smaller `x` or step. |

**Example:**

```matlab
ricemath.rounding.round_to_multiple(7.3, 0.5, 0, 0)   % 7.5
```

**Method:** The C library divides by the step, rounds, and multiplies back.

### `write_fixed`

**In plain words:** Write a rounded number as fixed text such as `1.50`.

**Call:** `text = ricemath.rounding.write_fixed(x, decimals, mode, reading)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real `double` or `single` array | none | Numbers to write. | Finite. |
| `decimals` | integer | places | Places after the point. | 0 or more; one value or the size of `x`. |
| `mode` | integer | none | The rule. | 0 to 6. |
| `reading` | integer | none | Which decimal value the float stands for. | 0 or 1. |

**Result:** Text for one number. A cell array of text, of the size of `x`, for an array.

**Errors:**

| Identifier | Cause | Fix |
| --- | --- | --- |
| `ricemath:rounding:input` | An argument is not valid. | Check the limits above. |
| `ricemath:rounding:length` | The sizes differ. | Give one value, or the same size. |

**Example:**

```matlab
ricemath.rounding.write_fixed(2.675, 2, 1, 1)   % 2.68
```

**Method:** The C library rounds once and writes the digits.

### `write_scientific`

**In plain words:** Write a rounded number in scientific notation such as `1.23e3`.

**Call:** `text = ricemath.rounding.write_scientific(x, decimals, mode, reading)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real `double` or `single` array | none | Numbers to write. | Finite. |
| `decimals` | integer | places | Places after the point of the mantissa. | 0 or more; one value or the size of `x`. |
| `mode` | integer | none | The rule. | 0 to 6. |
| `reading` | integer | none | Which decimal value the float stands for. | 0 or 1. |

**Result:** Text for one number. A cell array of text for an array.

**Errors:**

| Identifier | Cause | Fix |
| --- | --- | --- |
| `ricemath:rounding:input` | An argument is not valid. | Check the limits above. |
| `ricemath:rounding:length` | The sizes differ. | Give one value, or the same size. |

**Example:**

```matlab
ricemath.rounding.write_scientific(1234.5, 2, 0, 0)   % 1.23e3
```

**Method:** The C library rounds once and writes the digits and the exponent.

### `divide_rounded`

**In plain words:** Divide two whole numbers and round the quotient.

**Call:** `q = ricemath.rounding.divide_rounded(a, b, mode)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | integer array | none | Dividend. | Fits `int64`. |
| `b` | integer array | none | Divisor. | Not zero. |
| `mode` | integer | none | The rule. | 0 to 6. |

**Result:** An `int64` array.

**Errors:**

| Identifier | Cause | Fix |
| --- | --- | --- |
| `ricemath:rounding:input` | The divisor is zero, or the mode is not valid. | Use a nonzero divisor. |
| `ricemath:rounding:overflow` | The result does not fit `int64`. | Avoid `intmin('int64') / -1`. |

**Example:**

```matlab
ricemath.rounding.divide_rounded(-7, 2, 0)   % -4
```

**Method:** The C library divides with whole numbers only. It uses no float.

### `version`

**In plain words:** Give the version of the library.

**Call:** `text = ricemath.rounding.version()`

**Inputs:** None.

**Result:** Text such as `0.1.0`.

**Errors:** None.

**Example:**

```matlab
ricemath.rounding.version()   % 0.1.0
```

**Method:** The C library returns its version text.

## Errors

With one output, an error is thrown. The identifier is `ricemath:rounding:` and a kind:
`input`, `length`, `overflow`, `null` or `internal`. The message holds the detail text of the C library.

With two outputs, a C error does not throw. The result is `[]` and the second output is a
struct with the fields `status` (the C status code), `kind_name`, `message`, `argument` and `reason`.
On success the second output is `[]`. An error that has no C status, such as text for `x`, still throws.

## Number types

A `double` input uses the C `double` export. A `single` input uses the `_f32` export, and the result is `single`.
Any other real class is converted to `double`. `divide_rounded` converts its numbers to `int64`.

## Accuracy

Every number comes from the C library, which has the same bits as the Rust core.
A test replays every fixture row and compares the bits, the status codes and the detail fields.
A `%.12g` print can hide a difference in the last bits. The tests compare the bits.

## Bits

To see the bits of a result, use `typecast(r, 'uint64')`. For 2.675 rounded to 2 places with
mode 1 and reading 0, the result is 2.67 and its bits are `4613194724302557020`.

## Example

The script `matlab/examples/example.m` is checked by a test. The test runs it and compares the output with the block that follows.
Run it from the root of the clone, after the build:
`addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/examples'); example`.

```matlab
% EXAMPLE Typical calls of ricemath.rounding and one error in the two-output form.
%
%   Run from the root of the clone, after the MEX file is built:
%   addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/examples'); example
%
%   Copyright (c) 2026 Kevin J. Rice
HALF_EVEN = 0;
HALF_UP = 1;
EXACT = 0;
SHORTEST = 1;

r = ricemath.rounding.round_decimals(2.675, 2, HALF_UP, EXACT);
fprintf('round_decimals exact: %.12g\n', r);
r = ricemath.rounding.round_decimals(2.675, 2, HALF_UP, SHORTEST);
fprintf('round_decimals shortest: %.12g\n', r);
r = ricemath.rounding.round_significant(0.0125, 2, HALF_EVEN, SHORTEST);
fprintf('round_significant: %.12g\n', r);
fprintf('write_fixed: %s\n', ricemath.rounding.write_fixed(1.5, 2, HALF_EVEN, EXACT));
fprintf('divide_rounded: %d\n', ricemath.rounding.divide_rounded(7, 2, HALF_EVEN));

[r, err] = ricemath.rounding.round_decimals(2.5, 2, 9, EXACT);
if ~isempty(err)
    fprintf('error: %s status %d\n', err.kind_name, err.status);
end
```

<!-- expected output of matlab/examples/example.m -->
```text
round_decimals exact: 2.67
round_decimals shortest: 2.68
round_significant: 0.012
write_fixed: 1.50
divide_rounded: 4
error: input status 1
```

The last line is the error case. Mode 9 does not exist.

## Release notes

The package version follows `Cargo.toml`.

## Help

Open an issue in the repository. Read [the C API guide](c-api.md) for the C status codes.

## Technical notes

The functions call one MEX gateway, `ricemath_rounding_mex`, which calls the C library.
`tools/matlab/gen_mex.py` writes `matlab/generated/`. Do not edit those files by hand.

### Lint and tests

The gate runs these steps:

- `miss_hit` (`mh_style`, `mh_lint`, `mh_metric --ci`) on `matlab/`.
- The C lint of the gateway `matlab/src/mex_core.c` with `gcc`, `clang-tidy` and `cppcheck`.
- The generated check: `python3 -I tools/matlab/gen_mex.py --check`.
- The Octave tests of every `matlab/tests/test_*.m` file, which include the fixture replay.

Write a lint exception only as `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or
`% mh:ignore_style -- <reason>`.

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
