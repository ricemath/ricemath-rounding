# Excel add-in

**Languages:** [Rust](https://github.com/ricemath/ricemath-rounding/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-rounding/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-rounding/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-rounding/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-rounding/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-rounding/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-rounding/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-rounding/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-rounding/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-rounding/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-rounding/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-rounding/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-rounding/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-rounding/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-rounding/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-rounding/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-rounding/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-rounding/blob/main/vb/README.md)









The Excel add-in gives you rounding functions in a worksheet cell.
Each function uses the same rounding rules as the Rust library.
You choose how a tie such as 2.5 is rounded, and you choose how the number is read.
For the list of tasks and rules, read [the function overview](pages/functions.md).

## Install

Install the package with `npm install ricemath-rounding-excel`.
If the registry does not have this version, build it from the source:
Run the commands in [Build and sideload](#build-and-sideload).
The XLL add-in (a native Excel add-in) is a separate add-in: see [Excel XLL](excel-xll.md).
Do these steps by hand on your computer.
Read [Build and sideload](#build-and-sideload).

## Quick start

Type these formulas in a cell after you load the add-in:

```text
=ROUNDING.DECIMALS(2.675, 2, 1, 0)
=ROUNDING.DECIMALS(1, 1.5, 0, 0)
```

The first cell shows `2.67`: mode 1 is half up, and reading 0 uses the exact binary value of 2.675.
The second cell shows `#NUM!`: the number of decimals must be a whole number.
Hover over the cell to read the message.
The [Example](#example) section shows more cells and the real output.

## Functions

The namespace is `ROUNDING`. The functions use double precision only.
Every function takes a mode code and a reading code, as numbers:

- Mode code: 0 half even, 1 half up, 2 half down, 3 up, 4 down, 5 ceiling, 6 floor.
- Reading code: 0 exact binary value, 1 shortest decimal text.

| Excel name                 | Arguments                       | Result | Rust function                  |
| -------------------------- | ------------------------------- | ------ | ------------------------------ |
| `ROUNDING.DECIMALS`        | `x`, `decimals`, `mode`, `reading` | number | `round_decimals`            |
| `ROUNDING.FIGURES`         | `x`, `figures`, `mode`, `reading`  | number | `round_significant`         |
| `ROUNDING.MULTIPLE`        | `x`, `step`, `mode`, `reading`     | number | `round_to_multiple`         |
| `ROUNDING.FORMAT_FIXED`    | `x`, `decimals`, `mode`, `reading` | text   | `write_fixed`               |
| `ROUNDING.FORMAT_SCIENTIFIC` | `x`, `decimals`, `mode`, `reading` | text | `write_scientific`          |
| `ROUNDING.DIVIDE_ROUNDED`  | `a`, `b`, `mode`                   | text   | `divide_rounded`            |

### `ROUNDING.DECIMALS`

**In plain words:** Round a number to a number of decimal places.

**Call:** `=ROUNDING.DECIMALS(x, decimals, mode, reading)`

**Inputs:**

| Name       | Type   | Unit       | Meaning                  | Limits                                    |
| ---------- | ------ | ---------- | ------------------------ | ----------------------------------------- |
| `x`        | number | unit of x  | The number to round      | Any finite double                         |
| `decimals` | number | places     | Decimal places           | Whole number, -2147483648 to 2147483647   |
| `mode`     | number | code       | Tie rule                 | 0 to 6                                    |
| `reading`  | number | code       | How `x` is read          | 0 or 1                                    |

**Result:** The rounded number, in the unit of `x`.

**Errors:**

| Error     | Cause                                  | Fix                                |
| --------- | -------------------------------------- | ---------------------------------- |
| `#NUM!`   | `decimals`, `mode` or `reading` is not valid | Use a value in the limits    |
| `#VALUE!` | The rounded value does not fit in a double | Use a smaller number           |

**Example:** `=ROUNDING.DECIMALS(2.675, 2, 1, 0)` shows `2.67`.

**Method:** Calls `round_decimals` of the Rust library through the wasm module.

### `ROUNDING.FIGURES`

**In plain words:** Keep a number of significant figures.

**Call:** `=ROUNDING.FIGURES(x, figures, mode, reading)`

**Inputs:**

| Name      | Type   | Unit      | Meaning                | Limits                         |
| --------- | ------ | --------- | ---------------------- | ------------------------------ |
| `x`       | number | unit of x | The number to round    | Any finite double              |
| `figures` | number | digits    | Significant figures    | Whole number, 0 to 4294967295  |
| `mode`    | number | code      | Tie rule               | 0 to 6                         |
| `reading` | number | code      | How `x` is read        | 0 or 1                         |

**Result:** The rounded number, in the unit of `x`.

**Errors:**

| Error     | Cause                                      | Fix                         |
| --------- | ------------------------------------------ | --------------------------- |
| `#NUM!`   | `figures`, `mode` or `reading` is not valid | Use a value in the limits  |
| `#VALUE!` | The rounded value does not fit in a double | Use a smaller number        |

**Example:** `=ROUNDING.FIGURES(123456.789, 3, 0, 1)` shows `123000`.

**Method:** Calls `round_significant` of the Rust library through the wasm module.

### `ROUNDING.MULTIPLE`

**In plain words:** Move a number to the nearest step, such as 0.25.

**Call:** `=ROUNDING.MULTIPLE(x, step, mode, reading)`

**Inputs:**

| Name      | Type   | Unit      | Meaning             | Limits                                  |
| --------- | ------ | --------- | ------------------- | --------------------------------------- |
| `x`       | number | unit of x | The number to round | Any finite double                       |
| `step`    | number | unit of x | The step            | Finite double, not zero                 |
| `mode`    | number | code      | Tie rule            | 0 to 6                                  |
| `reading` | number | code      | How `x` is read     | 0 or 1                                  |

**Result:** The rounded number, in the unit of `x`.

**Errors:**

| Error     | Cause                                    | Fix                        |
| --------- | ---------------------------------------- | -------------------------- |
| `#NUM!`   | `step`, `mode` or `reading` is not valid | Use a value in the limits  |
| `#VALUE!` | The rounded value does not fit in a double | Use a smaller number     |

**Example:** `=ROUNDING.MULTIPLE(7.3, 0.25, 0, 1)` shows `7.25`.

**Method:** Calls `round_to_multiple` of the Rust library through the wasm module.

### `ROUNDING.FORMAT_FIXED`

**In plain words:** Write a number as fixed decimal text, such as `1234.5`.

**Call:** `=ROUNDING.FORMAT_FIXED(x, decimals, mode, reading)`

**Inputs:**

| Name       | Type   | Unit      | Meaning              | Limits                       |
| ---------- | ------ | --------- | -------------------- | ---------------------------- |
| `x`        | number | unit of x | The number to write  | Any finite double            |
| `decimals` | number | places    | Decimal places       | Whole number, 0 to 4294967295 |
| `mode`     | number | code      | Tie rule             | 0 to 6                       |
| `reading`  | number | code      | How `x` is read      | 0 or 1                       |

**Result:** The decimal text, in the unit of `x`.

**Errors:**

| Error   | Cause                                        | Fix                        |
| ------- | -------------------------------------------- | -------------------------- |
| `#NUM!` | `decimals`, `mode` or `reading` is not valid | Use a value in the limits  |

**Example:** `=ROUNDING.FORMAT_FIXED(1234.5, 1, 0, 1)` shows `1234.5`.

**Method:** Calls `write_fixed` of the Rust library through the wasm module.

### `ROUNDING.FORMAT_SCIENTIFIC`

**In plain words:** Write a number in scientific notation, such as `1.23e3`.

**Call:** `=ROUNDING.FORMAT_SCIENTIFIC(x, decimals, mode, reading)`

**Inputs:**

| Name       | Type   | Unit      | Meaning                  | Limits                        |
| ---------- | ------ | --------- | ------------------------ | ----------------------------- |
| `x`        | number | unit of x | The number to write      | Any finite double             |
| `decimals` | number | places    | Decimal places of the mantissa | Whole number, 0 to 4294967295 |
| `mode`     | number | code      | Tie rule                 | 0 to 6                        |
| `reading`  | number | code      | How `x` is read          | 0 or 1                        |

**Result:** The decimal text, in the unit of `x`.

**Errors:**

| Error   | Cause                                        | Fix                        |
| ------- | -------------------------------------------- | -------------------------- |
| `#NUM!` | `decimals`, `mode` or `reading` is not valid | Use a value in the limits  |

**Example:** `=ROUNDING.FORMAT_SCIENTIFIC(1234.5, 2, 0, 1)` shows `1.23e3`.

**Method:** Calls `write_scientific` of the Rust library through the wasm module.

### `ROUNDING.DIVIDE_ROUNDED`

**In plain words:** Divide two whole numbers and round the quotient.

**Call:** `=ROUNDING.DIVIDE_ROUNDED(a, b, mode)`

**Inputs:**

| Name   | Type   | Unit | Meaning       | Limits                                          |
| ------ | ------ | ---- | ------------- | ----------------------------------------------- |
| `a`    | number | none | The dividend  | Whole number, -9007199254740991 to 9007199254740991 |
| `b`    | number | none | The divisor   | Whole number in the same range, not zero        |
| `mode` | number | code | Tie rule      | 0 to 6                                          |

**Result:** The rounded quotient as digit text.

**Errors:**

| Error   | Cause                                       | Fix                        |
| ------- | ------------------------------------------- | -------------------------- |
| `#NUM!` | `a` or `b` is not a safe whole number, `b` is zero, or `mode` is not valid | Use a value in the limits |

**Example:** `=ROUNDING.DIVIDE_ROUNDED(22, 7, 0)` shows `3`.

**Method:** Calls `divide_rounded` of the Rust library through the wasm module.

## Errors

A function returns an Excel error when the library refuses a call.
The hover message has the argument name and the reason.

| Library error kind                  | Excel error | Meaning                                  |
| ----------------------------------- | ----------- | ---------------------------------------- |
| `input`                             | `#NUM!`     | An argument is outside its limits        |
| `length`, `overflow`, `internal`    | `#VALUE!`   | The result does not fit or the call failed |

A mode code or a reading code that is not in its table is also `#NUM!`.

## Number types

The functions take and give double-precision numbers.
Text results stay text. `ROUNDING.DIVIDE_ROUNDED` gives its quotient as digit text,
because Excel has no 64-bit whole number.

## Accuracy

Each result equals the result of the wasm wrapper, bit for bit.
The tests replay the rows of `tests/fixtures/values.tsv`.

## How it works

- One shared runtime page (`excel/src/functions.html`) loads the wasm module and the script `register.ts`.
- `register.ts` connects each function id to its TypeScript function with `CustomFunctions.associate`.
- `excel/generated/functions.json` is made from the JSDoc of `excel/src/functions.ts`.
  The command `node excel/tools/addin.mjs functions-json --check` keeps it equal to the source.
- The mathematics is in the Rust library. The TypeScript code only converts codes and errors.

## Build and sideload

Do these steps by hand on your computer.
The URLs in the manifest are placeholders: change them before you use the add-in.

1. Build the add-in: `node excel/tools/addin.mjs build target/excel/dist`.
2. Serve `target/excel/dist` over HTTPS on `localhost:3000`.
3. In Excel, choose Insert > Add-ins > Upload My Add-in, and choose `excel/manifest.xml`.
4. The online `office-addin-manifest validate` check is a check that you can run.

## Release notes

This is the first version of the document. The add-in has six functions.

## Help

Open an issue in the repository. Give the formula, the shown result and the hover message.

## Example

The table below is what an Excel user sees in the cells.
The last two cells show the errors `#NUM!` and `#VALUE!` with their messages.

<!-- expected output of excel/examples/example.ts -->

```text
=ROUNDING.DECIMALS(2.675, 2, 1, 0)        2.67
=ROUNDING.FIGURES(123456.789, 3, 0, 1)    123000
=ROUNDING.MULTIPLE(7.3, 0.25, 0, 1)       7.25
=ROUNDING.FORMAT_FIXED(1234.5, 1, 0, 1)   1234.5
=ROUNDING.DIVIDE_ROUNDED(22, 7, 0)        3
=ROUNDING.DECIMALS(1, 1.5, 0, 0)          #NUM! decimals: must be an integer from -2147483648 to 2147483647
=ROUNDING.DECIMALS(1.7E+308, -308, 3, 0)  #VALUE! round_decimals: the value does not fit
```

The source of the example:

```ts
import { readFile } from "node:fs/promises";
import * as wrapper from "../../wasm/js/index.js";
import { setEngine } from "../src/engine.ts";
import { decimals, divideRounded, figures, formatFixed, multiple } from "../src/functions.ts";

/** One cell: the formula as typed in Excel and the call that Excel makes for it. */
interface Cell {
  formula: string;
  run: () => number | string;
}

const CELLS: readonly Cell[] = [
  { formula: "=ROUNDING.DECIMALS(2.675, 2, 1, 0)", run: () => decimals(2.675, 2, 1, 0) },
  { formula: "=ROUNDING.FIGURES(123456.789, 3, 0, 1)", run: () => figures(123456.789, 3, 0, 1) },
  { formula: "=ROUNDING.MULTIPLE(7.3, 0.25, 0, 1)", run: () => multiple(7.3, 0.25, 0, 1) },
  { formula: "=ROUNDING.FORMAT_FIXED(1234.5, 1, 0, 1)", run: () => formatFixed(1234.5, 1, 0, 1) },
  { formula: "=ROUNDING.DIVIDE_ROUNDED(22, 7, 0)", run: () => divideRounded(22, 7, 0) },
  { formula: "=ROUNDING.DECIMALS(1, 1.5, 0, 0)", run: () => decimals(1, 1.5, 0, 0) },
  { formula: "=ROUNDING.DECIMALS(1.7E+308, -308, 3, 0)", run: () => decimals(1.7e308, -308, 3, 0) },
];

/** Show a value as a cell shows it: a number with 12 significant digits, text as it is. */
function show(value: number | string): string {
  return typeof value === "number" ? String(Number(value.toPrecision(12))) : value;
}

/** Run one cell: the shown value, or the error code and its hover message. */
function cell(c: Cell): string {
  try {
    return show(c.run());
  } catch (e) {
    return e instanceof Error ? e.message : String(e);
  }
}

const path = process.argv[2];
if (path === undefined) throw new Error("usage: node example.ts <wasm file>");
await wrapper.init(await readFile(path));
setEngine({ f64: wrapper });
const width = Math.max(...CELLS.map((c) => c.formula.length));
for (const c of CELLS) console.log(`${c.formula.padEnd(width)}  ${cell(c)}`);
```

Run it with `node --experimental-strip-types excel/examples/example.ts <wasm file>`.

## Technical notes

The add-in has no runtime dependency. The code is erasable TypeScript.

### Lint and tests

The gate runs these Excel steps: the `functions.json` check, `tsc --strict`, eslint and prettier,
the manifest check, the Node tests over the wasm module, and the add-in build.
The host tools are in a prefix. Install them once:

```text
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

A lint exception has one form, with a reason:

```text
// eslint-disable-next-line <rule> -- <reason>
```

The test `excel/tests/docs.test.ts` runs the example and compares its output with this document.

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
