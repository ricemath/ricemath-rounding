# PHP rounding

**Languages:** [Rust](https://github.com/ricemath/ricemath-rounding/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-rounding/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-rounding/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-rounding/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-rounding/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-rounding/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-rounding/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-rounding/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-rounding/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-rounding/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-rounding/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-rounding/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-rounding/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-rounding/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-rounding/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-rounding/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-rounding/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-rounding/blob/main/vb/README.md)




Round decimal numbers with a rule you choose. Use `float`, `double` or whole `int` numbers.
The package `ricemath/rounding` calls the C library with the PHP FFI extension.
It needs PHP 8.2 or later and `ext-ffi`. It has no other package.
The code runs on PHP 8.2 to 8.5 with `error_reporting(E_ALL)` and gives no message.

## Install

Install the package:

```sh
composer require ricemath/rounding
```

If the registry does not have this version, build it from the source
([PHP source](https://github.com/ricemath/ricemath-rounding/tree/main/php)).
You need Rust and PHP with the `ffi` extension.

1. Copy the `php/` folder of the repository into your project.
2. Build the C library with cargo, from the repository root:

```sh
cargo build --release --offline --locked -p ricemath-rounding-capi
```

3. Use a Composer path repository in the `composer.json` of your project:

```json
{
    "repositories": [{"type": "path", "url": "php"}],
    "require": {"ricemath/rounding": "*@dev"}
}
```

Without Composer, load the classes with `require 'php/src/autoload.php';`.

The shared C library must match your operating system and processor.
On Linux its name is `libricemath_rounding_capi.so`.
On macOS it is `libricemath_rounding_capi.dylib`.
On Windows it is `ricemath_rounding_capi.dll`.

The loader checks these places in order:

1. The file named by the environment variable `RICEMATH_ROUNDING_LIB`.
2. The folder `php/lib/`.
3. The system search path.

If no place works, the call raises `RoundingException`. Its message names each place that the loader tried.

### FFI settings

PHP runs FFI code in the command line without a setting. For a web server, set `ffi.enable`
in `php.ini`. The default value `preload` allows FFI only in a preloaded script:

```ini
ffi.enable=1
```

To keep `ffi.enable=preload`, preload a script that loads the classes
with `opcache.preload=/path/to/php/src/autoload.php` and the three class files.
Check the setting with `php -r 'var_dump(ini_get("ffi.enable"));'`.

## Example

Save this complete program as `example.php` and run it from the repository root:

```php
<?php

declare(strict_types=1);

require 'php/src/autoload.php';

use RiceMath\Rounding\Mode;
use RiceMath\Rounding\Reading;
use RiceMath\Rounding\Rounding;
use RiceMath\Rounding\RoundingException;

echo Rounding::roundDecimals(2.5, 0, Mode::HalfEven, Reading::Exact), "\n";
echo Rounding::writeFixed(2.675, 2, Mode::HalfUp, Reading::Shortest), "\n";
try {
    Rounding::divideRounded(1, 0, Mode::HalfEven);
} catch (RoundingException $error) {
    echo $error->kind->name, ': ', $error->argument, "\n";
}
```

Run it on Linux:

```sh
RICEMATH_ROUNDING_LIB="$PWD/target/release/libricemath_rounding_capi.so" php -d ffi.enable=1 example.php
```

Output:

```text
2
2.68
Input: b
```

## Errors

A rejected input raises `RoundingException`. The process can continue.
Read `$error->kind`, `$error->argument` and `$error->reason`.
They are the fields of the C error detail. The message has all three.
`argument` names the bad argument or the function whose result overflowed.
The example above catches a zero divisor.

`kind` is a case of `ErrorKind`: `Input`, `Length`, `Overflow`, `Null` or `Internal`.
No method returns a numeric C status. Native buffers stay inside the package.
A count outside the range of its C type raises `Input` before the C call.

This library has no call that returns a standard deviation or a note.
The results are plain `float`, `int` and `string` values.

## Modes and readings

`Mode::HalfEven` chooses the nearest result; ties go to even.
`HalfUp` sends ties away from zero. `HalfDown` sends ties toward zero.
`Up` rounds away from zero. `Down` rounds toward zero.
`Ceiling` rounds toward positive infinity. `Floor` rounds toward negative infinity.

`Reading::Exact` uses the exact binary value.
`Reading::Shortest` uses the shortest decimal text that gives the same number.
For 2.675 at two places, `HalfUp` gives 2.67 with `Exact` and 2.68 with `Shortest`.

## Functions

All methods are static on `RiceMath\Rounding\Rounding`. Every method below except `divideRounded`
has a `double` form and an `F32` form for `float` values: they share one line.
All number inputs must be finite. A zero result keeps the sign of `x`.
`mode` is a `Mode`. `reading` is a `Reading`. Digit counts have no units.
The numeric result has the same units as `x`.

| Method | Inputs | Result and rule |
|---|---|---|
| `roundDecimals(x, decimals, mode, reading)` and `roundDecimalsF32(...)` | `x`; `int decimals` from -1100 to 1100 | Rounds a number to a chosen count of decimal places. A negative count rounds to tens, hundreds and so on. Returns the nearest `float` to the decimal result, in the units of `x`. |
| `roundSignificant(x, figures, mode, reading)` and `roundSignificantF32(...)` | `x`; `int figures` from 1 to 4294967295 | Rounds a number to a chosen count of significant figures. A count larger than the digits of `x` leaves `x` unchanged. Returns a `float` in the units of `x`. |
| `roundToMultiple(x, step, mode, reading)` and `roundToMultipleF32(...)` | `x`; finite positive `step` in the units of `x` | Rounds a number to the nearest multiple of a step. Use it to snap a value to 0.25, 0.05 or any other step greater than zero. Returns a `float` in the units of `x`. |
| `divideRounded(a, b, mode)` | `int a`; nonzero `int b` | Divides one whole number by another and rounds the quotient to a whole number with a mode. Returns an `int`. The decision uses the exact remainder. |
| `writeFixed(x, decimals, mode, reading)` and `writeFixedF32(...)` | `x`; `int decimals` from 0 to 1100 | Writes a number as fixed decimal text with a chosen count of places after the point. Returns a `string`. Trailing zeros stay. |
| `writeScientific(x, decimals, mode, reading)` and `writeScientificF32(...)` | `x`; `int decimals` from 0 to 1100 after the first digit | Writes a number in scientific notation, such as `1.23e3`. Returns a `string`. The exponent follows `e`, with no plus sign or leading zeros. |

Invalid inputs raise `Input`. A numeric result that does not fit raises `Overflow`.
Integer division overflows for `PHP_INT_MIN / -1`.
The header has no `bulk` or `batch` call, no slice, callback or struct result function.

## C coverage

Every function of `capi/include/ricemath_rounding.h` is available. There are no unsupported functions.
The file `php/not-in-this-package.tsv` lists any function that the package does not call.


## Batch calls

Unsupported: `rm_rounding_round_decimals_batch`: This binding has a scalar call interface. The batch ABI takes C slice records and caller-owned output. Use the C or Python buffer interface for table calls. There is no `roundDecimalsBatch(...)` call.

Unsupported: `rm_rounding_round_significant_batch`: This binding has a scalar call interface. The batch ABI takes C slice records and caller-owned output. Use the C or Python buffer interface for table calls. There is no `roundSignificantBatch(...)` call.

Unsupported: `rm_rounding_round_to_multiple_batch`: This binding has a scalar call interface. The batch ABI takes C slice records and caller-owned output. Use the C or Python buffer interface for table calls. There is no `roundToMultipleBatch(...)` call.

## Release notes

- First PHP package: all C exports, both float types and all seven modes.
- Includes C error details and ordered native library loading.

[Source and releases](https://github.com/ricemath/ricemath-rounding/tree/main/php)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-rounding/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-rounding/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
