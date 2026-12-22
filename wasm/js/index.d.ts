/** A rounding mode. */
export type Mode = "halfEven" | "halfUp" | "halfDown" | "up" | "down" | "ceiling" | "floor";
/** Read the exact binary value, or its shortest decimal text. */
export type Reading = "exact" | "shortest";
/** The kind of a rounding error. */
export type ErrorKind = "input" | "length" | "overflow" | "internal";

/** The error of a rounding call. */
export class RoundingError extends Error {
  constructor(kind: ErrorKind, argument: string, reason: string);
  readonly kind: ErrorKind;
  /** The argument name, or the function name for an overflow. */
  readonly argument: string;
  readonly reason: string;
}

/** Load the wasm file. Call it once before any other function. */
export function init(
  source?: BufferSource | WebAssembly.Module | Response | Promise<Response>,
): Promise<void>;

type Rounder<A extends number> = {
  (x: number, argument: A, mode: Mode, reading: Reading): number;
  (x: Float64Array, argument: A, mode: Mode, reading: Reading): Float64Array;
  (x: Float32Array, argument: A, mode: Mode, reading: Reading): Float32Array;
  (x: number[], argument: A, mode: Mode, reading: Reading): number[];
};

/** Round to a number of decimal places. A negative count rounds left of the point. */
export const roundDecimals: Rounder<number>;
/** The f32 form of `roundDecimals`. */
export const roundDecimalsF32: Rounder<number>;
/** Round to a number of significant figures. */
export const roundSignificant: Rounder<number>;
/** The f32 form of `roundSignificant`. */
export const roundSignificantF32: Rounder<number>;
/** Round to a multiple of a step. */
export const roundToMultiple: Rounder<number>;
/** The f32 form of `roundToMultiple`. */
export const roundToMultipleF32: Rounder<number>;

/** Integer division with a rounding mode. */
export function divideRounded(a: bigint | number, b: bigint | number, mode: Mode): bigint;

/** Write a number as fixed decimal text. */
export function writeFixed(x: number, decimals: number, mode: Mode, reading: Reading): string;
/** The f32 form of `writeFixed`. */
export function writeFixedF32(x: number, decimals: number, mode: Mode, reading: Reading): string;
/** Write a number as scientific decimal text. */
export function writeScientific(x: number, decimals: number, mode: Mode, reading: Reading): string;
/** The f32 form of `writeScientific`. */
export function writeScientificF32(x: number, decimals: number, mode: Mode, reading: Reading): string;
