import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

const TOOL = join(import.meta.dirname, "../tools/addin.mjs");
const EXCEL = join(import.meta.dirname, "..");

/** Copy the parts of `excel/` that the tool reads into a scratch root. */
function scratch(): string {
  const root = mkdtempSync(join(tmpdir(), "addin-"));
  for (const part of ["src", "generated", "manifest.xml", "package.json"]) {
    cpSync(join(EXCEL, part), join(root, "excel", part), { recursive: true });
  }
  return root;
}

function tool(root: string, ...args: string[]): { status: number | null; output: string } {
  const r = spawnSync("node", [TOOL, ...args, "--root", root], { encoding: "utf8" });
  return { status: r.status, output: r.stdout + r.stderr };
}

function edit(file: string, from: string, to: string): void {
  const text = readFileSync(file, "utf8");
  assert.ok(text.includes(from), `${from} is in ${file}`);
  writeFileSync(file, text.replace(from, to));
}

interface Metadata {
  functions: { id: string }[];
}

await test("functions.json holds 6 functions and the check passes", () => {
  const root = scratch();
  assert.equal(tool(root, "functions-json", "--check").status, 0);
  const meta = JSON.parse(
    readFileSync(join(EXCEL, "generated/functions.json"), "utf8"),
  ) as Metadata;
  assert.equal(meta.functions.length, 6);
});

await test("one changed @param makes --check fail and name the function", () => {
  const root = scratch();
  edit(join(root, "excel/src/functions.ts"), "The step, a finite", "The stride, a finite");
  const r = tool(root, "functions-json", "--check");
  assert.notEqual(r.status, 0);
  assert.match(r.output, /MULTIPLE/);
});

await test("a @param without text fails and names the function", () => {
  const root = scratch();
  edit(join(root, "excel/src/functions.ts"), "@param b The divisor,", "@param b");
  edit(
    join(root, "excel/src/functions.ts"),
    "a whole number from -9007199254740991 to 9007199254740991, not zero.",
    "",
  );
  const r = tool(root, "functions-json", "--check");
  assert.notEqual(r.status, 0);
  assert.match(r.output, /DIVIDE_ROUNDED/);
});

await test("the manifest passes, and a wrong namespace or a missing resource fails", () => {
  const root = scratch();
  assert.equal(tool(root, "check-manifest").status, 0);
  const manifest = join(root, "excel/manifest.xml");
  edit(manifest, 'DefaultValue="ROUNDING"', 'DefaultValue="OTHER"');
  assert.notEqual(tool(root, "check-manifest").status, 0);
  const second = scratch();
  edit(join(second, "excel/manifest.xml"), "excel/src/register.js", "excel/src/missing.js");
  const r = tool(second, "check-manifest");
  assert.notEqual(r.status, 0);
  assert.match(r.output, /missing\.js/);
});

await test("the map of register.ts holds every id of functions.json and no other", () => {
  const meta = JSON.parse(
    readFileSync(join(EXCEL, "generated/functions.json"), "utf8"),
  ) as Metadata;
  const source = readFileSync(join(EXCEL, "src/register.ts"), "utf8");
  const block = /unknown> = \{([^}]*)\}/.exec(source)?.[1] ?? "";
  const ids = [...block.matchAll(/^\s*([A-Z_]+):/gm)].map((m) => m[1]);
  assert.deepEqual(ids.sort(), meta.functions.map((f) => f.id).sort());
});
