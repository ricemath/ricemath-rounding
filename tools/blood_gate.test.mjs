// Given isolated inputs, when native rules run, then each violation is rejected.
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync, rmSync, cpSync, readdirSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { spawnSync } from 'node:child_process';
import { validate, testSummary, corruptions, missingNames, pageExample } from './blood_gate.mjs';

test('native manifests and source enforcement', () => {
  const root = mkdtempSync(join(tmpdir(), 'blood-native-'));
  try {
    cpSync('blood', join(root, 'blood'), { recursive: true, filter: p => !p.split('/').includes('.blood') });
    cpSync('Cargo.toml', join(root, 'Cargo.toml'));
    assert.ok(validate(root) > 0);
    const cases = [
      ['blood/workspace.blood', s => s.replace('"rounding", "check", "example"', '"check", "rounding", "example"')],
      ['blood/workspace.blood', s => s.replace(', toolchain: "0.0.25"', '')],
      ['blood/rounding/package.blood', s => s.replace('0.1.0', '9.9.9')],
      ['blood/rounding/package.blood', s => s.replace('caps: []', 'caps: [.Fs]')],
      ...['deps: []', 'test_deps: []', 'ffi: []'].map(key => ['blood/rounding/package.blood', s => s.replace('caps: []', `caps: [], ${key}`)]),
      ...['blood/bench/package.blood'].flatMap(file => [
        [file, s => s.replace('caps: []', 'caps: [], ffi: []')],
        [file, s => s.replace('ricemath_rounding', 'foreign_c_library')],
        [file, s => s.replace('caps: []', 'caps: [], link: ["libforeign.so"]')],
        [file, s => s.replace('caps: []', 'caps: [], link: ["libforeign_rust.a"]')],
      ]),
      ['blood/bench/bench.blood', s => `${s}\nextern service Foreign {}\n`],
      ['blood/check/package.blood', s => s.replace('name: "check",', 'name: "check", ffi: [],')],
      ['blood/rounding/error.blood', s => `${s}\nextern fn foreign()\n`],
      ['blood/rounding/error.blood', s => `${s}\nfn bad() needs { std.sys.Fs } {}\n`],
      ['blood/rounding/error.blood', s => `${s}\nfn bad() { std /* gap */ . sys . Fs.read_text("x") }\n`],
      ...'exp exp2 expm1 ln log1p log2 log10 pow sin cos sin_cos tan asin acos atan atan2 sinh cosh tanh cbrt hypot erf erfc'.split(' ').map(name => ['blood/rounding/error.blood', s => `${s}\nfn bad() { std.math.${name}(1) }\n`]),
    ];
    for (const [file, change] of cases) {
      const path = join(root, file);
      const clean = readFileSync(path, 'utf8');
      writeFileSync(path, change(clean));
      assert.throws(() => validate(root), error => error.message.includes(file), file);
      writeFileSync(path, clean);
    }
    for (const file of ['blood/workspace.blood', 'blood/rounding/package.blood']) {
      const path = join(root, file);
      writeFileSync(path, `${readFileSync(path, 'utf8')}\n// extern std.sys.Fs\n`);
    }
    const file = join(root, 'blood/rounding/error.blood');
    writeFileSync(file, `${readFileSync(file, 'utf8')}\n// extern std.sys.Fs exp(1)\n/* extern /* nested */ std.sys.Fs */\n`);
    assert.ok(validate(root) > 0);
    mkdirSync(join(root, 'blood/.blood'));
    writeFileSync(join(root, 'blood/.blood/ignored.blood'), 'extern fn ignored()');
    assert.ok(validate(root) > 0);
  } finally { rmSync(root, { recursive: true, force: true }); }
});

