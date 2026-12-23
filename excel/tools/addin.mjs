// Add-in tool: functions.json from the JSDoc, manifest check, and the build.
// Standard library only. Commands:
//   functions-json [--check] [--root <dir>]
//   check-manifest [--root <dir>]
//   build <out> [--root <dir>]
import { spawnSync } from "node:child_process";
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  writeFileSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const DEFAULT_ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const WASM_NAME = "ricemath_rounding_wasm.wasm";
const BUILT_WASM = `target/wasm32-unknown-unknown/release/${WASM_NAME}`;
const URL_PREFIX = "https://localhost:3000/";
/** Files that the build writes below the output folder; every manifest URL must name one. */
const BUILD_FILES = [
  "excel/src/functions.html",
  "excel/src/register.js",
  `excel/src/${WASM_NAME}`,
  "excel/generated/functions.json",
];

function fail(message) {
  process.stderr.write(`FAILED: ${message}\n`);
  process.exit(1);
}

/** Map a TypeScript type name to a metadata type. */
function metaType(tsType, where) {
  if (tsType === "number") return "number";
  if (tsType === "string") return "string";
  if (tsType === "boolean") return "boolean";
  return fail(`${where}: type ${tsType} has no metadata type`);
}

/** Parse the @customfunction blocks of one source text. */
export function parseFunctions(text, file) {
  const found = [];
  const re =
    /\/\*\*((?:(?!\*\/)[\s\S])*)\*\/\s*export function (\w+)\s*\(([\s\S]*?)\)\s*:\s*(\w+)\s*\{/g;
  for (const m of text.matchAll(re)) {
    const body = (m[1] ?? "").split("\n").map((l) => l.replace(/^\s*\* ?/, "").trimEnd());
    const tagAt = body.findIndex((l) => l.startsWith("@"));
    const description = body
      .slice(0, tagAt < 0 ? body.length : tagAt)
      .join(" ")
      .trim();
    const tags = [];
    for (const line of body.slice(tagAt < 0 ? body.length : tagAt)) {
      if (line.startsWith("@")) tags.push(line);
      else if (tags.length > 0 && line !== "") tags[tags.length - 1] += ` ${line}`;
    }
    const cf = tags.find((t) => t.startsWith("@customfunction"));
    if (cf === undefined) continue;
    const name = cf.slice("@customfunction".length).trim().split(/\s+/)[0];
    if (name === undefined || name === "") fail(`${file}: @customfunction without a name`);
    if (description === "") fail(`${name}: the block has no description`);
    const docs = new Map();
    for (const t of tags) {
      const p = /^@param\s+(\w+)\s*(.*)$/.exec(t);
      if (p !== null) docs.set(p[1], (p[2] ?? "").trim());
    }
    const parameters = (m[3] ?? "")
      .split(",")
      .map((s) => s.trim())
      .filter((s) => s !== "")
      .map((s) => {
        const [pname, ptype] = s.split(":").map((v) => v.trim());
        const doc = docs.get(pname);
        if (doc === undefined || doc === "") fail(`${name}: @param ${pname} has no text`);
        return {
          name: pname,
          description: doc,
          type: metaType(ptype, `${name}.${pname}`),
          dimensionality: "scalar",
        };
      });
    found.push({
      id: name,
      name,
      description,
      parameters,
      result: { type: metaType(m[4], `${name} result`), dimensionality: "scalar" },
    });
  }
  return found;
}

function renderFunctions(root) {
  const dir = join(root, "excel/src");
  const all = [];
  for (const f of readdirSync(dir)
    .filter((n) => n.endsWith(".ts"))
    .sort()) {
    all.push(...parseFunctions(readFileSync(join(dir, f), "utf8"), f));
  }
  return `${JSON.stringify({ functions: all }, null, 2)}\n`;
}

function functionsJson(root, check) {
  const text = renderFunctions(root);
  const target = join(root, "excel/generated/functions.json");
  if (!check) {
    mkdirSync(dirname(target), { recursive: true });
    writeFileSync(target, text);
    return;
  }
  const have = existsSync(target) ? readFileSync(target, "utf8") : "";
  const a = have.split("\n");
  const b = text.split("\n");
  for (let i = 0; i < Math.max(a.length, b.length); i += 1) {
    if (a[i] !== b[i]) {
      const fn = [...b.slice(0, i + 1)].reverse().find((l) => /^ {6}"name": /.test(l));
      const owner = fn === undefined ? "" : ` (function ${fn.replace(/^.*: "|",?$/g, "")})`;
      fail(
        `excel/generated/functions.json differs at line ${String(i + 1)}${owner}:\n` +
          `  file:     ${a[i] ?? "<end>"}\n  expected: ${b[i] ?? "<end>"}`,
      );
    }
  }
}

function checkWellFormed(xml) {
  const stack = [];
  const re = /<(\/?)([A-Za-z][\w:.-]*)((?:"[^"]*"|'[^']*'|[^>"'])*?)(\/?)>/g;
  const stripped = xml.replace(/<!--[\s\S]*?-->/g, "").replace(/<\?[\s\S]*?\?>/g, "");
  for (const m of stripped.matchAll(re)) {
    if (m[4] === "/") continue;
    if (m[1] === "/") {
      if (stack.pop() !== m[2]) fail(`manifest: unbalanced tag </${m[2]}>`);
    } else stack.push(m[2]);
  }
  if (stack.length > 0) fail(`manifest: unclosed tag <${stack.at(-1)}>`);
  return stripped;
}

function checkManifest(root) {
  const path = join(root, "excel/manifest.xml");
  if (!existsSync(path)) fail("excel/manifest.xml does not exist");
  const xml = checkWellFormed(readFileSync(path, "utf8"));
  const guid =
    /<Id>([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12})<\/Id>/;
  if (!guid.test(xml)) fail("manifest: Id is not a GUID");
  const ns = /<bt:String id="Functions\.Namespace" DefaultValue="([^"]*)"/.exec(xml);
  if (ns?.[1] !== "ROUNDING") fail(`manifest: namespace is ${ns?.[1] ?? "missing"}, not ROUNDING`);
  const pkg = JSON.parse(readFileSync(join(root, "excel/package.json"), "utf8"));
  const ver = /<Version>([^<]*)<\/Version>/.exec(xml);
  if (ver?.[1] !== `${pkg.version}.0`) {
    fail(`manifest: Version ${ver?.[1] ?? "missing"} is not ${pkg.version}.0`);
  }
  for (const m of xml.matchAll(/<bt:Url\b[^>]*DefaultValue="([^"]*)"/g)) {
    const url = m[1] ?? "";
    const rel = url.startsWith(URL_PREFIX) ? url.slice(URL_PREFIX.length) : null;
    if (rel === null || !BUILD_FILES.includes(rel)) {
      fail(`manifest: resource ${url} is not a file that the build writes`);
    }
  }
}

