# Visual Basic rounding

**Languages:** [Rust](https://github.com/ricemath/ricemath-rounding/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-rounding/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-rounding/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-rounding/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-rounding/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-rounding/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-rounding/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-rounding/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-rounding/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-rounding/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-rounding/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-rounding/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-rounding/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-rounding/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-rounding/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-rounding/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-rounding/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-rounding/blob/main/vb/README.md)






Round decimal numbers with a rule you choose, from Visual Basic (VB.NET).
Visual Basic calls the C# assembly `RiceMath.Rounding`, which calls the C library.
It needs .NET 10 or later. It has no third-party package.
VBA in Office is not covered. For Excel, use the page [Excel](https://github.com/ricemath/ricemath-rounding/blob/main/docs/excel.md).

## Install

Install the package:

```sh
dotnet add package RiceMath.Rounding
```

If the registry does not have this version, build it from the source: Run these commands from the repository root.
You need Rust and the .NET 10 SDK.

1. Build the C library:

   ```sh
   cargo build --release -p ricemath-rounding-capi
   ```

2. In your project file, add a project reference to the C# assembly:

   ```xml
   <ProjectReference Include="csharp/src/RiceMath.Rounding.csproj" />
   ```

3. Set the environment variable `RICEMATH_ROUNDING_LIB` to the full path of the built C library,
   for example `target/release/libricemath_rounding_capi.so` on Linux.

## Example

Save this complete program as `Program.vb` in a project that has the reference:

```vb
Imports RiceMath.Rounding

Module Program
    Sub Main()
        Console.WriteLine(Rounding.RoundDecimals(2.5, 0, RoundingMode.HalfEven, Reading.Exact))
        Console.WriteLine(Rounding.WriteFixed(2.675, 2, RoundingMode.HalfUp, Reading.Shortest))
        Try
            Rounding.DivideRounded(1, 0, RoundingMode.HalfEven)
        Catch ex As RoundingException
            Console.WriteLine($"{ex.Kind}: {ex.Argument}")
        End Try
    End Sub
End Module
```

Output:

```text
2
2.68
Input: b
```

## Errors

A rejected input throws `RoundingException`. The program can continue.
Read `Kind`, `Argument` and `Reason`. The message holds all three.
`Argument` names the bad argument. The example above catches a zero divisor.
Kinds are `Input`, `Length`, `Overflow`, `Null` and `Internal`.
A C library that does not load throws `DllNotFoundException`. Its message names `RICEMATH_ROUNDING_LIB`.

## Modes and readings

`RoundingMode.HalfEven` chooses the nearest result; ties go to even.
`HalfUp` sends ties away from zero. `HalfDown` sends ties toward zero.
`Up` rounds away from zero. `Down` rounds toward zero.
`Ceiling` rounds toward positive infinity. `Floor` rounds toward negative infinity.
`Reading.Exact` uses the exact binary value.
`Reading.Shortest` uses the shortest decimal text that gives the same float.

This library has no call for a measured number with a standard deviation.

## Functions

All functions are `Shared` members of `Rounding`. Each one except `DivideRounded` has a `Double` form and a `Single` form.
All float inputs must be finite.

| Function | Inputs | Result and rule |
|---|---|---|
| `RoundDecimals(x, decimals, mode, reading)` | `x`; `Integer decimals` from -1100 to 1100 | Rounds a number to a chosen count of decimal places. A negative count rounds to tens, hundreds and so on. |
| `RoundSignificant(x, figures, mode, reading)` | `x`; `Long figures` from 1 to 4294967295 | Rounds a number to a chosen count of significant figures. |
| `RoundToMultiple(x, step, mode, reading)` | `x`; finite positive `step` | Rounds a number to the nearest multiple of a step. |
| `DivideRounded(a, b, mode)` | `Long a`; nonzero `Long b` | Divides one whole number by another and rounds the quotient with a mode. Returns `Long`. |
| `WriteFixed(x, decimals, mode, reading)` | `x`; `Long decimals` from 0 to 1100 | Writes a number as fixed decimal text. Trailing zeros stay. |
| `WriteScientific(x, decimals, mode, reading)` | `x`; `Long decimals` from 0 to 1100 | Writes a number in scientific notation, such as `1.23e3`. |

## Release notes

First Visual Basic example and tests over the C# assembly. Install with `dotnet add package RiceMath.Rounding`.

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
