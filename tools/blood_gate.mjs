// Native package rules and fresh offline Blood execution. No stored test results.
import { cpSync, readFileSync, readdirSync, rmSync, mkdirSync, writeFileSync } from 'node:fs';
import { resolve, join, relative } from 'node:path';
import { pathToFileURL } from 'node:url';
import { spawnSync } from 'node:child_process';

const math = new Set('exp exp2 expm1 ln log1p log2 log10 pow sin cos sin_cos tan asin acos atan atan2 sinh cosh tanh cbrt hypot erf erfc'.split(' '));

// Preserve string tokens, discard comments, and support nested block comments.
function tokens(text) {
  const out = [];
  for (let i = 0; i < text.length;) {
    if (/\s/.test(text[i])) { i++; continue; }
    if (text.startsWith('//', i)) {
      const end = text.indexOf('\n', i);
      i = end < 0 ? text.length : end + 1;
    } else if (text.startsWith('/*', i)) {
      i += 2;
      let depth = 1;
      while (depth && i < text.length) {
        if (text.startsWith('/*', i)) { depth++; i += 2; }
        else if (text.startsWith('*/', i)) { depth--; i += 2; }
        else i++;
      }
      if (depth) throw new Error('Unclosed Blood comment');
    } else if (text[i] === '"') {
      const start = i++;
      while (i < text.length && text[i] !== '"') {
        if (text[i] === '\\') i++;
        i++;
      }
      if (i === text.length) throw new Error('Unclosed Blood string');
      out.push(text.slice(start, ++i));
    } else {
      const word = /^[A-Za-z_][A-Za-z_0-9]*/.exec(text.slice(i));
      out.push(word ? word[0] : text[i]);
      i += word ? word[0].length : 1;
    }
  }
  return out;
}

function files(folder) {
  return readdirSync(folder, { withFileTypes: true }).flatMap(entry => {
    if (entry.name === '.blood') return [];
    const path = join(folder, entry.name);
    if (entry.isSymbolicLink()) throw new Error(`${path}: symbolic links are not allowed`);
    return entry.isDirectory() ? files(path) : [path];
  });
}

export function validate(root) {
  const read = file => readFileSync(join(root, file), 'utf8');
  const workspace = 'blood/workspace.blood';
  const library = 'blood/rounding/package.blood';
  const version = /^version\s*=\s*"([^"]+)"/m.exec(read('Cargo.toml'))?.[1];
  const exact = (file, expected) => {
    if (JSON.stringify(tokens(read(file))) !== JSON.stringify(tokens(expected))) {
      throw new Error(`${file}: native package contract differs from ${expected}`);
    }
  };
  exact(workspace, 'Workspace { members: ["rounding", "check", "example", "bench"], toolchain: "0.0.25" }');
  exact('blood/bench/package.blood', 'Package { name: "bench", deps: [Dep { name: "ricemath_rounding" }], caps: [] }');
  exact(library, `Package { name: "ricemath_rounding", version: "${version}", caps: [] }`);
  let count = 0;
  for (const path of files(join(root, 'blood'))) {
    if (!path.endsWith('.blood')) continue;
    const file = relative(root, path);
    const source = readFileSync(path, 'utf8');
    const words = tokens(source);
    const fail = rule => { throw new Error(`${file}: ${rule}`); };
    if (path.endsWith('/package.blood') && words.some(w => w === 'ffi' || w === '"ffi"')) fail('ffi is forbidden');
    if (words.includes('extern')) fail('extern is forbidden');
    if (file.startsWith('blood/rounding/')) {
      if (!file.endsWith('_tests.blood') && words.some((w, i) => w === 'std' && words[i+1] === '.' && words[i+2] === 'sys' && words[i+3] === '.')) fail('std.sys. is forbidden outside tests');
      if (words.some((w, i) => math.has(w) && (words[i+1] === '(' || words[i+1] === '<'))) fail('standard library math calls are forbidden');
    }
    count += words.filter((w, i) => w === 'test' && words[i+1]?.startsWith('"')).length;
  }
  if (!count) throw new Error('blood/: no declared tests');
  return count;
}

// Public names of the Rust library that neither the package nor the page line "Not in this language:" covers.
export function missingNames(root) {
  const read = file => readFileSync(join(root, file), 'utf8');
  const lib = read('src/lib.rs');
  const rust = new Set();
  for (const m of lib.matchAll(/^pub use [^;{]*\{([^}]*)\};/gm)) m[1].split(',').map(n => n.trim()).filter(Boolean).forEach(n => rust.add(n));
  for (const m of lib.matchAll(/^pub use [\w:]+::(\w+);/gm)) rust.add(m[1]);
  for (const name of readdirSync(join(root, 'src/generated'))) {
    for (const m of read(`src/generated/${name}`).matchAll(/^pub (?:const )?fn (\w+)/gm)) rust.add(m[1]);
  }
  const have = new Set();
  const ported = new Set();
  for (const path of files(join(root, 'blood/rounding'))) {
    if (!path.endsWith('.blood') || path.endsWith('_tests.blood')) continue;
    const text = readFileSync(path, 'utf8');
    for (const m of text.matchAll(/^pub (?:fn|const|enum|struct|trait|type) (\w+)/gm)) have.add(m[1]);
    for (const m of text.matchAll(/^\/\/ Not ported: (\w+):/gm)) ported.add(m[1]);
  }
  const line = /^Not in this language:.*$/m.exec(read('blood/README.md'))?.[0] ?? '';
  const named = name => new RegExp(`(?<![A-Za-z0-9_])${name}(?![A-Za-z0-9_])`).test(line);
  const missing = [...rust].filter(n => !have.has(n) && !named(n));
  for (const n of ported) if (!named(n)) missing.push(n);
  return missing.sort();
}

