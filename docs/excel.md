# Excel add-in

**Languages:** [Rust](https://github.com/ricemath/ricemath-rounding/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-rounding/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-rounding/blob/main/python/ <<cut 1273 chars by kit>>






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

This is the first version of the document.
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 5498 bytes)
