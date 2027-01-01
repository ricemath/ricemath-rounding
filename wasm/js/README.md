# @ricemath/rounding

**Languages:** [Rust](https://github.com/ricemath/ricemath-rounding/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-rounding/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-rounding/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-rounding/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-rounding/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-rounding/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-rounding/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-rounding/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-rounding/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-rounding/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-rounding/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-rounding/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-rounding/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-rounding/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-rounding/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-rounding/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-rounding/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-rounding/blob/main/vb/README.md)







Decimal rounding of numbers with a stated rule. It runs in Node and in web pages through WebAssembly.
It has seven modes, including banker's rounding. It reads the exact binary value of a number, or its shortest decimal text.

## Install

Install the package:

```text
npm install @ricemath/rounding
```

If the registry does not have this version, build it from the repository:

```text
cargo build --release --target wasm32-unknown-unknown -p ricemath-rounding-wasm
cp target/wasm32-unknown-unknown/release/ricemath_rounding_wasm.wasm wasm/js/ricemath_rounding.wasm
```


## Example

```js
import { readFileSync } from "node:fs";
import { init, roundDecimals, divideRounded, writeFixed, RoundingError } from "@ricemath/rounding";

await init(readFileSync(new URL(import.meta.resolve("@ricemath/rounding/ricemath_rounding.wasm"))));
console.log(roundDecimals(2.675, 2, "halfUp", "exact"));
console.log(roundDecimals(2.675, 2, "halfUp", "shortest"));
console.log(divideRounded(7n, 2n, "halfEven"));
console.log(writeFixed(0.125, 2, "halfEven", "exact"));
try {
  roundDecimals(Number.NaN, 2, "halfUp", "exact");
} catch (e) {
  if (e instanceof RoundingError) console.log(e.kind, e.argument, e.reason);
}
```

Output:

```text
2.67
2.68
4n
0.12
input x must be finite
```

## Errors

A bad input throws `RoundingError`. It has three fields:

- `kind`: `"input"`, `"length"`, `"overflow"` or `"internal"`.
- `argument`: the name of the argument. For an overflow, the name of the function.
- `reason`: the rule that failed.

The memory of a call is given back after the call, also after an error.

## Values

- Modes: `"halfEven"`, `"halfUp"`, `"halfDown"`, `"up"`, `"down"`, `"ceiling"`, `"floor"`.
- Readings: `"exact"`, `"shortest"`.
- A float is a `number`. The `F32` functions round as 32-bit floats.
- An integer that can be above 2^53 is a `bigint`.
- A rounding function takes a `number`, a `number[]`, a `Float64Array` or a `Float32Array` as `x`. The result has the same shape.

## Number types

The plain functions take JavaScript `number` values (64-bit floats).
An `F32` ending rounds each real input with `Math.fround` and returns a
single-precision number. The text writers return text from a single-precision input.
The rounding functions keep the shape of arrays and typed arrays.
These arrays are mapped by JavaScript. They need no array allocation in the Rust library.

`roundToMultipleRatio` takes a `bigint` or `{ num, den }` for each real input.
You can mix the two input types. Each part must be a `bigint` in the signed
64-bit range. A denominator of zero is an error.
A bare integer that a 64-bit float cannot hold exactly is an error.
Thus `2n ** 53n + 1n` is an error, rather than a rounded integer.
A ratio is converted once to the nearest 64-bit float, then the plain rule runs.
Its result is a `number`, because the table marks this form as rounded.
No exact-result ratio form is in the table for this package.
`Ratio` and `RatioInput` are the TypeScript types for these inputs.

`roundToMultipleI64` takes two signed 64-bit `bigint` inputs and returns a
`number` under the same rules. Use the Ratio ending to mix integers and ratios.

```js
import { readFileSync } from "node:fs";
import { init, roundToMultiple, roundToMultipleF32, roundToMultipleRatio, roundToMultipleI64 } from "@ricemath/rounding";

await init(readFileSync(new URL(import.meta.resolve("@ricemath/rounding/ricemath_rounding.wasm"))));
console.log(roundToMultiple(7.5, 0.5, "floor", "exact"));
console.log(roundToMultipleF32(7.5, 0.5, "floor", "exact"));
console.log(roundToMultipleRatio({ num: 15n, den: 2n }, { num: 1n, den: 2n }, "floor", "exact"));
console.log(roundToMultipleI64(15n, 2n, "floor", "exact"));
```

Output:

```text
7.5
7.5
7.5
14
```

The shared table has no Ratio or I64 forms for `roundDecimals`,
`roundSignificant`, `writeFixed` or `writeScientific`. The rounding forms
cannot retain the final Reading parameter in the source generator.
The writer forms cannot retain its generic writer parameter.
`divideRounded` already takes integers. It has no real input, so it has no
F32 or Ratio form. Ratio and I64 inputs to `roundToMultiple` are scalar;
its present wasm binding takes scalar inputs only.

## Functions

- `init(source?)`: load the wasm file. Call it once first.
- `roundDecimals(x, decimals, mode, reading)`, `roundDecimalsF32`: round to decimal places. A negative count rounds left of the point.
- `roundSignificant(x, figures, mode, reading)`, `roundSignificantF32`: round to significant figures.
- `roundToMultiple(x, step, mode, reading)`, `roundToMultipleF32`: round to a multiple of a step.
- `divideRounded(a, b, mode)`: integer division with a mode. It returns a `bigint`.
- `writeFixed(x, decimals, mode, reading)`, `writeFixedF32`: exact fixed decimal text.
- `writeScientific(x, decimals, mode, reading)`, `writeScientificF32`: exact scientific decimal text.

## Licence

MIT OR Apache-2.0.

## Release notes

Version 0.1.0 adds all the rounding functions for Node and web pages, with both float sizes and `bigint` division.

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
