// @ts-check
// ES module for the ricemath-rounding wasm file. No binding generator.

/** @typedef {"halfEven"|"halfUp"|"halfDown"|"up"|"down"|"ceiling"|"floor"} Mode */
/** @typedef {"exact"|"shortest"} Reading */

const MODES = { halfEven: 0, halfUp: 1, halfDown: 2, up: 3, down: 4, ceiling: 5, floor: 6 };
const READINGS = { exact: 0, shortest: 1 };
const KINDS = /** @type {const} */ ({ 1: "input", 2: "length", 3: "overflow", 5: "internal" });

/** The error of a rounding call. It has the kind, the argument name and the reason. */
export class RoundingError extends Error {
  /**
   * @param {"input"|"length"|"overflow"|"internal"} kind
   * @param {string} argument
   * @param {string} reason
   */
  constructor(kind, argument, reason) {
    super(`${argument}: ${reason}`);
    this.name = "RoundingError";
    this.kind = kind;
    this.argument = argument;
    this.reason = reason;
  }
}

/** @type {any} */
let wasm = null;

/**
 * Load the wasm file. Call it once, before any other function.
 * @param {BufferSource|WebAssembly.Module|Response|Promise<Response>} [source]
 *   The wasm bytes, a module, or a response. With no argument the file next to this module is fetched.
 * @returns {Promise<void>}
 */
export async function init(source) {
  if (wasm) return;
  const input = source ?? fetch(new URL("./ricemath_rounding.wasm", import.meta.url));
  const resolved = await input;
  if (resolved instanceof WebAssembly.Module) {
    wasm = (await WebAssembly.instantiate(resolved, {})).exports;
  } else if (typeof Response !== "undefined" && resolved instanceof Response) {
    wasm = (await WebAssembly.instantiate(await resolved.arrayBuffer(), {})).instance.exports;
  } else {
    wasm = (await WebAssembly.instantiate(/** @type {BufferSource} */ (resolved), {})).instance.exports;
  }
}

function api() {
  if (!wasm) throw new RoundingError("internal", "init", "call init() first");
  return wasm;
}

/** @param {number} ptr @param {number} len */
function read(ptr, len) {
  return new TextDecoder().decode(new Uint8Array(api().memory.buffer, ptr, len));
}

/** @param {string} argument @param {number} value @param {number} lo @param {number} hi */
function integer(argument, value, lo, hi) {
  if (typeof value !== "number" || !Number.isInteger(value) || value < lo || value > hi) {
    throw new RoundingError("input", argument, `must be an integer from ${lo} to ${hi}`);
  }
  return value;
}

/** @param {string} argument @param {number} value */
function float(argument, value) {
  if (typeof value !== "number") throw new RoundingError("input", argument, "must be a number");
  return value;
}

/** @param {string} name */
function modeCode(name) {
  const code = Object.hasOwn(MODES, name) ? MODES[/** @type {Mode} */ (name)] : undefined;
  if (code === undefined) throw new RoundingError("input", "mode", "must be a mode name");
  return code;
}

/** @param {string} name */
function readingCode(name) {
  const code = Object.hasOwn(READINGS, name) ? READINGS[/** @type {Reading} */ (name)] : undefined;
  if (code === undefined) throw new RoundingError("input", "reading", "must be exact or shortest");
  return code;
}

/** Throw the error of the last call, if any. Always release the memory. */
function finish() {
  const w = api();
  const kind = w.rm_error_kind();
  try {
    if (kind !== 0) {
      throw new RoundingError(
        KINDS[/** @type {1|2|3|5} */ (kind)] ?? "internal",
        read(w.rm_error_argument_ptr(), w.rm_error_argument_len()),
        read(w.rm_error_reason_ptr(), w.rm_error_reason_len()),
      );
    }
  } finally {
    w.rm_release();
  }
}

/**
 * @param {string} name the wasm export
 * @param {(x: number) => number} cast
 * @param {Array<[string, number, number]|[string, null]>} checks
 */
