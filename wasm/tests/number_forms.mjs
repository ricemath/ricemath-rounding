// Given the number-form list, every supported form has a type and a working call.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import * as r from "../js/index.js";

await r.init(readFileSync(process.argv[2] ?? "target/wasm32-unknown-unknown/release/ricemath_rounding_wasm.wasm"));
const table = readFileSync(new URL("../../docs/number-forms.tsv", import.meta.url), "utf8").trimEnd().split("\n");
const columns = table.shift().split("\t");
const types = readFileSync(new URL("../js/index.d.ts", import.meta.url), "utf8");
const page = readFileSync(new URL("../js/README.md", import.meta.url), "utf8");
const camel = (s) => s.replace(/_(\w)/g, (_, c) => c.toUpperCase());

for (const line of table) {
  const row = Object.fromEntries(line.split("\t").map((v, i) => [columns[i], v]));
  const name = camel(row.function);
  for (const [column, suffix] of [["f32", "F32"], ["ratio", "Ratio"], ["integer", "I64"]]) {
    if (row[column] === "-") continue;
    test(`${row.function} ${column}: table example and coverage`, () => {
      const form = name + suffix;
      if (!(form in r)) {
        assert.ok(page.split("\n").some((entry) => entry.startsWith("- `" + form + "`: ") && entry.length > form.length + 8), `missing form or reason: ${form}`);
        return;
      }
      assert.ok(types.includes(`const ${form}:`), `missing type: ${form}`);
      const args = row.example.replace(/, &mut .*$/, "").split(", ").map((v) => {
        if (v.startsWith("Mode::")) return camel(v.slice(6).replace(/^[A-Z]/, (c) => c.toLowerCase()));
        if (v.startsWith("Reading::")) return v.slice(9).toLowerCase();
        return Number(v);
      });
      if (column === "f32") {
        const input = Math.fround(args[0]);
        if (name === "roundToMultiple") args[1] = Math.fround(args[1]);
        const plain = r[name](input, ...args.slice(1));
        assert.equal(r[form](...args), typeof plain === "number" ? Math.fround(plain) : plain);
      } else {
        const exact = args.slice();
        exact[0] = { num: BigInt(args[0] * 2), den: 2n };
        exact[1] = { num: BigInt(args[1] * 2), den: 2n };
        if (column === "ratio") assert.equal(r[form](...exact), r[name](...args));
        else assert.equal(r[form](15n, 1n, ...args.slice(2)), r[name](15, 1, ...args.slice(2)));
      }
    });
  }
}

test("rounded ratios reject inexact integers and invalid denominators", () => {
  const call = (x, step = 1n) => r.roundToMultipleRatio(x, step, "floor", "exact");
  assert.throws(() => call(2n ** 53n + 1n), r.RoundingError);
  assert.throws(() => call(1n, 2n ** 53n + 1n), r.RoundingError);
  assert.throws(() => call({ num: 1n, den: 0n }), r.RoundingError);
  assert.throws(() => call(2n ** 63n), r.RoundingError);
  assert.throws(() => call({ num: 1n, den: 2n ** 63n }), r.RoundingError);
  assert.equal(call(2n ** 53n), Number(2n ** 53n));
  // The exact quotient is an integer; converting the numerator first loses it.
  assert.equal(call({ num: 2n ** 53n + 1n, den: 3n }), Number((2n ** 53n + 1n) / 3n));
  assert.equal(call({ num: -15n, den: -2n }), 7);
  assert.throws(() => call({ num: 1, den: 2n }), r.RoundingError);
  assert.throws(() => call(1), r.RoundingError);
  assert.throws(() => r.roundToMultipleI64({ num: 1n, den: 2n }, 1n, "floor", "exact"), r.RoundingError);
  assert.equal(call(3n, { num: 1n, den: 2n }), 3);
  assert.equal(call({ num: 15n, den: 2n }), 7);
});

test("F32 rejects a value above its range and keeps array shapes", () => {
  assert.throws(() => r.roundToMultipleF32(Number.MAX_VALUE, 1, "floor", "exact"), r.RoundingError);
  for (const x of [[1.25], new Float32Array([1.25]), new Float64Array([1.25])]) {
    const result = r.roundDecimalsF32(x, 1, "halfUp", "exact");
    assert.equal(result.constructor, x.constructor);
    assert.equal(result[0], Math.fround(1.3));
  }
});


test("I64 validates both signed 64-bit inputs without loss", () => {
  const call = (x, step = 1n) => r.roundToMultipleI64(x, step, "halfEven", "exact");
  for (const invalid of [2n ** 53n + 1n, -(2n ** 53n + 1n), 2n ** 63n, -(2n ** 63n) - 1n, 1]) {
    assert.throws(() => call(invalid), r.RoundingError);
    assert.throws(() => call(1n, invalid), r.RoundingError);
  }
  assert.throws(() => call(1n, 0n), r.RoundingError);
  assert.equal(call(-15n, 2n), r.roundToMultiple(-15, 2, "halfEven", "exact"));
});
