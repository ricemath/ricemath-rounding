# ricemath-rounding for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-rounding/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-rounding/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-rounding/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-rounding/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-rounding/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-rounding/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-rounding/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-rounding/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-rounding/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-rounding/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-rounding/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-rounding/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-rounding/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-rounding/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-rounding/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-rounding/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-rounding/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-rounding/blob/main/vb/README.md)









This library rounds a decimal number in the way you choose, and it tells you the rule.
It works on 32-bit and 64-bit floats and on signed 64-bit whole numbers.
The module uses `iso_c_binding` to call the C library.

## Install and test

Install the package with fpm:

```sh
fpm add ricemath-rounding
```

If the registry does not have this version, build it from the source. You need Rust with Cargo, gfortran and fpm.
From the root of the checkout, run these Linux commands:

```sh
cargo build --offline --locked --release --manifest-path capi/Cargo.toml
cd fortran
fpm build --compiler gfortran --link-flag "-L$PWD/../target/release -Wl,-rpath,$PWD/../target/release"
fpm test --compiler gfortran --link-flag "-L$PWD/../target/release -Wl,-rpath,$PWD/../target/release"
```

For an fpm application in this checkout, add a local dependency:

```toml
[dependencies]
ricemath-rounding = { path = "../fortran" }
```

Change the path to the `fortran/` folder from your application.
Pass the same link flags, with the path to the C library from your application.
The installed application needs the C shared library at that path.
Other systems can need other linker flags. See the [C guide](../docs/c-api.md).

## Complete example

Save this code as `example.f90` in the checkout root.

```fortran
program example
  use, intrinsic :: iso_c_binding
  use ricemath_rounding
  implicit none
  character(kind=c_char), target :: text(32)
  type(rm_rounding_detail) :: info
  integer(c_int32_t) :: status
  integer(c_size_t) :: needed
  integer :: i

  needed = 0
  status = rm_rounding_write_fixed(2.675_c_double, 2_c_int32_t, rm_half_up, &
    rm_shortest, c_loc(text), size(text, kind=c_size_t), needed, info)
  if (status /= rm_success) then
    print '(A,I0)', 'Error status: ', status
    do i = 1, size(info%reason)
      if (info%reason(i) == c_null_char) exit
      write(*, '(A)', advance='no') info%reason(i)
    end do
    print '(A)', ''
  else
    write(*, '(*(A))') text(:int(needed))
  end if
end program
```

Build and run on Linux:

```sh
mkdir -p target/fortran-example
gfortran -J target/fortran-example fortran/src/ricemath_rounding.f90 example.f90 -L target/release -lricemath_rounding_capi -Wl,-rpath,"$PWD/target/release" -o target/fortran-example/example
target/fortran-example/example
```

Output:

```text
2.68
```

## Types and rules

All functions keep their C names, with the prefix `rm_rounding_`.
Each returns an `integer(c_int32_t)` status. The result is in `out`.
Always check the status before you use the result.
Each float function has an `_f32` form for `real(c_float)`.
The plain form uses `real(c_double)`. All float inputs must be finite.
`info` is a `type(rm_rounding_detail)` variable, supplied on every call.

Modes are `rm_half_even`, `rm_half_up`, `rm_half_down`, `rm_up`, `rm_down`,
`rm_ceiling` and `rm_floor`. Their values are 0 through 6.
The half modes choose the nearest result.
At a tie, they choose even, away from zero or toward zero, respectively.
`rm_up` rounds away from zero. `rm_down` rounds toward zero.
`rm_ceiling` rounds toward positive infinity. `rm_floor` rounds toward negative infinity.
Use `rm_exact` (0) for the exact binary value.
Use `rm_shortest` (1) for the shortest decimal text that gives the same float.

