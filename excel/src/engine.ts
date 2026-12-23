import type { Mode, Reading } from "../../wasm/js/index.js";

/** The `f64` side of the wasm wrapper that the custom functions use. */
export interface F64Side {
  roundDecimals(x: number, decimals: number, mode: Mode, reading: Reading): number;
  roundSignificant(x: number, figures: number, mode: Mode, reading: Reading): number;
  roundToMultiple(x: number, step: number, mode: Mode, reading: Reading): number;
  divideRounded(a: number, b: number, mode: Mode): bigint;
  writeFixed(x: number, decimals: number, mode: Mode, reading: Reading): string;
  writeScientific(x: number, decimals: number, mode: Mode, reading: Reading): string;
}

/** The engine: the wasm wrapper after `init`. */
export interface Engine {
  f64: F64Side;
}

/** The Excel error codes that the functions return. */
export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";

type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;

let current: Engine | null = null;
let makeError: ErrorFactory = (code, message) => new Error(`${code} ${message}`);

/** Set the engine. */
export function setEngine(next: Engine): void {
  current = next;
}

/** Return the engine. It throws before `setEngine`. */
export function engine(): Engine {
  if (current === null) throw new Error("engine is not set: call setEngine first");
  return current;
}

/** Set the factory of the Excel errors (the add-in passes `CustomFunctions.Error`). */
export function setErrorFactory(factory: ErrorFactory): void {
  makeError = factory;
}

interface RoundingLike {
  kind: string;
  argument: string;
  reason: string;
}

function isRoundingError(e: unknown): e is Error & RoundingLike {
  return (
    e instanceof Error &&
    e.name === "RoundingError" &&
    "kind" in e &&
    typeof e.kind === "string" &&
    "argument" in e &&
    typeof e.argument === "string" &&
    "reason" in e &&
    typeof e.reason === "string"
  );
}

/** Run a call. A rounding error becomes an Excel error; other exceptions pass. */
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (e) {
    if (!isRoundingError(e)) throw e;
    throw makeError(e.kind === "input" ? "#NUM!" : "#VALUE!", `${e.argument}: ${e.reason}`);
  }
}