test('fresh complete execution rejects cached, incomplete and zero results', () => {
  assert.doesNotThrow(() => testSummary('listed=0 picked=2 executed=2 passed=2 failed=0 skipped=0 refused=0', 2));
  for (const text of [
    'picked=2 executed=0 cached=2 passed=2 failed=0 skipped=0 refused=0',
    'cached=2 picked=2 executed=2 passed=2 failed=0 skipped=0 refused=0',
    'picked=2 executed=2 passed=1 failed=1 skipped=0 refused=0',
    'picked=2 executed=2 passed=2 failed=0 skipped=1 refused=0',
    'picked=2 executed=2 passed=2 failed=0 skipped=0 refused=1',
    'picked=1 executed=1 passed=1 failed=0 skipped=0 refused=0',
    'picked=0 executed=0 passed=0 failed=0 skipped=0 refused=0',
    'unrecognized output',
  ]) assert.throws(() => testSummary(text, 2));
  assert.throws(() => testSummary('picked=0 executed=0 passed=0 failed=0 skipped=0 refused=0', 0));
});

test('table faults remove, duplicate and change one bit independently', () => {
  const text = 'round_decimals\t3ff0000000000000\t0\t0\t0\t0\t3ff0000000000000\ntable\t1\t0\n';
  const [removed, duplicated, changed] = corruptions(text);
  assert.equal(removed.split('\n').length, text.split('\n').length - 1);
  assert.equal(duplicated.split('\n').length, text.split('\n').length + 1);
  assert.equal(changed.replace('3ff0000000000001', '3ff0000000000000'), text);
});

test('missing blood fails without a skip or pass', () => {
  const part = readFileSync('tools/gate.d/90-blood.sh', 'utf8');
  for (const have of [
    'have() { command -v "$1" >/dev/null 2>&1 || { echo "MISSING TOOL: $1"; exit 1; }; }',
    'have() { command -v "$1" >/dev/null 2>&1; }',
  ]) {
    const result = spawnSync('/bin/bash', ['-c', `set -euo pipefail; step() { printf '== %s\\n' "$*"; }; ${have}\n${part}`], { env: { PATH: '/nonexistent' }, encoding: 'utf8' });
    assert.notEqual(result.status, 0);
    assert.match(result.stdout + result.stderr, /MISSING TOOL: blood/);
    assert.doesNotMatch(result.stdout + result.stderr, /\b(skip|skipped|pass|passed)\b/i);
  }
});