Counts, mode and reading use `integer(c_int32_t)`.
C unsigned counts use the same 32 bits in Fortran.
For ordinary calls, use nonnegative counts.
For `figures` above 2147483647, use the matching bit pattern.
For example, `not(0_c_int32_t)` means 4294967295 figures, not a negative count.
`a`, `b` and the division result use `integer(c_int64_t)`.
Text capacity and `needed` use `integer(c_size_t)`. They count bytes.
A count has no physical unit. Float results keep the units of `x`.

## Functions

The names below omit the prefix `rm_rounding_`.
The float forms also have the same arguments with the suffix `_f32`.

### `round_decimals(x, decimals, mode, reading, out, info)`

Rounds a number to a chosen count of decimal places. Use it for a price, a measurement or any value that must have a fixed number of digits after the point. A negative count rounds to tens, hundreds and so on.

`decimals` is from -1100 to 1100. `out` is the float nearest to the exact decimal result.
Zero keeps the sign of `x`.

### `round_significant(x, figures, mode, reading, out, info)`

Rounds a number to a chosen count of significant figures. Use it when a result must keep only the digits that mean something, such as 3 figures of a lab value.

`figures` is an unsigned count from 1 to 4294967295. Leading zeros do not count.
`out` is the float nearest to the decimal result. Zero keeps its sign.
A count larger than the digits of `x` leaves `x` unchanged.

### `round_to_multiple(x, step, mode, reading, out, info)`

Rounds a number to the nearest multiple of a step. Use it to snap a value to 0.25, 0.05 or any other step greater than zero.

`step` is finite and greater than zero, in the same units and float type as `x`.
`out` is the float nearest to the exact multiple. Zero keeps the sign of `x`.

### `divide_rounded(a, b, mode, out, info)`

Divides one whole number by another and rounds the quotient to a whole number with a mode. Use it when you must split a count without a float, for example an average of integer counts.

`b` must not be zero. `out` is the rounded signed 64-bit quotient.
The decision uses the exact remainder. The result has the units of `a / b`.

### `write_fixed(x, decimals, mode, reading, out, capacity, needed, info)`

Writes a number as fixed decimal text with a chosen count of places, such as `1.50`. Use it to show a number to a person or to a file.

`decimals` is from 0 to 1100. Trailing zeros and the sign stay in the text.
With zero places there is no point. Text has no unit label.

### `write_scientific(x, decimals, mode, reading, out, capacity, needed, info)`

Writes a number in scientific notation with a chosen count of places after the first digit, such as `1.23e3`. Use it for very large or very small values.

`decimals` is from 0 to 1100, counted after the first digit.
Trailing zeros and the sign stay. The exponent has no plus sign or leading zeros.

For both writers, supply `c_loc(text)` as `out`.
Declare `text` as a contiguous `character(kind=c_char), target` array.
`capacity` must not exceed its writable byte count.
For a size query, pass `c_null_ptr` and `0_c_size_t`.
On success, `needed` is the exact text size. There is no final zero byte.
Bytes after `needed` stay unchanged.
Keep all outputs separate and live during the call.
Each thread must use its own outputs.

## Errors

The module never stops the process. It returns the C status and detail.
On an error, `out` and `needed` stay unchanged. Only `info` changes.

| Status | Constant | Meaning |
|---|---|---|
| 0 | `rm_success` | The result or size query is ready. |
| 1 | `rm_input_error` | Bad mode, reading, float, count, step or divisor. |
| 2 | `rm_length_error` | The text buffer is too short. |
| 3 | `rm_overflow` | The result does not fit its type. |
| 4 | `rm_null_pointer` | A required output pointer is null. |
| 5 | `rm_internal_error` | An internal writer error. |

Read `info%kind`, `info%argument` and `info%reason`.
The text arrays end with `c_null_char`; print only the bytes before it.
On success all detail fields are zero.
The example shows how to read the reason and continue after an error.

## Release notes

Version 0.1.0 adds all eleven C exports through `iso_c_binding`.
It includes both float sizes, text size queries and exact 64-bit integer division.

[Source folder](https://github.com/ricemath/ricemath-rounding/tree/main/fortran).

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
