# ricemath-rounding for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-rounding/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-rounding/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-rounding/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-rounding/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-rounding/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-rounding/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-rounding/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-rounding/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-rounding/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-rounding/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-rounding/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-rounding/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-rounding/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-rounding/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-rounding/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-rounding/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-rounding/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-rounding/blob/main/vb/README.md)









This library rounds a decimal number in the way you choose, and it tells you the rule.
It works on 32-bit and 64-bit floats and on signed 64-bit whole numbers.
A COBOL program calls the C library with `CALL`. You need GnuCOBOL 3 or later.

## Install and test

Use a source checkout. You need Rust with Cargo and `cobc` (GnuCOBOL 3 or later).
From the root of the checkout, run these Linux commands:

```sh
cargo build --offline --locked --release --manifest-path capi/Cargo.toml
mkdir -p target/cobol
cobc -x -free -I cobol/copy -fstatic-call cobol/tests/replay.cob cobol/tests/helper.c cobol/src/rmcobol.c -L target/release -lricemath_rounding_capi -Q "-Wl,-rpath,$PWD/target/release" -o target/cobol/replay
target/cobol/replay tests/fixtures/values.tsv
```

In your own program:

1. Put `COPY RMCONST.` and `COPY RMDETAIL.` in `WORKING-STORAGE SECTION`.
2. Compile with `-I cobol/copy` (or the path to the `cobol/copy` folder).
3. Link the C library with `-L target/release -lricemath_rounding_capi`.
4. Use `-fstatic-call` so that `CALL "rm_rounding_..."` is a direct C call.
5. To call a float32 function, also compile `cobol/src/rmcobol.c`.

The installed program needs the C shared library at the path you give. Other systems can need other linker flags. See the [C guide](../docs/c-api.md).

## Complete example

Save this code as `example.cob`. Compile it as shown above, without the test files.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXAMPLE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMCONST.
       COPY RMDETAIL.
       01  PRICE            COMP-2 VALUE 2.675.
       01  PLACES           BINARY-LONG UNSIGNED VALUE 2.
       01  BAD-MODE         BINARY-LONG SIGNED VALUE 99.
       01  GOOD-MODE        BINARY-LONG SIGNED VALUE RM-HALF-UP.
       01  READING          BINARY-LONG SIGNED VALUE RM-SHORTEST.
       01  STATUS-CODE      BINARY-LONG SIGNED.
       01  TEXT-OUT         PIC X(32).
       01  CAPACITY         BINARY-C-LONG UNSIGNED VALUE 32.
       01  NEEDED           BINARY-C-LONG UNSIGNED VALUE 0.
       01  REASON-TEXT      PIC X(80).
       PROCEDURE DIVISION.
           CALL "rm_rounding_write_fixed" USING
               BY VALUE PRICE BY VALUE PLACES BY VALUE GOOD-MODE
               BY VALUE READING BY REFERENCE TEXT-OUT
               BY VALUE CAPACITY BY REFERENCE NEEDED
               BY REFERENCE RM-DETAIL
               RETURNING STATUS-CODE
           IF STATUS-CODE = RM-SUCCESS
               DISPLAY TEXT-OUT (1:NEEDED)
           END-IF
           CALL "rm_rounding_write_fixed" USING
               BY VALUE PRICE BY VALUE PLACES BY VALUE BAD-MODE
               BY VALUE READING BY REFERENCE TEXT-OUT
               BY VALUE CAPACITY BY REFERENCE NEEDED
               BY REFERENCE RM-DETAIL
               RETURNING STATUS-CODE
           IF STATUS-CODE NOT = RM-SUCCESS
               UNSTRING RM-DETAIL-REASON DELIMITED BY X"00"
                   INTO REASON-TEXT
               DISPLAY "Error status: " STATUS-CODE
               DISPLAY FUNCTION TRIM(REASON-TEXT)
           END-IF
           STOP RUN.
