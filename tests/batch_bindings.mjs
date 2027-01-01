// Check the bindings affected by the combined batch and exact-form C header.
import assert from 'node:assert/strict';
import { mkdirSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const root = fileURLToPath(new URL('../', import.meta.url));

function run(command, args) {
  const result = spawnSync(command, args, {
    cwd: root,
    encoding: 'utf8',
    timeout: 45000,
  });
  assert.ifError(result.error);
  assert.equal(result.status, 0, `${command}: ${result.stdout}${result.stderr}`);
}

test('Java coverage accepts documented batch and exact-form omissions', { timeout: 59000 }, () => {
  const output = 'target/java-batch-coverage';
  mkdirSync(new URL(`../${output}`, import.meta.url), { recursive: true });
  run('javac', [
    '--release', '22', '-Xlint:all', '-Werror', '-d', output,
    'java/src/main/java/com/ricemath/rounding/Rounding.java',
    'java/src/main/java/com/ricemath/rounding/NativeLibrary.java',
    'java/src/main/java/com/ricemath/rounding/RoundingException.java',
    'java/src/test/java/com/ricemath/rounding/ReplayTest.java',
  ]);
  run('java', [
    '--enable-native-access=ALL-UNNAMED', '-cp', output,
    'com.ricemath.rounding.ReplayTest', '--coverage-only',
  ]);
});

test('C# coverage requires every batch and exact-form omission', { timeout: 59000 }, () => {
  run('dotnet', [
    'build', 'csharp/tests/RiceMath.Rounding.Tests.csproj',
    '--nologo', '-v', 'q', '-warnaserror',
  ]);
  run('dotnet', [
    'target/csharp/bin/RiceMath.Rounding.Tests/Debug/net10.0/RiceMath.Rounding.Tests.dll',
    '--coverage-only',
  ]);
});

test('native Python batch calls retain the scalar and buffer contracts', { timeout: 59000 }, () => {
  run('cargo', [
    'build', '--offline', '--locked', '--release', '--manifest-path', 'capi/Cargo.toml',
  ]);
  run('python3', ['-I', 'python/tests/test_batch.py']);
  run('python3', ['-I', 'python/tests/test_replay.py']);
});
