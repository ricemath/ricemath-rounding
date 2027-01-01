// Given isolated inputs, when native rules run, then each violation is rejected.
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync, rmSync, cpSync } from 'node:fs';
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
    writeFileSync(page, clean.replace('round_to_multiple_ratio', 'x'));
    assert.deepEqual(missingNames(root), ['round_to_multiple_ratio']);
    writeFileSync(page, clean.replace('let a =', 'let b ='));
    assert.throws(() => pageExample(root), /differs/);
    writeFileSync(page, clean);
    const file = join(root, 'blood/rounding/error.blood');
    writeFileSync(file, `// Not ported: ghost: reason\n${readFileSync(file, 'utf8')}`);
    assert.deepEqual(missingNames(root), ['ghost']);
  } finally { rmSync(root, { recursive: true, force: true }); }
});