```

Output:

```text
2.68
Error status: +0000000001
must be from 0 to 6
```

## Types and rules

All functions keep their C names, with the prefix `rm_rounding_`. Write the name in lower case, in quotes.
Each returns a status. Use `RETURNING` to get it. The result is in the output item.
Always check the status before you use the result.
Each float function has an `_f32` form for a 32-bit float. See the next part.
All float inputs must be finite. `RM-DETAIL` is supplied on every call.

How to pass each C type:

| C type | COBOL item | Pass |
|---|---|---|
| `double` | `COMP-2` | `BY VALUE` (input), `BY REFERENCE` (output) |
| `float` | `COMP-1` | `BY REFERENCE`, with the shim `rm_cobol_..._f32` |
| `int32_t` | `BINARY-LONG SIGNED` | `BY VALUE` |
| `uint32_t` | `BINARY-LONG UNSIGNED` | `BY VALUE` |
| `int64_t` | `BINARY-DOUBLE SIGNED` | `BY VALUE` (input), `BY REFERENCE` (output) |
| `size_t` | `BINARY-C-LONG UNSIGNED` | `BY VALUE` (capacity), `BY REFERENCE` (needed) |
| `uint8_t *` text | `PIC X(n)` | `BY REFERENCE` |
| `rm_rounding_detail *` | `RM-DETAIL` | `BY REFERENCE` |

Write a literal for a `double` in a `COMP-2` item. A bare literal `BY VALUE` is an integer.

Modes are `RM-HALF-EVEN`, `RM-HALF-UP`, `RM-HALF-DOWN`, `RM-UP`, `RM-DOWN`,
`RM-CEILING` and `RM-FLOOR`. Their values are 0 through 6.
The half modes choose the nearest result.
At a tie, they choose even, away from zero or toward zero, respectively.
`RM-UP` rounds away from zero. `RM-DOWN` rounds toward zero.
`RM-CEILING` rounds toward positive infinity. `RM-FLOOR` rounds toward negative infinity.
Use `RM-EXACT` (0) for the exact binary value.
Use `RM-SHORTEST` (1) for the shortest decimal text that gives the same float.

A count has no physical unit. Float results keep the units of `x`.

## Functions that need a shim, and callbacks

No function of the header takes a C callback, so no `PROCEDURE-POINTER` is needed.
GnuCOBOL passes a `COMP-1` item `BY VALUE` as a C `double`.
So these five functions cannot be called with `CALL` on the C name:
`rm_rounding_round_decimals_f32`, `rm_rounding_round_significant_f32`,
`rm_rounding_round_to_multiple_f32`, `rm_rounding_write_fixed_f32` and
`rm_rounding_write_scientific_f32`.
Call `rm_cobol_round_decimals_f32`, `rm_cobol_round_significant_f32`,
`rm_cobol_round_to_multiple_f32`, `rm_cobol_write_fixed_f32` and
`rm_cobol_write_scientific_f32` instead.
They are in `cobol/src/rmcobol.c`. They take each float `BY REFERENCE` and have the same other arguments.
The other six functions are called on their C names.

## Functions

The names below omit the prefix `rm_rounding_`.

### `round_decimals(x, decimals, mode, reading, out, detail)`

Rounds a number to a chosen count of decimal places. Use it for a price, a measurement or any value that must have a fixed number of digits after the point. A negative count rounds to tens, hundreds and so on.

`decimals` is from -1100 to 1100. `out` is the float nearest to the exact decimal result.
Zero keeps the sign of `x`.

### `round_significant(x, figures, mode, reading, out, detail)`

Rounds a number to a chosen count of significant figures. Use it when a result must keep only the digits that mean something, such as 3 figures of a lab value.

`figures` is an unsigned count from 1 to 4294967295. Leading zeros do not count.
`out` is the float nearest to the decimal result. Zero keeps its sign.
A count larger than the digits of `x` leaves `x` unchanged.

### `round_to_multiple(x, step, mode, reading, out, detail)`

Rounds a number to the nearest multiple of a step. Use it to snap a value to 0.25, 0.05 or any other step greater than zero.

`step` is finite and greater than zero, in the same units and float type as `x`.
`out` is the float nearest to the exact multiple. Zero keeps the sign of `x`.

### `divide_rounded(a, b, mode, out, detail)`

Divides one whole number by another and rounds the quotient to a whole number with a mode. Use it when you must split a count without a float, for example an average of integer counts.

`b` must not be zero. `out` is the rounded signed 64-bit quotient.
The decision uses the exact remainder. The result has the units of `a / b`.

### `write_fixed(x, decimals, mode, reading, out, capacity, needed, detail)`

Writes a number as fixed decimal text with a chosen count of places, such as `1.50`. Use it to show a number to a person or to a file.

`decimals` is from 0 to 1100. Trailing zeros and the sign stay in the text.
With zero places there is no point. Text has no unit label.

### `write_scientific(x, decimals, mode, reading, out, capacity, needed, detail)`

Writes a number in scientific notation with a chosen count of places after the first digit, such as `1.23e3`. Use it for very large or very small values.

`decimals` is from 0 to 1100, counted after the first digit.
Trailing zeros and the sign stay. The exponent has no plus sign or leading zeros.

For both writers, pass a `PIC X(n)` item as `out` and its size as `capacity`.
For a size query, pass a null pointer `BY VALUE` as `out` and 0 as `capacity`.
On success, `needed` is the exact text size. There is no final zero byte.
Bytes after `needed` stay unchanged. Use `item (1:needed)` as the text.

## Errors

The library never stops the process. It returns a status and a detail.
On an error, the output item and `needed` stay unchanged. Only `RM-DETAIL` changes.

| Status | Constant | Meaning |
|---|---|---|
| 0 | `RM-SUCCESS` | The result or size query is ready. |
| 1 | `RM-INPUT-ERROR` | Bad mode, reading, float, count, step or divisor. |
| 2 | `RM-LENGTH-ERROR` | The text buffer is too short. |
| 3 | `RM-OVERFLOW` | The result does not fit its type. |
| 4 | `RM-NULL-POINTER` | A required output pointer is null. |
| 5 | `RM-INTERNAL-ERROR` | An internal writer error. |

Read `RM-DETAIL-KIND`, `RM-DETAIL-ARGUMENT` and `RM-DETAIL-REASON`.
The text fields end with a zero byte (`X"00"`). Read only the bytes before it.
On success all detail fields are zero.
The example shows how to read the reason and continue after an error.

## Release notes

Version 0.1.0 adds all eleven C exports for GnuCOBOL.
It has copybooks for the constants and the detail record, and a shim for the five float32 functions.
It includes both float sizes, text size queries and exact 64-bit integer division.

[Source folder](https://github.com/ricemath/ricemath-rounding/tree/main/cobol).

## Technical notes

The gate compiles the example block exactly as shown and checks its output.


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
