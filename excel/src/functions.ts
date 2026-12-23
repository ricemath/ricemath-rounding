import type { Mode, Reading } from "../../wasm/js/index.js";
import { call, engine } from "./engine.ts";

const MODES: readonly Mode[] = ["halfEven", "halfUp", "halfDown", "up", "down", "ceiling", "floor"];
const READINGS: readonly Reading[] = ["exact", "shortest"];

class InputError extends Error {
  readonly kind = "input";
  readonly argument: string;
  readonly reason: string;
  constructor(argument: string, reason: string) {
    super(`${argument}: ${reason}`);
    this.name = "RoundingError";
    this.argument = argument;
    this.reason = reason;
  }
}

function pick<T>(table: readonly T[], code: number, name: string): T {
  const value = Number.isInteger(code) ? table[code] : undefined;
  if (value === undefined) {
    throw new InputError(name, `must be a code from 0 to ${String(table.length - 1)}`);
  }
  return value;
}

/**
 * Round to a number of decimal places.
 * @customfunction DECIMALS
 * @param x The number to round (any finite double).
 * @param decimals Decimal places, a whole number from -2147483648 to 2147483647.
 * @param mode Mode code: 0 halfEven, 1 halfUp, 2 halfDown, 3 up, 4 down, 5 ceiling, 6 floor.
 * @param reading Reading code: 0 exact binary value, 1 shortest decimal text.
 * @returns The rounded number, in the unit of x.
 */
export function decimals(x: number, decimals: number, mode: number, reading: number): number {
  return call(() =>
    engine().f64.roundDecimals(
      x,
      decimals,
      pick(MODES, mode, "mode"),
      pick(READINGS, reading, "reading"),
    ),
  );
}

/**
 * Round to a number of significant figures.
 * @customfunction FIGURES
 * @param x The number to round (any finite double).
 * @param figures Significant figures, a whole number from 0 to 4294967295.
 * @param mode Mode code: 0 halfEven, 1 halfUp, 2 halfDown, 3 up, 4 down, 5 ceiling, 6 floor.
 * @param reading Reading code: 0 exact binary value, 1 shortest decimal text.
 * @returns The rounded number, in the unit of x.
 */
export function figures(x: number, figures: number, mode: number, reading: number): number {
  return call(() =>
    engine().f64.roundSignificant(
      x,
      figures,
      pick(MODES, mode, "mode"),
      pick(READINGS, reading, "reading"),
    ),
  );
}

/**
 * Write a number as fixed decimal text.
 * @customfunction FORMAT_FIXED
 * @param x The number to write (any finite double).
 * @param decimals Decimal places, a whole number from 0 to 4294967295.
 * @param mode Mode code: 0 halfEven, 1 halfUp, 2 halfDown, 3 up, 4 down, 5 ceiling, 6 floor.
 * @param reading Reading code: 0 exact binary value, 1 shortest decimal text.
 * @returns The decimal text, in the unit of x.
 */
export function formatFixed(x: number, decimals: number, mode: number, reading: number): string {
  return call(() =>
    engine().f64.writeFixed(
      x,
      decimals,
      pick(MODES, mode, "mode"),
      pick(READINGS, reading, "reading"),
    ),
  );
}

/**
 * Write a number as scientific decimal text.
 * @customfunction FORMAT_SCIENTIFIC
 * @param x The number to write (any finite double).
 * @param decimals Decimal places of the mantissa, a whole number from 0 to 4294967295.
 * @param mode Mode code: 0 halfEven, 1 halfUp, 2 halfDown, 3 up, 4 down, 5 ceiling, 6 floor.
 * @param reading Reading code: 0 exact binary value, 1 shortest decimal text.
 * @returns The decimal text, in the unit of x.
 */
export function formatScientific(
  x: number,
  decimals: number,
  mode: number,
  reading: number,
): string {
  return call(() =>
    engine().f64.writeScientific(
      x,
      decimals,
      pick(MODES, mode, "mode"),
      pick(READINGS, reading, "reading"),
    ),
  );
}

/**
 * Round to a multiple of a step.
 * @customfunction MULTIPLE
 * @param x The number to round (any finite double).
 * @param step The step, a finite double that is not zero, in the unit of x.
 * @param mode Mode code: 0 halfEven, 1 halfUp, 2 halfDown, 3 up, 4 down, 5 ceiling, 6 floor.
 * @param reading Reading code: 0 exact binary value, 1 shortest decimal text.
 * @returns The rounded number, in the unit of x.
 */
export function multiple(x: number, step: number, mode: number, reading: number): number {
  return call(() =>
    engine().f64.roundToMultiple(
      x,
      step,
      pick(MODES, mode, "mode"),
      pick(READINGS, reading, "reading"),
    ),
  );
}

/**
 * Divide two whole numbers and round the quotient.
 * @customfunction DIVIDE_ROUNDED
 * @param a The dividend, a whole number from -9007199254740991 to 9007199254740991.
 * @param b The divisor, a whole number from -9007199254740991 to 9007199254740991, not zero.
 * @param mode Mode code: 0 halfEven, 1 halfUp, 2 halfDown, 3 up, 4 down, 5 ceiling, 6 floor.
 * @returns The rounded quotient as digit text.
 */
export function divideRounded(a: number, b: number, mode: number): string {
  return call(() =>
    engine()
      .f64.divideRounded(a, b, pick(MODES, mode, "mode"))
      .toString(),
  );
}
