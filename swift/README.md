# Swift rounding

**Languages:** [Rust](https://github.com/ricemath/ricemath-rounding/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-rounding/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-rounding/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-rounding/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-rounding/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-rounding/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-rounding/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-rounding/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-rounding/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-rounding/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-rounding/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-rounding/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-rounding/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-rounding/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-rounding/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-rounding/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-rounding/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-rounding/blob/main/vb/README.md)




Round decimal numbers with a rule you choose. Use `Double`, `Float` or whole `Int64` numbers.
The package `RiceMathRounding` is a thin layer over the C library of this project. It does no calculation of its own.
It is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release.

## Install

Build the C library with cargo, then use the `swift/` folder as a path dependency ([Swift source](https://github.com/ricemath/ricemath-rounding/tree/main/swift)).
Run this command from the repository root. You need Rust and Swift 6.

```sh
cargo build --offline --locked --release -p ricemath-rounding-capi
```

In your `Package.swift`, add the dependency and the product:

```swift
dependencies: [.package(path: "/full/path/to/ricemath-rounding/swift")],
targets: [.executableTarget(name: "App", dependencies: [.product(name: "RiceMathRounding", package: "swift")])]
```

Build and run with the folder of the C library on the link path and the run path:

```sh
swift run -Xlinker -L -Xlinker /full/path/to/ricemath-rounding/target/release -Xlinker -rpath -Xlinker /full/path/to/ricemath-rounding/target/release
```

The shared C library must match your operating system and processor.
On Linux its name is `libricemath_rounding_capi.so`.

## Example

This complete program is `Sources/RiceMathRoundingExample/main.swift`:

```swift
import RiceMathRounding

print(try roundDecimals(2.5, decimals: 0))
print(try writeFixed(2.675, decimals: 2, mode: .halfUp, reading: .shortest))
do {
    _ = try divideRounded(1, 0)
} catch let error as RoundingError {
    print("\(error.kind): \(error.argument)")
}
```

Output:

```text
2.0
2.68
input: b
```

## Errors

A rejected input throws `RoundingError`. The process can continue.
Read `kind`, `argument` and `reason` for the fields of the C error detail.
`argument` names the bad argument or the function whose result overflowed.
Kinds are `.input`, `.length`, `.overflow`, `.null` and `.internal`.
No function returns a numeric C status.

## Results

Each function returns a plain value: a number or a text. No function has a standard deviation or a note.

## Modes and readings

`RoundingMode.halfEven` is the default. It chooses the nearest result; ties go to even.
`.halfUp` sends ties away from zero. `.halfDown` sends ties toward zero.
`.up` rounds away from zero. `.down` rounds toward zero.
`.ceiling` rounds toward positive infinity. `.floor` rounds toward negative infinity.
`RoundingReading.exact` is the default. It uses the exact binary value.
`.shortest` uses the shortest decimal text that gives the same float.

## Functions

Each function except `divideRounded` has a `Double` form and a `Float` form. The two forms share one line.
All float inputs must be finite. Digit counts have no units. The numeric result has the same unit as `x`.
There is no `bulk` or `batch` call in this package.

| Function | Inputs | Result |
|---|---|---|
| `roundDecimals(x, decimals:, mode:, reading:)` | `x`; `Int32 decimals` from -1100 to 1100 | Rounds to a count of decimal places. Returns `Double` or `Float`, same unit as `x`. |
| `roundSignificant(x, figures:, mode:, reading:)` | `x`; `Int figures` from 1 to 4294967295 | Rounds to a count of significant figures. Returns `Double` or `Float`, same unit as `x`. |
| `roundToMultiple(x, step:, mode:, reading:)` | `x`; `step` greater than zero, same type and unit as `x` | Rounds to the nearest multiple of a step. Returns `Double` or `Float`, same unit as `x`. |
| `divideRounded(a, b, mode:)` | `Int64 a`; nonzero `Int64 b` | Divides and rounds the quotient to a whole number. Returns `Int64`, no unit. |
| `writeFixed(x, decimals:, mode:, reading:)` | `x`; `Int decimals` from 0 to 1100 | Writes fixed decimal text. Returns `String`. |
| `writeScientific(x, decimals:, mode:, reading:)` | `x`; `Int decimals` from 0 to 1100 | Writes scientific text such as `1.23e3`. Returns `String`. |

Invalid inputs throw `.input`. A numeric result that does not fit throws `.overflow`.

Unsupported: `rm_rounding_round_to_multiple_ratio`: the forms of this language come with its own task. There is no `roundToMultipleRatio(...)` call.

Unsupported: `rm_rounding_round_to_multiple_i64`: the forms of this language come with its own task. There is no `roundToMultipleI64(...)` call.


## Batch calls

Unsupported: `rm_rounding_round_decimals_batch`: This binding has a scalar call interface. The batch ABI takes C slice records and caller-owned output. Use the C or Python buffer interface for table calls. There is no `roundDecimalsBatch(...)` call.

Unsupported: `rm_rounding_round_significant_batch`: This binding has a scalar call interface. The batch ABI takes C slice records and caller-owned output. Use the C or Python buffer interface for table calls. There is no `roundSignificantBatch(...)` call.

Unsupported: `rm_rounding_round_to_multiple_batch`: This binding has a scalar call interface. The batch ABI takes C slice records and caller-owned output. Use the C or Python buffer interface for table calls. There is no `roundToMultipleBatch(...)` call.

## Release notes

- First Swift package over the C library: all C functions, `Double` and `Float`, throwing functions, Swift 6 on Linux.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-rounding/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-rounding/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
