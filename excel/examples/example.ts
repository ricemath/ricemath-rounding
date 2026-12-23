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
