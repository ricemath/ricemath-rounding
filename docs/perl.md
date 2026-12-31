# Perl library

**Languages:** [Rust](https://github.com/ricemath/ricemath-rounding/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-rounding/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-rounding/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-rounding/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-rounding/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-rounding/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-rounding/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-rounding/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-rounding/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-rounding/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-rounding/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-rounding/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-rounding/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-rounding/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-rounding/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-rounding/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-rounding/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-rounding/blob/main/vb/README.md)









The Perl module `Math::RiceMath::Rounding` rounds a number with a rule that you choose.
It calls the C library of this project, so a Perl result has the same bits as the Rust result.
It rounds to decimal places, to significant figures, and to a multiple of a step.
It writes fixed text and scientific text.
It divides whole numbers and rounds the quotient.
For the words that this page uses, see [the function guide](pages/functions.md).

## Install

Install the module:

```sh
cpanm Math::RiceMath::Rounding
```

If the registry does not have this version, build it from the source: Run these commands from the repository root.

1. Install Perl 5.20 or newer and the module `FFI::Platypus` 2.00 or newer.
2. Build the C library: `cargo build --release -p ricemath-rounding-capi`.
3. Put `perl/lib` in the module path: `perl -Iperl/lib your_script.pl`.

The module looks for the C library in `RICEMATH_ROUNDING_LIB`.
If this variable is not set, it uses `target/release/libricemath_rounding_capi.so`
(`.dylib` on macOS).

## Quick start

This script is checked by a test. The test runs it and compares the output with the block that follows.
Run it from the root of the clone: `perl -Iperl/lib perl/examples/example.pl`.

```perl
package main;

use strict;
use warnings;
use Scalar::Util qw(blessed);
use Math::RiceMath::Rounding
    qw(round_decimals round_significant write_fixed write_scientific divide_rounded);

my ( $HALF_EVEN, $HALF_UP, $EXACT, $SHORTEST ) = ( 0, 1, 0, 1 );

print 'round_decimals exact: ',    round_decimals( 2.675, 2, $HALF_UP, $EXACT ),          "\n";
print 'round_decimals shortest: ', round_decimals( 2.675, 2, $HALF_UP, $SHORTEST ),       "\n";
print 'round_significant: ',       round_significant( 0.0125, 2, $HALF_EVEN, $SHORTEST ), "\n";
print 'write_fixed: ',             write_fixed( 1.5, 2, $HALF_EVEN, $EXACT ),             "\n";
print 'write_scientific: ',        write_scientific( 9.99, 1, $HALF_UP, $SHORTEST ),      "\n";
print 'divide_rounded: ',          divide_rounded( 7, 2, $HALF_EVEN ),                    "\n";

my $worked = eval { round_decimals( 2.5, 2, 9, $EXACT ); 1 };
if ( !$worked ) {
    my $error = $@;
    if ( blessed $error && $error->isa('Math::RiceMath::Rounding::Error') ) {
        print 'error: ', $error->kind_name, ' status ', $error->status, "\n";
    }
}

1;
```

<!-- expected output of perl/examples/example.pl -->
```text
round_decimals exact: 2.67
round_decimals shortest: 2.68
round_significant: 0.012
write_fixed: 1.50
write_scientific: 1.0e1
divide_rounded: 4
error: InvalidInput status 1
```

The last line is the error case. Mode 9 does not exist, so the call throws.

## Functions

Each function except `divide_rounded` has a twin with the suffix `_f32`.
The twin has the same arguments, but it uses the C `float` type.
The mode is a number from 0 to 6:

| Mode | Rule |
| --- | --- |
| 0 | Nearest; ties go to the even result. |
| 1 | Nearest; ties go away from zero. |
| 2 | Nearest; ties go toward zero. |
| 3 | Away from zero. |
| 4 | Toward zero. |
| 5 | Toward positive infinity. |
| 6 | Toward negative infinity. |

The reading is 0 (the exact binary value) or 1 (the shortest decimal text).

| Name | Result |
| --- | --- |
| [`round_decimals`](#round_decimals) | a number |
| [`round_significant`](#round_significant) | a number |
| [`round_to_multiple`](#round_to_multiple) | a number |
| [`divide_rounded`](#divide_rounded) | a whole number |
| [`write_fixed`](#write_fixed) | text |
| [`write_scientific`](#write_scientific) | text |

### `round_decimals`

**In plain words:** Rounds a number to a count of decimal places.
A negative count rounds to tens, hundreds and so on.

**Call:** `round_decimals($x, $decimals, $mode, $reading)` and `round_decimals_f32(...)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | same as result | the value to round | finite |
| `decimals` | integer | places | digits after the point | -1100 to 1100 |
| `mode` | integer | none | the rounding rule | 0 to 6 |
| `reading` | integer | none | how to read `x` | 0 or 1 |

**Result:** The rounded number. A zero result keeps the sign of `x`.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `InvalidInput` | `x` is not finite, or `decimals`, `mode` or `reading` is out of range | use a value in the limits |
| `Overflow` | the result is not finite | use a smaller value |

**Example:**

```perl
use Math::RiceMath::Rounding qw(round_decimals);
print round_decimals( 2.675, 2, 1, 0 ), "\n";
```

```text
2.67
```

**Method:** The function writes the decimal digits of `x`, cuts them at the place, lets the mode decide, and converts back.

### `round_significant`

**In plain words:** Rounds a number to a count of significant figures.

**Call:** `round_significant($x, $figures, $mode, $reading)` and `round_significant_f32(...)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | same as result | the value to round | finite |
| `figures` | integer | digits | digits to keep | 1 or more |
| `mode` | integer | none | the rounding rule | 0 to 6 |
| `reading` | integer | none | how to read `x` | 0 or 1 |

**Result:** The rounded number.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `InvalidInput` | `x` is not finite, `figures` is 0, or `mode` or `reading` is out of range | use a value in the limits |
| `Overflow` | the result is not finite | use a smaller value |

**Example:**

```perl
use Math::RiceMath::Rounding qw(round_significant);
print round_significant( 0.0125, 2, 0, 1 ), "\n";
```

```text
0.012
```

**Method:** The function finds the first nonzero digit, cuts after `figures` digits, and lets the mode decide.

### `round_to_multiple`

**In plain words:** Rounds a number to the nearest multiple of a step, such as 0.25.

**Call:** `round_to_multiple($x, $step, $mode, $reading)` and `round_to_multiple_f32(...)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | same as result | the value to round | finite |
| `step` | number | same as `x` | the size of the step | finite, greater than 0 |
| `mode` | integer | none | the rounding rule | 0 to 6 |
| `reading` | integer | none | how to read `x` and `step` | 0 or 1 |

**Result:** The multiple of `step` that is nearest by the mode.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `InvalidInput` | `x` or `step` is not finite, `step` is 0 or less, or `mode` or `reading` is out of range | use a value in the limits |
| `Overflow` | the result is too large for the type | use a smaller value |

**Example:**

```perl
use Math::RiceMath::Rounding qw(round_to_multiple);
print round_to_multiple( 1.1, 0.25, 0, 1 ), "\n";
```

```text
1
```

**Method:** The function divides the digits of `x` by the digits of `step` with integer arithmetic. The mode decides on the exact remainder.

### `divide_rounded`

**In plain words:** Divides one whole number by another and rounds the quotient.

**Call:** `divide_rounded($a, $b, $mode)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | integer | none | the dividend | 64-bit signed |
| `b` | integer | none | the divisor | 64-bit signed, not 0 |
| `mode` | integer | none | the rounding rule | 0 to 6 |

**Result:** The rounded quotient as a whole number.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `InvalidInput` | `b` is 0, or `mode` is out of range | use a divisor that is not 0 |
| `Overflow` | `a` is the smallest 64-bit integer and `b` is -1 | use another value |

**Example:**

```perl
use Math::RiceMath::Rounding qw(divide_rounded);
print divide_rounded( 7, 2, 0 ), "\n";
```

```text
4
```

**Method:** The function takes the integer quotient and the exact remainder. The mode decides whether to add one.

### `write_fixed`

**In plain words:** Writes a number as fixed text with a count of places, such as `1.50`.

**Call:** `write_fixed($x, $decimals, $mode, $reading)` and `write_fixed_f32(...)`.
An optional last argument is a scalar reference. It also receives the text.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | none | the value to write | finite |
| `decimals` | integer | places | digits after the point | 0 to 1100 |
| `mode` | integer | none | the rounding rule | 0 to 6 |
| `reading` | integer | none | how to read `x` | 0 or 1 |

**Result:** The text. Trailing zeros stay.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `InvalidInput` | `x` is not finite, or an argument is out of range | use a value in the limits |
| `Overflow` | the digits do not fit the internal buffer | use fewer places |

**Example:**

```perl
use Math::RiceMath::Rounding qw(write_fixed);
print write_fixed( 1.5, 2, 0, 0 ), "\n";
```

```text
1.50
```

**Method:** The function writes the digits of `x` and rounds once at the place. It never rounds a float and prints it.

### `write_scientific`

**In plain words:** Writes a number in scientific notation, such as `1.23e3`.

**Call:** `write_scientific($x, $decimals, $mode, $reading)` and `write_scientific_f32(...)`.
An optional last argument is a scalar reference. It also receives the text.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | none | the value to write | finite |
| `decimals` | integer | places | digits after the first digit | 0 to 1100 |
| `mode` | integer | none | the rounding rule | 0 to 6 |
| `reading` | integer | none | how to read `x` | 0 or 1 |

**Result:** The text, with no plus sign and no leading zeros in the exponent.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `InvalidInput` | `x` is not finite, or an argument is out of range | use a value in the limits |
| `Overflow` | the digits do not fit the internal buffer | use fewer places |

**Example:**

```perl
use Math::RiceMath::Rounding qw(write_scientific);
print write_scientific( 9.99, 1, 1, 1 ), "\n";
```

```text
1.0e1
```

**Method:** The function finds the first nonzero digit, rounds once at the place, and writes the digit, the fraction and the exponent.

## Errors

A C status that is not 0 throws an object. Its class is a subclass of `Math::RiceMath::Rounding::Error`.
Use `eval` and `->isa` to catch it, as in the quick start.

| Class (after `Math::RiceMath::Rounding::Error::`) | Meaning |
| --- | --- |
| `InvalidInput` | an argument is not valid |
| `Length` | the text buffer is too short |
| `Overflow` | the result does not fit |
| `NullPointer` | a pointer is null |
| `Internal` | an internal error |
| `LibraryNotFound` | the C library is not found |

The methods `status`, `kind`, `kind_name`, `field` and `reason` read the fields.
A call with the wrong count of arguments stops with a `croak` message.

## Number types

A Perl number is a C `double`. The `_f32` functions pass a C `float`.
`divide_rounded` takes 64-bit signed integers.

## Accuracy

The module calls the C library, which is the Rust library.
The tests replay every fixture row and compare the bits, the status and the detail.

## Release notes

The version is 0.1.0.

## Help

Open an issue in the repository. Give the call, the result, and the result that you expected.

## Technical notes

- Why this route: `FFI::Platypus` is the only runtime dependency, and the C library has one code path for all languages.
- The gate runs `perl -c`, `podchecker`, `perlcritic` at severity 3, `perltidy` and `prove` over `perl/t/`.
- A lint exception is written `## no critic (Policy::Name) -- reason`.
- `perl/t/20-docs.t` runs the example and compares its output with the block above.
  `perl/t/21-dist.t` runs `perl Makefile.PL`, `make distcheck` and `make dist` in a copy outside the tree.
- The C interface is in [c-api.md](c-api.md).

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