// The example program must equal the program of the page; the page output must equal the run output.
export function pageExample(root) {
  const page = readFileSync(join(root, 'blood/README.md'), 'utf8');
  const part = /\n## Example\n[\s\S]*?```blood\n([\s\S]*?)```[\s\S]*?```text\n([\s\S]*?)```/.exec(page);
  if (!part) throw new Error('blood/README.md: no example code block with its output block');
  const source = readFileSync(join(root, 'blood/example/main.blood'), 'utf8');
  if (part[1].trim() !== source.trim()) throw new Error('blood/README.md: the example code differs from blood/example/main.blood');
  return part[2];
}

export function testSummary(output, count) {
  const summaries = [...output.matchAll(/^.*\bpicked=(\d+) executed=(\d+) passed=(\d+) failed=(\d+) skipped=(\d+) refused=(\d+)\s*$/gm)];
  if (!count || /\bcached=[1-9]\d*\b/.test(output) || summaries.length !== 1 || summaries[0].slice(1).map(Number).some((n, i) => n !== (i < 3 ? count : 0))) {
    throw new Error(`Blood test must execute and pass all ${count} declared tests without cached, skipped or refused tests`);
  }
}

export function corruptions(table) {
  const end = table.indexOf('\n') + 1;
  const fields = table.slice(0, end - 1).split('\t');
  // Toggle exactly one bit in the encoded expected result of the first row.
  const result = fields[6];
  const last = result.length - 1;
  fields[6] = result.slice(0, last) + (parseInt(result[last], 16) ^ 1).toString(16);
  return [table.slice(end), table.slice(0, end) + table, fields.join('\t') + '\n' + table.slice(end)];
}

function command(program, args, options = {}) {
  const result = spawnSync(program, args, { encoding: 'utf8', maxBuffer: 16 * 1024 * 1024, ...options });
  if (result.error) throw result.error;
  return { ...result, text: result.stdout + result.stderr };
}

function requireSuccess(result) {
  process.stdout.write(result.text);
  if (result.status !== 0) throw new Error(`Blood command failed (${result.status ?? result.signal})`);
  return result.text;
}

function run(root) {
  const count = validate(root);
  const gaps = missingNames(root);
  if (gaps.length) throw new Error(`Blood: public names with no Blood twin and not on the line "Not in this language:": ${gaps.join(', ')}`);
  const expectedOutput = pageExample(root);
  const target = join(root, 'target/blood');
  rmSync(target, { recursive: true, force: true });
  mkdirSync(target, { recursive: true });
  const reference = command('cargo', ['run', '--offline', '--locked', '--quiet', '--example', 'blood_table'], { cwd: root });
  if (reference.status !== 0) throw new Error(reference.text);
  writeFileSync(join(target, 'table.tsv'), reference.stdout);
  const work = join(target, 'work');
  cpSync(join(root, 'blood'), work, { recursive: true, filter: path => !relative(join(root, 'blood'), path).split('/').includes('.blood') });
  const limited = (...args) => command('bash', ['-c', 'ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 "$@"', 'blood-gate', ...args], { cwd: work });
  const version = requireSuccess(limited('blood', '--version'));
  if (!/^blood 0\.0\.25(?:\s|$)/m.test(version)) throw new Error('Blood requires blood 0.0.25');
  requireSuccess(limited('blood', 'check'));
  requireSuccess(limited('blood', 'check', 'bench'));
  testSummary(requireSuccess(limited('blood', 'test')), count);
  requireSuccess(limited('blood', 'lint'));
  const demo = join(target, 'example');
  requireSuccess(limited('blood', 'build', 'example.main', '-o', demo));
  const shown = limited(demo);
  if (shown.status !== 0 || shown.stdout !== expectedOutput) throw new Error(`Blood example output differs from blood/README.md: ${shown.text}`);
  process.stdout.write('Blood example matches blood/README.md\n');
  const binary = join(target, 'replay');
  requireSuccess(limited('blood', 'build', 'check.main', '-o', binary));
  const replay = requireSuccess(limited(binary, '../table.tsv'));
  const lines = reference.stdout.trimEnd().split('\n').length - 1;
  if (!new RegExp(`^Compared ${lines} lines$`, 'm').test(replay)) throw new Error('Blood replay must print its compared-line count');
  for (const [i, table] of corruptions(reference.stdout).entries()) {
    const file = join(target, `corrupt-${i}.tsv`);
    writeFileSync(file, table);
    const result = limited(binary, file);
    if (result.status === null || result.status === 0 || !/^ERROR: the Blood functions and the table/m.test(result.text)) throw new Error(`Blood replay accepted corruption ${i}: ${result.text}`);
    process.stdout.write(`Blood replay rejected corruption ${i}\n`);
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
  try { run(process.cwd()); }
  catch (error) { console.error(error.message); process.exitCode = 1; }
}
