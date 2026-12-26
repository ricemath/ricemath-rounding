// Replay tests/fixtures/values.tsv under Node. Usage: node replay.mjs <wasm file> <values.tsv>
import { readFileSync } from "node:fs";
import * as r from "../js/index.js";

const [wasmPath, tsvPath] = process.argv.slice(2);
await r.init(readFileSync(wasmPath));

const camel = (s) => s.replace(/_(\w)/g, (_, c) => c.toUpperCase());
const rows = readFileSync(tsvPath, "utf8").split("\n").slice(2).filter(Boolean).map((l) => l.split("\t"));
const ROUND = { round_decimals: "roundDecimals", round_significant: "roundSignificant", round_to_multiple: "roundToMultiple" };
const kinds = new Set(["input", "length", "overflow", "internal"]);
let checked = 0;
let errors = 0;

function expectError(call, row) {
  try {
    call();
  } catch (e) {
    if (!(e instanceof r.RoundingError) || !kinds.has(e.kind) || !e.argument || !e.reason) throw e;
    errors += 1;
    return;
  }
  throw new Error(`no error for ${row.join("\t")}`);
}

for (const row of rows) {
  const [fn, argText, error, value] = row;
  const a = argText.split(";");
  let call;
  let check;
  if (fn in ROUND) {
    const f32 = a[0] === "f32";
    const name = ROUND[fn] + (f32 ? "F32" : "");
    call = () => r[name](Number(a[1]), Number(a[2]), camel(a[3]), a[4]);
    check = (got) => {
      const want = f32 ? Math.fround(Number(value)) : Number(value);
      if (!Object.is(got, want) && !(got === 0 && want === 0)) throw new Error(`${row.join("\t")} got ${got}`);
    };
  } else if (fn === "divide_rounded") {
    call = () => r.divideRounded(BigInt(a[0]), BigInt(a[1]), camel(a[2]));
    check = (got) => {
      if (got !== BigInt(value)) throw new Error(`${row.join("\t")} got ${got}`);
    };
  } else {
    const name = fn === "format_fixed" ? "writeFixed" : "writeScientific";
    call = () => r[name](Number(a[0]), Number(a[1]), camel(a[2]), a[3]);
    check = (got) => {
      if (got !== value) throw new Error(`${row.join("\t")} got ${got}`);
    };
  }
  if (error) expectError(call, row);
  else check(call());
  checked += 1;
}

// A bad argument names the argument and the reason, and memory is given back after it.
expectError(() => r.roundDecimals(Number.NaN, 2, "halfEven", "exact"), ["nan"]);
expectError(() => r.roundSignificant(1.5, -1, "halfEven", "exact"), ["figures"]);
expectError(() => r.roundDecimals(1.5, 2, "nope", "exact"), ["mode"]);
try {
  r.roundDecimals(Number.NaN, 2, "halfEven", "exact");
} catch (e) {
  if (e.argument !== "x") throw new Error(`argument is ${e.argument}`);
}
if (r.writeFixed(2.5, 0, "halfEven", "exact") !== "2") throw new Error("after error");
if (!(r.roundDecimals(new Float64Array([1.25, 2.5]), 1, "halfUp", "exact") instanceof Float64Array)) throw new Error("typed");

console.log(`replayed ${checked} fixture rows, ${errors} errors`);

// Fresh points are read from their generated path; no oracle value is copied.
const fresh = readFileSync(new URL("../../tests/sverif/generated/fresh_points.tsv", import.meta.url), "utf8")
  .trimEnd().split("\n").slice(2);
const surfaces = new Set();
for (const line of fresh) {
  const [fn, type, x, param, mode, reading, oracle] = line.split("\t");
  surfaces.add(`${fn}:${type}`);
  const name = (ROUND[fn] ?? camel(fn)) + (type === "f32" ? "F32" : "");
  const call = fn === "divide_rounded"
    ? () => r.divideRounded(BigInt(x), BigInt(param), camel(mode))
    : () => r[name](Number(x), Number(param), camel(mode), reading);
  if (oracle === "overflow") {
    exactError(call, "overflow", fn);
  } else {
    const want = fn.startsWith("write_") ? oracle
      : type === "i64" ? BigInt(oracle)
      : type === "f32" ? Math.fround(Number(oracle)) : Number(oracle);
    if (!Object.is(call(), want)) throw new Error(`fresh point: ${line}`);
  }
}
if (surfaces.size !== 11) throw new Error("missing fresh-point surface");

function exactError(call, kind, argument) {
  try {
    call();
  } catch (e) {
    if (!(e instanceof r.RoundingError) || e.kind !== kind || e.argument !== argument) throw e;
    return;
  }
  throw new Error(`expected ${kind}: ${argument}`);
}

// D3.1 to D3.8: replay the Rust input errors through both float sizes.
for (const suffix of ["", "F32"]) {
  for (const name of ["roundDecimals", "roundSignificant", "roundToMultiple", "writeFixed", "writeScientific"]) {
    for (const x of [NaN, Infinity, -Infinity]) {
      exactError(() => r[name + suffix](x, 1, "halfEven", "exact"), "input", "x");
    }
  }
  for (const d of [1101, -1101, -2147483648, 2147483647]) {
    exactError(() => r["roundDecimals" + suffix](1.5, d, "halfEven", "exact"), "input", "decimals");
  }
  exactError(() => r["roundSignificant" + suffix](1.5, 0, "halfEven", "exact"), "input", "figures");
  for (const step of [0, -1, NaN, Infinity, -Infinity]) {
    exactError(() => r["roundToMultiple" + suffix](1.5, step, "halfEven", "exact"), "input", "step");
  }
  for (const name of ["writeFixed", "writeScientific"]) {
    exactError(() => r[name + suffix](1.5, 1101, "halfEven", "exact"), "input", "decimals");
  }
}
exactError(() => r.divideRounded(7n, 0n, "halfEven"), "input", "b");
console.log(`replayed ${fresh.length} fresh points across ${surfaces.size} surfaces; Rust input errors passed`);