function scalarFunction(name, cast, checks) {
  /** @param {number} x @param {number} a @param {Mode} mode @param {Reading} reading */
  return (x, a, mode, reading) => {
    const w = api();
    const args = [cast(float("x", x))];
    const [label, lo, hi] = checks[0];
    args.push(lo === null ? float(label, a) : integer(label, a, lo, /** @type {number} */ (hi)));
    const value = w[name](...args, modeCode(mode), readingCode(reading));
    finish();
    return value;
  };
}

const same = (/** @type {number} */ x) => x;
const f32 = Math.fround;
const I32 = [-2147483648, 2147483647];
const U32 = [0, 4294967295];

/**
 * Apply a function to a number, an array or a typed array.
 * @template {number|ArrayLike<number>} T
 * @param {T} x
 * @param {(v: number) => number} f
 * @returns {T extends number ? number : T extends Float32Array ? Float32Array : T extends Float64Array ? Float64Array : number[]}
 */
function each(x, f) {
  if (typeof x === "number") return /** @type {any} */ (f(x));
  if (x instanceof Float64Array) return /** @type {any} */ (x.map(f));
  if (x instanceof Float32Array) return /** @type {any} */ (x.map(f));
  return /** @type {any} */ (Array.from(/** @type {ArrayLike<number>} */ (x), f));
}

/** @param {string} name @param {number[]} range @param {string} label @param {boolean} single */
function rounder(name, range, label, single) {
  const cast = single ? f32 : same;
  /** @param {any} x @param {number} a @param {Mode} mode @param {Reading} reading */
  return (x, a, mode, reading) => {
    const w = api();
    const arg = range.length ? integer(label, a, /** @type {number} */ (range[0]), /** @type {number} */ (range[1])) : float(label, a);
    const m = modeCode(mode);
    const r = readingCode(reading);
    return each(x, (v) => {
      const value = w[name](cast(float("x", v)), single && !range.length ? f32(arg) : arg, m, r);
      finish();
      return value;
    });
  };
}

/** Round to a number of decimal places. A negative count rounds left of the point. */
export const roundDecimals = rounder("rm_round_decimals", I32, "decimals", false);
/** The f32 form of `roundDecimals`. */
export const roundDecimalsF32 = rounder("rm_round_decimals_f32", I32, "decimals", true);
/** Round to a number of significant figures. */
export const roundSignificant = rounder("rm_round_significant", U32, "figures", false);
/** The f32 form of `roundSignificant`. */
export const roundSignificantF32 = rounder("rm_round_significant_f32", U32, "figures", true);
/** Round to a multiple of a step. */
export const roundToMultiple = rounder("rm_round_to_multiple", [], "step", false);
/** The f32 form of `roundToMultiple`. */
export const roundToMultipleF32 = rounder("rm_round_to_multiple_f32", [], "step", true);

const I64_MIN = -(2n ** 63n);
const I64_MAX = 2n ** 63n - 1n;

/** @param {string} argument @param {bigint|number} value */
function int64(argument, value) {
  if (typeof value === "number" && Number.isSafeInteger(value)) return BigInt(value);
  if (typeof value === "bigint" && value >= I64_MIN && value <= I64_MAX) return value;
  throw new RoundingError("input", argument, "must be a bigint in the i64 range");
}

/**
 * Integer division with a rounding mode.
 * @param {bigint|number} a
 * @param {bigint|number} b
 * @param {Mode} mode
 * @returns {bigint}
 */
export function divideRounded(a, b, mode) {
  const w = api();
  const value = w.rm_divide_rounded(int64("a", a), int64("b", b), modeCode(mode));
  finish();
  return value;
}

/** @param {string} name */
function writer(name) {
  /** @param {number} x @param {number} decimals @param {Mode} mode @param {Reading} reading */
  return (x, decimals, mode, reading) => {
    const w = api();
    const d = integer("decimals", decimals, U32[0] ?? 0, U32[1] ?? 0);
    const status = w[name](float("x", x), d, modeCode(mode), readingCode(reading));
    if (status !== 0) {
      finish();
    }
    try {
      return read(w.rm_text_ptr(), w.rm_text_len());
    } finally {
      w.rm_release();
    }
  };
}

/** Write a number as fixed decimal text. */
export const writeFixed = writer("rm_write_fixed");
/** Write a number as scientific decimal text. */
export const writeScientific = writer("rm_write_scientific");
