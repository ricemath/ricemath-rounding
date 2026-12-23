import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import * as wrapper from "../../wasm/js/index.js";
import { engine, setEngine } from "../src/engine.ts";
import { decimals, figures } from "../src/functions.ts";

const MODES = ["halfEven", "halfUp", "halfDown", "up", "down", "ceiling", "floor"] as const;
const READINGS = ["exact", "shortest"] as const;

await test("engine() before setEngine throws", (): void => {
  assert.throws(() => engine(), /setEngine/);
});

await test("functions equal the wrapper bit for bit and map errors", async (): Promise<void> => {
  const path = process.env.RICEMATH_ROUNDING_WASM;
  assert.ok(path, "RICEMATH_ROUNDING_WASM must be set");
  await wrapper.init(await readFile(path));
  setEngine({ f64: wrapper });
  for (const x of [0.5, 1.005, -2.675, 123456.789, 1e-7, -0]) {
    MODES.forEach((mode, m): void => {
      READINGS.forEach((reading, r): void => {
        assert.ok(Object.is(decimals(x, 2, m, r), wrapper.roundDecimals(x, 2, mode, reading)));
        assert.ok(Object.is(figures(x, 3, m, r), wrapper.roundSignificant(x, 3, mode, reading)));
      });
    });
  }
  assert.throws(() => decimals(1, 1.5, 0, 0), /#NUM! decimals/);
  assert.throws(() => figures(1, -1, 0, 0), /#NUM! figures/);
  assert.throws(() => decimals(1, 1, 9, 0), /#NUM! mode/);
});
