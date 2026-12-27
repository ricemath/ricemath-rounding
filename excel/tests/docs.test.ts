import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

const ROOT = join(import.meta.dirname, "../..");
const DOC = readFileSync(join(ROOT, "docs/excel.md"), "utf8");
const SOURCE = readFileSync(join(ROOT, "excel/examples/example.ts"), "utf8");
const MARKER = "<!-- expected output of excel/examples/example.ts -->";

/** The text of the first fenced block with the given language after a position of the document. */
function block(language: string, from: number): string {
  const open = "```" + language + "\n";
  const start = DOC.indexOf(open, from);
  assert.ok(start >= 0, `the document has a ${language} block`);
  const end = DOC.indexOf("\n```", start + open.length);
  assert.ok(end >= 0, `the ${language} block is closed`);
  return DOC.slice(start + open.length, end + 1);
}

/** Run the example with the wasm module of the gate and return its lines. */
function runExample(): string[] {
  const wasm = process.env.RICEMATH_ROUNDING_WASM;
  assert.ok(wasm, "RICEMATH_ROUNDING_WASM must be set");
  const r = spawnSync(
    process.execPath,
    ["--experimental-strip-types", join(ROOT, "excel/examples/example.ts"), wasm],
    { encoding: "utf8" },
  );
  assert.equal(r.status, 0, r.stderr);
  return r.stdout.trimEnd().split("\n");
}

await test("the output block of the document equals the output of the example", (): void => {
  const marker = DOC.indexOf(MARKER);
  assert.ok(marker >= 0, "the document has the marker line");
  const want = block("text", marker).trimEnd().split("\n");
  const got = runExample();
  assert.ok(got.length >= 5, "the example prints at least 5 lines");
  for (let i = 0; i < Math.max(got.length, want.length); i += 1) {
    assert.equal(want[i], got[i], `output line ${String(i + 1)} differs from docs/excel.md`);
  }
});

await test("the ts block of the document equals the source of the example", (): void => {
  const marker = DOC.indexOf(MARKER);
  assert.equal(block("ts", marker), SOURCE);
});

await test("the document names every id of functions.json", (): void => {
  const meta = JSON.parse(readFileSync(join(ROOT, "excel/generated/functions.json"), "utf8")) as {
    functions: { id: string }[];
  };
  assert.ok(meta.functions.length > 0);
  for (const { id } of meta.functions) {
    assert.ok(DOC.includes(`ROUNDING.${id}`), `the document names ROUNDING.${id}`);
    assert.ok(DOC.includes(`### \`ROUNDING.${id}\``), `the document has a section for ${id}`);
  }
});

await test("the document has the sections, marks the steps done by hand and has no TODO", (): void => {
  for (const heading of [
    "## Functions",
    "## Errors",
    "## How it works",
    "## Build and sideload",
    "### Lint and tests",
    "## Example",
  ]) {
    assert.ok(DOC.includes(`\n${heading}\n`), `the document has ${heading}`);
  }
  assert.match(DOC, /by hand on your computer/i);
  assert.ok(!DOC.includes("TODO"));
});