function run(cmd, args, cwd) {
  const r = spawnSync(cmd, args, { cwd, stdio: "inherit" });
  if (r.error !== undefined) fail(`${cmd} cannot run: ${r.error.message}`);
  if (r.status !== 0) fail(`${cmd} exited with ${String(r.status)}`);
}

function copyTo(root, rel, out, destRel = rel) {
  const dest = join(out, destRel);
  mkdirSync(dirname(dest), { recursive: true });
  copyFileSync(join(root, rel), dest);
}

function build(root, out) {
  checkManifest(root);
  functionsJson(root, true);
  run(
    "tsc",
    ["-p", "excel/tsconfig.json", "--noEmit", "false", "--outDir", out, "--rootDir", root],
    root,
  );
  copyTo(root, "wasm/js/index.js", out);
  copyTo(root, "excel/src/functions.html", out);
  copyTo(root, "excel/generated/functions.json", out);
  copyTo(root, "excel/manifest.xml", out);
  if (existsSync(join(root, BUILT_WASM))) {
    copyTo(root, BUILT_WASM, out, `excel/src/${WASM_NAME}`);
  } else {
    process.stdout.write(`SKIPPED: ${BUILT_WASM} is not built; the module is not copied\n`);
  }
  for (const rel of BUILD_FILES) {
    if (rel.endsWith(".wasm")) continue;
    if (!existsSync(join(out, rel))) fail(`build did not write ${rel}`);
  }
}

function main(argv) {
  const rootAt = argv.indexOf("--root");
  const root = rootAt < 0 ? DEFAULT_ROOT : resolve(argv[rootAt + 1] ?? "");
  const args = rootAt < 0 ? argv : argv.filter((_, i) => i !== rootAt && i !== rootAt + 1);
  const [cmd, arg] = args;
  if (cmd === "functions-json") functionsJson(root, arg === "--check");
  else if (cmd === "check-manifest") checkManifest(root);
  else if (cmd === "build" && arg !== undefined) build(root, resolve(arg));
  else fail("usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main(process.argv.slice(2));
