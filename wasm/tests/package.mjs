// Package test: npm pack, offline install, load(). Run: node --test wasm/tests/package.mjs
// Needs wasm/js/ricemath_rounding.wasm (made by wasm/build-npm.sh). Skips when it is missing.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';

const js = resolve(import.meta.dirname, '../js');
const skip = !existsSync(join(js, 'ricemath_rounding.wasm'));

test('npm pack, offline install and load()', { skip }, async () => {
  const dir = mkdtempSync(join(tmpdir(), 'rounding-npm-'));
  const env = { ...process.env, npm_config_cache: join(dir, 'npm-cache') };
  execFileSync('npm', ['pack', '--pack-destination', dir], { cwd: js, env, stdio: 'pipe' });
  const tarball = readdirSync(dir).find((f) => f.endsWith('.tgz'));
  assert.ok(tarball, 'npm pack made a tarball');
  for (const licence of ['LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    const packaged = execFileSync('tar', ['-xOf', join(dir, tarball), `package/${licence}`]);
    assert.deepEqual(packaged, readFileSync(resolve(js, '..', '..', licence)), licence);
  }
  const app = join(dir, 'app');
  mkdirSync(app);
  writeFileSync(join(app, 'package.json'), '{"name":"t","private":true,"type":"module"}');
  execFileSync('npm', ['install', '--offline', '--no-audit', '--no-fund', join(dir, tarball)], { cwd: app, env, stdio: 'pipe' });
  const mod = await import(join(app, 'node_modules/@ricemath/rounding/index.js'));
  assert.equal(typeof mod.init, 'function');
});
