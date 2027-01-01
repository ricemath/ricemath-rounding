# C API

**Languages:** [Rust](https://github.com/ricemath/ricemath-rounding/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-rounding/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-rounding/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-rounding/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-rounding/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-rounding/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-rounding/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-rounding/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-rounding/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-rounding/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-rounding/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-rounding/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-rounding/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-rounding/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-rounding/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-rounding/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-rounding/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-rounding/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-rounding/blob/main/blood/README.md)










The C library uses the same rounding rules as the Rust library.
It does not allocate. It has no shared mutable state or thread-local state.
Each thread supplies its own output regions.

## Build and link

Run from the repository root:

```sh
cargo build --offline --locked --release -p ricemath-rounding-capi
cc -std=c99 -I capi/include example.c target/release/libricemath_rounding_capi.a -ldl -lpthread -lm -o example
./example
```

These link flags apply to Linux. Other targets can need other system libraries.
The build also makes a shared library and an rlib.
For shared linking, use `-L target/release -lricemath_rounding_capi`.
The shared library names itself, not its build folder: on Linux its SONAME is `libricemath_rounding_capi.so`, and on macOS its install name is `@rpath/libricemath_rounding_capi.dylib`. Link with an rpath, or put the library in a standard folder, so that the program finds it after installation.
Use `capi/include/ricemath_rounding.h` for C99 or C++11.
Run `python3 tools/gen_capi.py` after a change to the exports.

## Prebuilt archives

Each release has archives of the C library. You do not need a Rust toolchain.
Each archive has the shared library, the static library, the header and the licences.

Platforms:

- `x86_64-unknown-linux-gnu` (`.tar.gz`)
- `aarch64-unknown-linux-gnu` (`.tar.gz`)
- `x86_64-apple-darwin` (`.tar.gz`)
- `aarch64-apple-darwin` (`.tar.gz`)
- `x86_64-pc-windows-msvc` (`.zip`)
- `aarch64-pc-windows-msvc` (`.zip`)

Each platform also has a normal archive, built for the baseline processor. Use the normal archive
unless you know your processor level. Linux and Windows on x86-64 have two more archives, with
`-x86-64-v3` or `-x86-64-v4` at the end of the name. All of them give the same result bits: the
build turns off fused multiply-add, and the release replays the fixtures before it packs an archive.
When the build machine has no v4 processor, the archive is built but not run. The release text says so.

| Archive | Processor | Advice |
| --- | --- | --- |
| normal archive (no level in the name) | any x86-64, ARM | recommended |
| `...-x86-64-v3` | AVX2, BMI2 and FMA | optional |
| `...-x86-64-v4` | AVX-512 (F, BW, DQ, VL) | optional |

To see the level on Linux, look for `avx2` (v3) or `avx512f` (v4) in `/proc/cpuinfo`:

```sh
grep -o -w -e avx2 -e avx512f /proc/cpuinfo | sort -u
```

On Windows, use a tool that lists processor features, for example `coreinfo`.

Download and link on Linux (replace `VERSION` and `TARGET`):

```sh
tar -xzf ricemath-rounding-capi-VERSION-TARGET.tar.gz
cc -std=c99 -I ricemath-rounding-capi-VERSION-TARGET/include example.c \
  -L ricemath-rounding-capi-VERSION-TARGET/lib -lricemath_rounding_capi -lm -o example
```

The `lib` folder also has the static library. On Windows, link the import library
`ricemath_rounding_capi.dll.lib` and put the DLL on `PATH`.

Check the archives with the file `SHA256SUMS` from the same release.
Put it in the folder with the archives and run:

```sh
sha256sum -c SHA256SUMS
```

Each line must say `OK`. Do not use an archive that fails the check.

## Types and rules

Each function returns `int32_t`. All float functions have two exports.
The plain name uses `double` (Rust `f64`). The `_f32` name uses `float` (Rust `f32`).
The sealed Rust `Float` parameter thus has both supported forms.
The generic Rust writer uses a caller byte buffer in C.
Integer division uses `int64_t` for both inputs and the result.
No public Rust function has a 128-bit integer argument or result.
No 128-bit C type is needed.

`mode` and `reading` use `int32_t`. Other values cause an input error.

| mode | Rule |
|---|---|
| 0 | Nearest; ties go to the even result. |
| 1 | Nearest; ties go away from zero. |
| 2 | Nearest; ties go toward zero. |
| 3 | Away from zero. |
| 4 | Toward zero. |
| 5 | Toward positive infinity. |
| 6 | Toward negative infinity. |

`reading = 0` uses the exact binary value.
`reading = 1` uses its shortest decimal text.
For example, `2.675` with mode 1 and two places gives `2.67` with reading 0.
It gives `2.68` with reading 1.
All float inputs must be finite. A zero result keeps the input sign.

## Number types

Each function has the plain form with `double`. The list `docs/number-forms.tsv` says which other forms a function has.

- `_f32` takes and gives `float`.
- `_ratio` takes the struct `rm_ratio { int64_t num; int64_t den; }` for each real input. An exact result is an `rm_ratio` in lowest terms. A result that does not fit in 64 bits is an overflow error (status 3). A denominator of 0 is an input error (status 1).
- `_i64` takes `int64_t` for each real input and gives what `_ratio` gives. It is necessary because C changes an `int64_t` to `double` with no message, also above 2^53. An integer that `double` cannot hold, such as 2^53 + 1, is an input error. An `int32_t` goes into `_i64` with no loss.

```c
float f;
rm_ratio r;
rm_rounding_round_to_multiple_f32(7.5F, 0.5F, 6, 0, &f, NULL);                 /* f = 7.5 */
rm_rounding_round_to_multiple_ratio((rm_ratio){15, 2}, (rm_ratio){1, 2}, 6, 0, &r, NULL); /* r = 15/2 */
rm_rounding_round_to_multiple_i64(7, 2, 6, 0, &r, NULL);                       /* r = 6/1 */
```

Functions with no such form: `divide_rounded` already takes `int64_t` and has no real number. `round_decimals`, `round_significant`, `write_fixed` and `write_scientific` have `_f32` only. Their `_ratio` and `_i64` forms are not written yet in the library, so the C library has none.
The generator `tools/gen_capi_forms.py` writes the `_ratio` and `_i64` functions in `capi/src/forms.rs`. It reads the list.
An integer ratio that `double` cannot hold without rounding is an input error, as with `_i64`.

## Functions

Each name below has the prefix `rm_rounding_`.
Each float row also lists its `float` export.
The generated header gives each complete signature.

| Exports | Inputs and units | Result |
|---|---|---|
| `round_decimals`, `round_decimals_f32` | `x`; `int32_t decimals` from -1100 to 1100; mode; reading | `x` rounded to decimal places. Negative places select tens, hundreds, and so on. `out` has the same units as `x`. |
| `round_significant`, `round_significant_f32` | `x`; positive `uint32_t figures`; mode; reading | `x` rounded to this number of significant digits. `out` has the same units as `x`. |
| `round_to_multiple`, `round_to_multiple_f32` | `x`; finite positive `step` in the same units; mode; reading | `x` rounded to a multiple of `step`, in the same units. |
| `divide_rounded` | `int64_t a`; nonzero `int64_t b`; mode | The quotient rounded to an integer. The decision uses the exact remainder. |
| `write_fixed`, `write_fixed_f32` | `x`; `uint32_t decimals` from 0 to 1100; mode; reading | Fixed ASCII text, with this many places after the point. Trailing zeros stay. |
| `write_scientific`, `write_scientific_f32` | `x`; `uint32_t decimals` from 0 to 1100; mode; reading | Scientific ASCII text, with this many places after the point of the mantissa. The exponent follows `e`. |

Scalar exports take a result pointer `out` after the inputs.
Text exports take `uint8_t *out`, `size_t capacity`, and `size_t *needed`.
Sizes count bytes. Text has no final zero byte.
On success, `needed` gives the exact text size. Bytes after that size stay unchanged.
For a size query, pass null `out` and zero `capacity`.
A valid size query succeeds and sets `needed` without writing text.
Then call again with a buffer at least that large.
A nonnull buffer with zero capacity is a short buffer.

The last argument is `rm_rounding_detail *info` in all functions.
It can be null. Otherwise, it receives the status kind, argument name and reason.
On success, all its fields are zero.
Its text arrays contain UTF-8 with a final zero byte.
For overflow, the argument field names the Rust function.

## Errors and pointer contract

| Status | Kind | Cause |
|---|---|---|
| 0 | Success | The output is ready, or the size query is complete. |
| 1 | Invalid input | Invalid mode, reading, float, precision, step or divisor. |
| 2 | Length | The caller text buffer is too short. Query the size first. |
| 3 | Overflow | The rounded result does not fit. Integer division overflows for `INT64_MIN / -1`. |
| 4 | Null pointer | A required pointer is null. |
| 5 | Internal | A Rust writer error or an unknown Rust error kind. |

On error, the result buffer, scalar result and `needed` stay unchanged.
Only `info` changes. The function checks output null pointers before input errors.
Mode and reading checks come before the Rust input checks.

Every nonnull output pointer must be aligned and writable for its type and size.
All output regions must be disjoint. They must stay live for the whole call.
The caller must not access an output region from another thread during a call.
A buffer's capacity must describe its actual writable size.
The library detects null pointers. It cannot validate other pointer faults.
The C boundary uses checked operations and fixed storage. It has no panic path.

## Fixture results file

A Rust program prints the result of the Rust core for each row of `tests/fixtures/values.tsv`.
Other languages replay the fixtures and compare their result bits with this file.
Run it from the repository root:

```sh
cargo run --offline --locked --quiet -p ricemath-rounding-wasm --example fixture_results
```

Fields are separated by tabs. Each fixture row gives one line with eight fields:
`R`, type, function number, `name:case`, arguments, results, status, detail.

- Type is `f64`, `f32`, or `text` for a function with text or integers only.
- Function number is the position of the function name in the sorted list of function names of the fixture file, from 0.
- `name:case` is the function name, then the line number of the fixture row.
- Arguments and results are lists separated by commas. An empty list is `-`.
- A float is its bits as 16 (f64) or 8 (f32) hexadecimal digits.
- An integer is `i` and its decimal digits.
- A text is `t` and its UTF-8 bytes as hexadecimal digits.
- A complex number is two floats. A slice is `n`, its length, then its elements.
- Status is the C status number. 0 is success.
- Detail is the name that the C detail reports for the error, or `-`.

The last line is `END <number of R lines>`.
The program ends with a failure status when a result differs from its fixture value.

## Complete example

Save this code as `example.c`.

```c
#include "ricemath_rounding.h"
#include <stdio.h>

int main(void) {
    uint8_t text[32] = {0};
    size_t needed = 0;
    rm_rounding_detail detail = {0};
    int32_t status = rm_rounding_write_fixed(2.675, 2U, 1, 1,
        text, sizeof text, &needed, &detail);
    if (status != 0) {
        return 1;
    }
    if (fwrite(text, 1U, needed, stdout) != needed) {
        return 1;
    }
    return putchar('\n') == EOF ? 1 : 0;
}
```

Expected output:

```text
2.68
```

## Release notes

Version 0.1.0 adds eleven C functions, the header `ricemath_rounding.h` and archives for six platforms.

## Technical notes

The gate rejects a header that differs from the generator output.

The gate builds the complete example block exactly as shown and checks its output.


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

## Measured forms

`round_decimals_u`: not exported, the C form comes with its own task.
`round_significant_u`: not exported, the C form comes with its own task.
`round_to_multiple_u`: not exported, the C form comes with its own task.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-rounding/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-rounding/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
