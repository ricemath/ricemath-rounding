// Existing fixture replay and package examples prove the plain API stays unchanged.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { test } from "node:test";

const binary = "target/wasm32-unknown-unknown/release/ricemath_rounding_wasm.wasm";

test("plain functions retain all fixture and fresh-point results", () => {
  const output = execFileSync(process.execPath, ["wasm/tests/replay.mjs", binary, "tests/fixtures/values.tsv"], { encoding: "utf8" });
  assert.match(output, /replayed \d+ fixture rows/);
  assert.match(output, /Rust input errors passed/);
  console.log(output.trimEnd());
});

test("packaged README examples show each number form and its output", () => {
  const output = execFileSync(process.execPath, ["wasm/tests/npm_page.mjs", binary], { encoding: "utf8" });
  assert.match(output, /npm page examples: all pass/);
  console.log(output.trimEnd());
});

test("Excel coverage accounts for forms that cells cannot carry", () => {
  const env = { ...process.env, RICEMATH_ROUNDING_WASM: new URL("../../" + binary, import.meta.url).pathname };
  // A child test runner must not inherit the parent runner's worker context.
  delete env.NODE_TEST_CONTEXT;
  const output = execFileSync(process.execPath, ["--experimental-strip-types", "--test", "excel/tests/replay.test.ts", "excel/tests/dispatch.test.ts", "excel/tests/docs.test.ts"], {
    encoding: "utf8",
    env,
  });
  assert.match(output, /# fail 0/);
  console.log(output.trimEnd());
});
