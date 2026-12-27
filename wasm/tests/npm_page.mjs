// npm page test: each Node example of wasm/js/README.md runs unchanged after npm install.
// Run: node wasm/tests/npm_page.mjs <path to ricemath_rounding_wasm.wasm>
// It packs the package with npm pack (offline, in a temporary folder), installs the
// tarball into an empty folder, writes each JavaScript example to a file there, starts it
// with node and compares its output with the output block after it. An example for web
// pages (the line before it says "browser" or "web page") is not started; the count is printed.
import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';

const root = resolve(import.meta.dirname, '../..');
const wasmPath = process.argv[2];
if (!wasmPath) throw new Error('usage: node wasm/tests/npm_page.mjs <wasm file>');

const dir = mkdtempSync(join(tmpdir(), 'rounding-npm-page-'));
const env = { ...process.env, npm_config_cache: join(dir, 'npm-cache') };

// Stage the package from the page's folder, with the built wasm file and the licences.
const stage = join(dir, 'stage');
mkdirSync(stage);
for (const f of ['index.js', 'index.d.ts', 'package.json', 'README.md']) {
  copyFileSync(resolve(root, 'wasm/js', f), join(stage, f));
}
copyFileSync(wasmPath, join(stage, 'ricemath_rounding.wasm'));
for (const f of ['LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) copyFileSync(resolve(root, f), join(stage, f));

execFileSync('npm', ['pack', '--pack-destination', dir, '--offline'], { cwd: stage, env, stdio: 'pipe' });
const tarball = readdirSync(dir).find((f) => f.endsWith('.tgz'));
if (!tarball) throw new Error('npm pack made no tarball');

// An empty folder with the package installed the way a user installs it.
const app = join(dir, 'app');
mkdirSync(app);
writeFileSync(join(app, 'package.json'), '{"name":"example-app","private":true,"type":"module"}\n');
execFileSync('npm', ['install', '--offline', '--no-audit', '--no-fund', join(dir, tarball)], { cwd: app, env, stdio: 'pipe' });

// Read the JavaScript examples and the output block after each one.
const page = readFileSync(resolve(root, 'wasm/js/README.md'), 'utf8');
const lines = page.split('\n');
const examples = [];
let skippedWeb = 0;
for (let i = 0; i < lines.length; i++) {
  if (lines[i] !== '```js') continue;
  let end = i + 1;
  while (end < lines.length && lines[end] !== '```') end++;
  const code = lines.slice(i + 1, end).join('\n') + '\n';
  let before = i - 1;
  while (before >= 0 && lines[before].trim() === '') before--;
  const prev = before >= 0 ? lines[before].toLowerCase() : '';
  if (prev.includes('browser') || prev.includes('web page')) {
    skippedWeb++;
    i = end;
    continue;
  }
  let out = end + 1;
  while (out < lines.length && lines[out] !== '```text') out++;
  let outEnd = out + 1;
  while (outEnd < lines.length && lines[outEnd] !== '```') outEnd++;
  const expected = lines.slice(out + 1, outEnd).join('\n');
  examples.push({ code, expected, line: i + 1 });
  i = end;
}

if (examples.length === 0) throw new Error('no Node example found on the page');

let failures = 0;
examples.forEach((ex, n) => {
  const file = join(app, `example-${n + 1}.mjs`);
  writeFileSync(file, ex.code);
  let actual;
  try {
    actual = execFileSync(process.execPath, [file], { cwd: app, env, stdio: 'pipe', encoding: 'utf8' });
  } catch (e) {
    failures++;
    console.error(`example at README line ${ex.line} failed to run:\n${e.stderr || e.message}`);
    return;
  }
  if (actual.trimEnd() !== ex.expected.trimEnd()) {
    failures++;
    console.error(`example at README line ${ex.line} prints other output.\nexpected:\n${ex.expected}\nactual:\n${actual}`);
  }
});

console.log(`npm page examples: ${examples.length} started, ${skippedWeb} web-page example(s) not started`);
if (failures > 0) {
  console.error(`npm page examples: ${failures} failed`);
  process.exit(1);
}
console.log('npm page examples: all pass');
