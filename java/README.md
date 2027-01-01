# Java rounding

**Languages:** [Rust](https://github.com/ricemath/ricemath-rounding/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-rounding/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-rounding/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-rounding/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-rounding/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-rounding/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-rounding/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-rounding/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-rounding/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-rounding/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-rounding/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-rounding/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-rounding/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-rounding/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-rounding/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-rounding/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-rounding/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-rounding/blob/main/vb/README.md)






Round decimal numbers with a rule you choose. Use `float`, `double` or whole `long` numbers.
The package `com.ricemath.rounding` calls the C library. It needs Java 22 or later.
It has no third-party dependency. The Maven Central jar holds the C library for six platforms.

## Install

Install with Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-rounding</artifactId>
  <version>0.1.0</version>
</dependency>
```

Or Gradle:

```groovy
implementation 'com.ricemath:ricemath-rounding:0.1.0'
```

If the registry does not have this version, build it from the source:
([Java source](https://github.com/ricemath/ricemath-rounding/tree/main/java)).
Run these commands from the repository root. You need Rust, a JDK and its `jar` tool.

```sh
cargo build --offline --locked --release -p ricemath-rounding-capi
mkdir -p target/java
javac --release 22 -Xlint:all -Werror -d target/java java/src/main/java/com/ricemath/rounding/*.java
jar --create --file target/ricemath-rounding.jar -C target/java .
```

The shared C library must match your operating system and processor.
On Linux its name is `libricemath_rounding_capi.so`.
On macOS it is `libricemath_rounding_capi.dylib`.
On Windows it is `ricemath_rounding_capi.dll`.

The loader checks these sources in order:

1. The file named by `-Dricemath.rounding.lib=/full/path/to/library`.
2. The file named by `RICEMATH_ROUNDING_LIB`.
3. A jar resource at `native/<os>-<arch>/` with the platform library name.
4. `java.library.path`, then the system loader path.

An explicit file takes precedence. If it cannot load, the call fails with a message
that names the property and expected file. A jar resource is copied to a temporary
file for loading. The source jar built above has no native library inside it.
Enable native access with `--enable-native-access=ALL-UNNAMED`.

Platforms in the Maven Central jar: `linux-x86_64`, `linux-aarch64`, `macos-x86_64`, `macos-aarch64`,
`windows-x86_64` and `windows-aarch64`. The loader copies the file at
`native/<os>-<arch>/<file>` to a private temporary folder and loads it.
A platform that the jar does not hold gives an error that names the platform
and the property `ricemath.rounding.lib`.

## Example

Save this complete program as `Example.java`:

```java
import com.ricemath.rounding.Rounding;
import com.ricemath.rounding.RoundingException;
import static com.ricemath.rounding.Rounding.Mode.*;
import static com.ricemath.rounding.Rounding.Reading.*;

public class Example {
    public static void main(String[] args) {
        System.out.println(Rounding.roundDecimals(2.5, 0, HALF_EVEN, EXACT));
        System.out.println(Rounding.writeFixed(2.675, 2, HALF_UP, SHORTEST));
        try {
            Rounding.divideRounded(1, 0, HALF_EVEN);
        } catch (RoundingException error) {
            System.out.println(error.kind() + ": " + error.argument());
        }
    }
}
```

Compile and run on Linux:

```sh
javac --release 22 -cp target/ricemath-rounding.jar Example.java
java --enable-native-access=ALL-UNNAMED -Dricemath.rounding.lib="$PWD/target/release/libricemath_rounding_capi.so" -cp target/ricemath-rounding.jar:. Example
```

Output:

```text
2.0
2.68
INPUT: b
```

On Windows, use `;` between class path entries.

## Errors

A rejected input raises `RoundingException`. The process can continue.
Read `kind()`, `argument()` and `reason()` for the fields of the C error detail.
The message includes all three. `argument()` names the bad argument or the function
whose result overflowed. The example above catches a zero divisor.

Kinds are `INPUT`, `LENGTH`, `OVERFLOW`, `NULL` and `INTERNAL`.
No method returns a numeric C status. Native buffers and sizes stay inside the binding.
Null modes or readings raise `NullPointerException` before the C call.
A missing library raises `UnsatisfiedLinkError` with loading instructions.

## Modes and readings

`Mode.HALF_EVEN` chooses the nearest result; ties go to even.
`HALF_UP` sends ties away from zero. `HALF_DOWN` sends ties toward zero.
`UP` rounds away from zero. `DOWN` rounds toward zero.
`CEILING` rounds toward positive infinity. `FLOOR` rounds toward negative infinity.

`Reading.EXACT` uses the exact binary value.
`Reading.SHORTEST` uses the shortest decimal text that gives the same float.
For 2.675 at two places, `HALF_UP` gives 2.67 with `EXACT` and 2.68 with `SHORTEST`.

## Functions

All methods are static on `Rounding`. Every method below except `divideRounded`
has a `double` form and an overload with `float` arguments.
All float inputs must be finite. A zero numeric result keeps the sign of `x`.
`mode` is a `Mode`. `reading` is a `Reading`. Digit counts have no units.
The numeric result has the same units as `x`.

| Method | Inputs | Result and rule |
|---|---|---|
| `roundDecimals(x, decimals, mode, reading)` | `x`; `int decimals` from -1100 to 1100 | Rounds a number to a chosen count of decimal places. A negative count rounds to tens, hundreds and so on. Returns the nearest `double` or `float` to the decimal result. |
| `roundSignificant(x, figures, mode, reading)` | `x`; `long figures` from 1 to 4294967295 | Rounds a number to a chosen count of significant figures. A count larger than the digits of `x` leaves `x` unchanged. Returns `double` or `float`. |
| `roundToMultiple(x, step, mode, reading)` | `x`; finite positive `step` of the same float type and units | Rounds a number to the nearest multiple of a step. Use it to snap a value to 0.25, 0.05 or any other step greater than zero. Returns `double` or `float`. |
| `divideRounded(a, b, mode)` | `long a`; nonzero `long b` | Divides one whole number by another and rounds the quotient to a whole number with a mode. Returns `long`. The decision uses the exact remainder. |
| `writeFixed(x, decimals, mode, reading)` | `x`; `long decimals` from 0 to 1100 | Writes a number as fixed decimal text with a chosen count of places after the point. Returns a `String`. Trailing zeros stay. |
| `writeScientific(x, decimals, mode, reading)` | `x`; `long decimals` from 0 to 1100 after the first digit | Writes a number in scientific notation with a chosen count of places after the first digit, such as `1.23e3`. Returns a `String`. The exponent follows `e`, with no plus sign or leading zeros. |

Invalid inputs raise `INPUT`. A numeric result that does not fit raises `OVERFLOW`.
Integer division overflows for `Long.MIN_VALUE / -1`.
The unsigned C counts use Java `long` so their full range is available.
Values outside that range raise `INPUT` before conversion.

## C coverage and memory

<<<<<<< HEAD
The scalar functions of `capi/include/ricemath_rounding.h` are available.
The `_f32` exports use the `float` overloads.
The batch ABI takes C slice records and caller-owned output.
This Java binding has a scalar call interface. Use the C or Python buffer interface
for table calls. The following C exports have no Java method:

- Unsupported: `rm_rounding_round_decimals_batch`: `roundDecimalsBatch(...)` takes C slice records.
- Unsupported: `rm_rounding_round_significant_batch`: `roundSignificantBatch(...)` takes C slice records.
- Unsupported: `rm_rounding_round_to_multiple_batch`: `roundToMultipleBatch(...)` takes C slice records.
=======
The plain functions of `capi/include/ricemath_rounding.h` are available.
The `_f32` exports use the `float` overloads.

Unsupported: `rm_rounding_round_to_multiple_ratio`: The forms of this language come with its own task.

Unsupported: `rm_rounding_round_to_multiple_i64`: The forms of this language come with its own task.
>>>>>>> c238e8f68940f139e6f2438cef090e29d85f3ceb

The C error detail becomes the fields of `RoundingException`.

Each call uses a confined arena and frees its buffers before it returns or throws.
No native result memory escapes a call. The library handle stays loaded for the process.
Methods can run on more than one thread. They have no shared writable result buffers.

## Release notes

- First Java binding: all 11 C exports, both float types and all seven modes.
- Includes C error details and ordered native library loading.

[Source and releases](https://github.com/ricemath/ricemath-rounding/tree/main/java)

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
