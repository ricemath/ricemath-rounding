# Kotlin rounding

**Languages:** [Rust](https://github.com/ricemath/ricemath-rounding/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-rounding/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-rounding/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-rounding/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-rounding/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-rounding/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-rounding/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-rounding/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-rounding/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-rounding/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-rounding/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-rounding/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-rounding/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-rounding/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-rounding/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-rounding/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-rounding/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-rounding/blob/main/vb/README.md)




Round decimal numbers with a rule you choose. Use `Float`, `Double` or whole `Long` numbers.
The package `com.ricemath.rounding.kotlin` is a thin layer over the Java package. It has named and default arguments. It does no calculation of its own.
It runs on the desktop and server JVM, Java 22 or later. It does not run on Android.

## Install

Build it from the source folder ([Kotlin source](https://github.com/ricemath/ricemath-rounding/tree/main/kotlin)).
Run these commands from the repository root. You need Rust, a JDK and `kotlinc`.

```sh
cargo build --offline --locked --release -p ricemath-rounding-capi
mkdir -p target/kotlin/java target/kotlin/classes
javac --release 22 -d target/kotlin/java java/src/main/java/com/ricemath/rounding/*.java
kotlinc -jvm-target 22 -cp target/kotlin/java -d target/kotlin/classes kotlin/src/main/kotlin/com/ricemath/rounding/kotlin/*.kt
```

The shared C library must match your operating system and processor.
On Linux its name is `libricemath_rounding_capi.so`.
Pass its full path with `-Dricemath.rounding.lib=/full/path/to/library`, and enable native access with `--enable-native-access=ALL-UNNAMED`.

## Example

Save this complete program as `Example.kt`:

```kotlin
import com.ricemath.rounding.kotlin.*

fun main() {
    println(roundDecimals(2.5, decimals = 0))
    println(writeFixed(2.675, decimals = 2, mode = Mode.HALF_UP, reading = Reading.SHORTEST))
    try {
        divideRounded(1, 0)
    } catch (error: RoundingException) {
        println("${error.kind()}: ${error.argument()}")
    }
}
```

Compile and run on Linux. The class path holds the compiled package and the Kotlin standard library `kotlin-stdlib.jar` of your Kotlin install:

```sh
kotlinc -jvm-target 22 -cp target/kotlin/java:target/kotlin/classes -d target/kotlin/example Example.kt
java --enable-native-access=ALL-UNNAMED -Dricemath.rounding.lib="$PWD/target/release/libricemath_rounding_capi.so" -cp target/kotlin/example:target/kotlin/classes:target/kotlin/java:/path/to/kotlin-stdlib.jar ExampleKt
```

Output:

```text
2.0
2.68
INPUT: b
```

## Errors

A rejected input raises `RoundingException`. The process can continue.
Read `kind()`, `argument()` and `reason()` for the fields of the C error detail.
`argument()` names the bad argument or the function whose result overflowed.
Kinds are `INPUT`, `LENGTH`, `OVERFLOW`, `NULL` and `INTERNAL`.
No function returns a numeric C status.

## Results

Each function returns a plain value: a number or a text. No function has a standard deviation or a note.

## Modes and readings

`Mode.HALF_EVEN` is the default. It chooses the nearest result; ties go to even.
`HALF_UP` sends ties away from zero. `HALF_DOWN` sends ties toward zero.
`UP` rounds away from zero. `DOWN` rounds toward zero.
`CEILING` rounds toward positive infinity. `FLOOR` rounds toward negative infinity.
`Reading.EXACT` is the default. It uses the exact binary value.
`Reading.SHORTEST` uses the shortest decimal text that gives the same float.

## Functions

Each function except `divideRounded` has a `Double` form and a `Float` form. The two forms share one line.
All float inputs must be finite. Digit counts have no units. The numeric result has the same unit as `x`.
There is no `bulk` or `batch` call in this package.

| Function | Inputs | Result |
|---|---|---|
| `roundDecimals(x, decimals, mode, reading)` | `x`; `Int decimals` from -1100 to 1100 | Rounds to a count of decimal places. Returns `Double` or `Float`, same unit as `x`. |
| `roundSignificant(x, figures, mode, reading)` | `x`; `Long figures` from 1 to 4294967295 | Rounds to a count of significant figures. Returns `Double` or `Float`, same unit as `x`. |
| `roundToMultiple(x, step, mode, reading)` | `x`; `step` greater than zero, same type and unit as `x` | Rounds to the nearest multiple of a step. Returns `Double` or `Float`, same unit as `x`. |
| `divideRounded(a, b, mode)` | `Long a`; nonzero `Long b` | Divides and rounds the quotient to a whole number. Returns `Long`, no unit. |
| `writeFixed(x, decimals, mode, reading)` | `x`; `Long decimals` from 0 to 1100 | Writes fixed decimal text. Returns `String`. |
| `writeScientific(x, decimals, mode, reading)` | `x`; `Long decimals` from 0 to 1100 | Writes scientific text such as `1.23e3`. Returns `String`. |

Invalid inputs raise `INPUT`. A numeric result that does not fit raises `OVERFLOW`.


## Batch calls

Unsupported: `rm_rounding_round_decimals_batch`: This binding has a scalar call interface. The batch ABI takes C slice records and caller-owned output. Use the C or Python buffer interface for table calls. There is no `roundDecimalsBatch(...)` call.

Unsupported: `rm_rounding_round_significant_batch`: This binding has a scalar call interface. The batch ABI takes C slice records and caller-owned output. Use the C or Python buffer interface for table calls. There is no `roundSignificantBatch(...)` call.

Unsupported: `rm_rounding_round_to_multiple_batch`: This binding has a scalar call interface. The batch ABI takes C slice records and caller-owned output. Use the C or Python buffer interface for table calls. There is no `roundToMultipleBatch(...)` call.

## Release notes

- First Kotlin package over the Java package: all C functions, `Double` and `Float`, named and default arguments.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-rounding/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-rounding/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
