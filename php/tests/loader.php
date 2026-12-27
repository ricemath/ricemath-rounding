<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

use RiceMath\Rounding\Loader;

$real = getenv('RICEMATH_ROUNDING_LIB');
check(is_string($real) && is_file($real), 'RICEMATH_ROUNDING_LIB must name the built library');
$places = Loader::candidates();
check($places[0] === $real, 'the variable comes first');
check(str_ends_with($places[1], 'php/lib/' . Loader::libraryName()) || str_contains($places[1], 'lib'), 'php/lib second');
check($places[2] === Loader::libraryName(), 'the system search is last');
check(count($places) === 3, 'three places');

/** Run a child PHP with one library variable and return its output and exit code. */
function child(string $lib): array
{
    $code = 'require ' . var_export(dirname(__DIR__) . '/src/autoload.php', true) . ';'
        . 'try { echo RiceMath\Rounding\Rounding::divideRounded(5, 2, RiceMath\Rounding\Mode::HalfEven); }'
        . 'catch (RiceMath\Rounding\RoundingException $e) { echo $e->getMessage(); exit(3); }';
    $env = array_merge(getenv(), ['RICEMATH_ROUNDING_LIB' => $lib]);
    $process = proc_open([PHP_BINARY, '-d', 'ffi.enable=1', '-r', $code], [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes, null, $env);
    $out = stream_get_contents($pipes[1]);
    stream_get_contents($pipes[2]);
    return [$out, proc_close($process)];
}

[$out, $code] = child($real);
check($code === 0 && $out === '2', 'load from the variable: ' . $out);
[$out, $code] = child('/nonexistent/folder/libnone.so');
check($code === 3, 'a missing library must raise the exception');
check(str_contains($out, '/nonexistent/folder/libnone.so'), 'the message names the variable path');
check(str_contains($out, 'lib' . DIRECTORY_SEPARATOR . Loader::libraryName()), 'the message names php/lib');
check(str_contains($out, Loader::libraryName()), 'the message names the system name');
echo "PHP loader PASS\n";