test('Blood is after language tests and before page checks', () => {
  const gate = readFileSync('tools/gate.sh', 'utf8');
  const loop = gate.indexOf('for part in tools/gate.d/');
  assert.ok(loop > gate.indexOf('step "Visual Basic package tests"'));
  assert.ok(loop < gate.indexOf('step "user pages have the mark'));
  const part = readFileSync('tools/gate.d/90-blood.sh', 'utf8');
  assert.match(part, /^step "Blood/);
  assert.match(readFileSync('tools/gate_scope.py', 'utf8'), /"blood": \(r"Blood", \("blood\/",\), \("blood",\)\),/);
  const bugs = readFileSync('blood/COMPILER-BUGS.md', 'utf8');
  assert.match(bugs, /^# Blood compiler faults\n\nThis file records compiler faults found by this port\.\nBlood developers can use each section to reproduce a fault\./);
  for (const item of ['Minimal complete source.', 'Complete package.blood.', 'Exact commands.', 'Output from blood --version.', 'Operating system and version.', 'Architecture.', 'Expected output.', 'Complete actual messages.', 'Workaround.', 'Notes on attempts and sizes.']) assert.ok(bugs.includes(`- ${item}`));
  assert.ok(!bugs.includes('<!-- user-page -->'));
  const ignore = readFileSync('.gitignore', 'utf8');
  assert.ok(ignore.includes('/blood/.blood/\n') && ignore.includes('/blood/*/.blood/\n'));
});

test('public names and the page example are checked', () => {
  const root = mkdtempSync(join(tmpdir(), 'blood-names-'));
  try {
    cpSync('blood', join(root, 'blood'), { recursive: true, filter: p => !p.split('/').includes('.blood') });
    cpSync('src', join(root, 'src'), { recursive: true });
    assert.deepEqual(missingNames(root), []);
    assert.ok(pageExample(root).length > 0);
    const page = join(root, 'blood/README.md');
    const clean = readFileSync(page, 'utf8');
    // Given an omitted API name, when its page entry is removed, then coverage names that gap.
    for (const name of ['round_to_multiple_ratio', 'BatchError', 'round_decimals_batch', 'round_significant_batch', 'round_to_multiple_batch']) {
      writeFileSync(page, clean.replace(name, 'x'));
      assert.deepEqual(missingNames(root), [name]);
    }
    writeFileSync(page, clean.replace('let a =', 'let b ='));
    assert.throws(() => pageExample(root), /differs/);
    writeFileSync(page, clean);
    const file = join(root, 'blood/rounding/error.blood');
    writeFileSync(file, `// Not ported: ghost: reason\n${readFileSync(file, 'utf8')}`);
    assert.deepEqual(missingNames(root), ['ghost']);
  } finally { rmSync(root, { recursive: true, force: true }); }
});

// Given the public API, when coverage is inspected, then each result has a live benchmark.
test('benchmark coverage uses fixed inputs and returns live results', () => {
  const folder = 'blood/rounding';
  const names = readdirSync(folder).filter(n => n.endsWith('.blood') && !n.endsWith('_tests.blood'))
    .flatMap(n => [...readFileSync(join(folder, n), 'utf8').matchAll(/^pub fn (\w+)/gm)].map(m => m[1]));
  const source = readFileSync('blood/bench/bench.blood', 'utf8');
  assert.ok(names.length <= 40);
  assert.deepEqual([...source.matchAll(/^pub fn bench_(\w+)\(mut b: std\.perf\.Bencher\) -> u64/gm)].map(m => m[1]).sort(), names.sort());
  const reference = readFileSync('examples/blood_table.rs', 'utf8');
  assert.match(reference, /\("0\.3", "0\.05"\)/);
  assert.match(reference, /\(7, 2\)/);
  for (const name of names) {
    if (!name.startsWith('round_to_multiple') && name !== 'divide_rounded') {
      const base = name.replace(/_f32$/, '');
      const inputs = reference.split('const INPUTS:')[1].split(`        "${base}",`)[1].split('    ),')[0];
      assert.ok(inputs.includes('"2.675"'));
      assert.match(inputs, /\b2\b/);
    }
    const body = source.split(`pub fn bench_${name}(`)[1].split('\n}\n')[0];
    assert.ok(body.includes(`ricemath_rounding.${name}(`));
    assert.ok(body.includes(name === 'divide_rounded' ? '7i64.black_box(), 2' : name.startsWith('round_to_multiple') ? '0.3' : '2.675'));
    assert.match(body, /while b\.step\(\)/);
    assert.match(body, /black_box\(\)/);
    assert.match(body, /\n    acc\n?$/);
  }
});

// Given the gate runner, when benchmarks are added, then they are only checked.
test('benchmark gate compiles without running or timing benchmarks', () => {
  const runner = readFileSync('tools/blood_gate.mjs', 'utf8');
  assert.match(runner, /limited\('blood', 'check', 'bench'\)/);
  assert.doesNotMatch(runner, /limited\('blood', '(?:bench|profile)'/);
  assert.doesNotMatch(runner, /LD_LIBRARY_PATH|DYLD_LIBRARY_PATH|cargo[^\n]*build[^\n]*capi|timeout/);
  const manifest = readFileSync('blood/bench/package.blood', 'utf8');
  assert.match(manifest, /name: "bench"/);
  assert.match(manifest, /deps: \[Dep \{ name: "ricemath_rounding" \}\]/);
  assert.match(manifest, /caps: \[\]/);
  assert.doesNotMatch(manifest, /ffi/);
});
