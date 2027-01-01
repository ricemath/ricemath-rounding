# C# and .NET rounding

**Languages:** [Rust](https://github.com/ricemath/ricemath-rounding/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-rounding/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-rounding/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-rounding/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-rounding/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-rounding/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-rounding/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-rounding/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-rounding/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-rounding/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-rounding/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-rounding/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-rounding/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-rounding/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-rounding/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-rounding/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-rounding/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-rounding/blob/main/vb/README.md)







Round decimal numbers with a rule you choose. Use `float`, `double` or whole `long` numbers.
The assembly `RiceMath.Rounding` calls the C library. It needs .NET 10 or later.
It has no third-party package.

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

2. Build the assembly:

   ```sh
   dotnet build csharp/src/RiceMath.Rounding.csproj -c Release
   ```

3. In your project, add a reference to the project file:

   ```sh
   dotnet add reference csharp/src/RiceMath.Rounding.csproj
   ```

4. Set the environment variable `RICEMATH_ROUNDING_LIB` to the full path of the C library,
   for example `target/release/libricemath_rounding_capi.so` on Linux.

The package is built and tested by `bash csharp/pack.sh`.
The package then holds the C library in `runtimes/<rid>/native/` for these platforms:
`linux-x64`, `linux-arm64`, `osx-x64`, `osx-arm64` and `win-x64`.
No other install is needed.

The assembly needs the shared C library `ricemath_rounding_capi`:
`libricemath_rounding_capi.so` on Linux, `libricemath_rounding_capi.dylib` on macOS,
`ricemath_rounding_capi.dll` on Windows. The loader looks in this order:

1. The file named by the environment variable `RICEMATH_ROUNDING_LIB`.
2. The file in `runtimes/<os>-<arch>/native` next to the assembly.
3. The system library search path.

When no file loads, the error names `RICEMATH_ROUNDING_LIB` and the expected file name.

## Example

Save this complete program as `Program.cs` in a project that references the assembly:

```csharp
using RiceMath.Rounding;

Console.WriteLine(Rounding.RoundDecimals(2.5, 0, RoundingMode.HalfEven, Reading.Exact));
Console.WriteLine(Rounding.WriteFixed(2.675, 2, RoundingMode.HalfUp, Reading.Shortest));
try
{
    Rounding.DivideRounded(1, 0, RoundingMode.HalfEven);
}
catch (RoundingException error)
{
    Console.WriteLine($"{error.Kind}: {error.Argument}");
}
```

Output:

```text
2
2.68
Input: b
```

### F#

```fsharp
open RiceMath.Rounding

printfn "%s" (Rounding.WriteFixed(2.675, 2L, RoundingMode.HalfUp, Reading.Shortest))
```

Output: `2.68`

### Visual Basic

```vb
Imports RiceMath.Rounding

Module Program
    Sub Main()
        Console.WriteLine(Rounding.RoundDecimals(2.5, 0, RoundingMode.HalfEven, Reading.Exact))
    End Sub
End Module
```

Output: `2`

## Errors

A rejected input throws `RoundingException`. The process can continue.
Read `Kind`, `Argument` and `Reason` for the fields of the C error detail.
The message includes all three. `Argument` names the bad argument or the function
whose result overflowed. The example above catches a zero divisor.

Kinds are `Input`, `Length`, `Overflow`, `Null` and `Internal`.
No method returns a numeric C status. Native buffers and sizes stay inside the binding.
A library that does not load throws `DllNotFoundException`.

## Modes and readings

`RoundingMode.HalfEven` chooses the nearest result; ties go to even.
`HalfUp` sends ties away from zero. `HalfDown` sends ties toward zero.
`Up` rounds away from zero. `Down` rounds toward zero.
`Ceiling` rounds toward positive infinity. `Floor` rounds toward negative infinity.

`Reading.Exact` uses the exact binary value.
`Reading.Shortest` uses the shortest decimal text that gives the same float.
For 2.675 at two places, `HalfUp` gives 2.67 with `Exact` and 2.68 with `Shortest`.

## Functions

All methods are static on `Rounding`. Every method below except `DivideRounded`
has a `double` form and an overload with `float` arguments.
All float inputs must be finite. A zero numeric result keeps the sign of `x`.
Digit counts have no units. The numeric result has the same units as `x`.

| Method | Inputs | Result and rule |
|---|---|---|
| `RoundDecimals(x, decimals, mode, reading)` | `x`; `int decimals` from -1100 to 1100 | Rounds a number to a chosen count of decimal places. A negative count rounds to tens, hundreds and so on. Returns `double` or `float`. |
| `RoundSignificant(x, figures, mode, reading)` | `x`; `long figures` from 1 to 4294967295 | Rounds a number to a chosen count of significant figures. A count larger than the digits of `x` leaves `x` unchanged. Returns `double` or `float`. |
| `RoundToMultiple(x, step, mode, reading)` | `x`; finite positive `step` of the same float type and units | Rounds a number to the nearest multiple of a step. Use it to snap a value to 0.25, 0.05 or any other step greater than zero. Returns `double` or `float`. |
| `DivideRounded(a, b, mode)` | `long a`; nonzero `long b` | Divides one whole number by another and rounds the quotient to a whole number with a mode. Returns `long`. The decision uses the exact remainder. |
| `WriteFixed(x, decimals, mode, reading)` | `x`; `long decimals` from 0 to 1100 | Writes a number as fixed decimal text with a chosen count of places after the point. Returns a `string`. Trailing zeros stay. |
| `WriteScientific(x, decimals, mode, reading)` | `x`; `long decimals` from 0 to 1100 after the first digit | Writes a number in scientific notation, such as `1.23e3`. Returns a `string`. The exponent follows `e`, with no plus sign or leading zeros. |

Invalid inputs throw `Input`. A numeric result that does not fit throws `Overflow`.
Integer division overflows for `long.MinValue / -1`.
The unsigned C counts use `long` so their full range is available.
Values outside that range throw `Input` before the C call.

## C coverage and memory

The `_f32` exports use the `float` overloads.
The binding has no `ReadOnlySpan` method, no delegate and no `readonly record struct` result.
The batch ABI takes C slice records and caller-owned output.
Use the C or Python buffer interface for table calls.

Unsupported: `rm_rounding_round_decimals_batch`: The binding has a scalar call interface.

Unsupported: `rm_rounding_round_significant_batch`: The binding has a scalar call interface.

Unsupported: `rm_rounding_round_to_multiple_batch`: The binding has a scalar call interface.

Unsupported: `rm_rounding_round_to_multiple_ratio`: The forms of this language come with its own task.

Unsupported: `rm_rounding_round_to_multiple_i64`: The forms of this language come with its own task.

Each call frees its buffers before it returns or throws.
Methods can run on more than one thread. They have no shared writable result buffers.

## Release notes

- First C# binding: all 11 C exports, both float types and all seven modes.
- Includes C error details and ordered native library loading.

[Source and releases](https://github.com/ricemath/ricemath-rounding/tree/main/csharp)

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
