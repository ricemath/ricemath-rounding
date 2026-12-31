<?php

declare(strict_types=1);

// Run the complete example of php/README.md and compare its output with the page.
require __DIR__ . '/bootstrap.php';

$page = file_get_contents(root() . '/php/README.md');
check($page !== false, 'cannot read the page');
check(!str_contains($page, '<!-- package: in preparation -->'), 'the page is still in preparation');
foreach (['## Install', '## Example', '## Errors', '## Functions', '## Release notes', '<!-- user-page -->'] as $part) {
    check(str_contains($page, $part), "the page has no $part");
}
foreach (['Maven Central', 'Packagist', 'NuGet'] as $word) {
    foreach (explode("\n", $page) as $line) {
        check(!str_contains($line, $word) || str_contains($line, 'not on'), "claim of $word: $line");
    }
}
// The install command comes first; the build steps come after the registry sentence.
$install = strpos($page, 'composer require ricemath/rounding');
$fallback = strpos($page, 'If the registry does not have this version');
$steps = strpos($page, '1. Copy the `php/` folder');
check($install !== false, 'no composer require command');
check($fallback !== false && $install < $fallback && $fallback < $steps, 'install command is not before the build steps');

$parts = explode("```php\n", $page, 2);
check(count($parts) === 2, 'no php example');
$source = explode("```", $parts[1], 2)[0];
$parts = explode("```text\n", $page, 2);
check(count($parts) === 2, 'no output block');
$expected = explode("```", $parts[1], 2)[0];

$folder = root() . '/target/php';
if (!is_dir($folder)) {
    mkdir($folder, 0777, true);
}
file_put_contents($folder . '/example.php', $source);
$lib = getenv('RICEMATH_ROUNDING_LIB');
check(is_string($lib) && $lib !== '', 'RICEMATH_ROUNDING_LIB is not set');
$process = proc_open(
    [PHP_BINARY, '-d', 'ffi.enable=1', '-d', 'error_reporting=-1', '-d', 'display_errors=1', $folder . '/example.php'],
    [1 => ['pipe', 'w'], 2 => ['pipe', 'w']],
    $pipes,
    root()
);
$out = stream_get_contents($pipes[1]);
$err = stream_get_contents($pipes[2]);
$code = proc_close($process);
check($code === 0 && $err === '', "example failed: $code $err");
check($out === $expected, "example output differs:\n$out---\n$expected");
echo "PHP page PASS\n";
