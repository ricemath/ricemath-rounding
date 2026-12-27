<?php

declare(strict_types=1);

// Shared set-up of the plain test programs: strict errors, the package, and check().
error_reporting(E_ALL);
set_error_handler(static function (int $level, string $message, string $file, int $line): bool {
    throw new ErrorException($message, 0, $level, $file, $line);
});
set_exception_handler(static function (Throwable $error): void {
    fwrite(STDERR, 'FAIL: ' . $error->getMessage() . "\n");
    exit(1);
});
require dirname(__DIR__) . '/src/autoload.php';

function check(bool $condition, string $message): void
{
    if (!$condition) {
        throw new RuntimeException($message);
    }
}

function root(): string
{
    return dirname(__DIR__, 2);
}

/** Return the names of the C functions that the headers declare. */
function headerFunctions(string $text): array
{
    $text = preg_replace('~/\*.*?\*/~s', '', $text) ?? '';
    preg_match_all('/\b(rm_rounding_[a-z0-9_]+)\s*\(/', $text, $found);
    return array_values(array_unique($found[1]));
}

/** Return the PHP method name of a C function name. */
function methodName(string $function): string
{
    $name = substr($function, strlen('rm_rounding_'));
    $float = str_ends_with($name, '_f32');
    if ($float) {
        $name = substr($name, 0, -4);
    }
    $parts = explode('_', $name);
    $out = array_shift($parts);
    foreach ($parts as $part) {
        $out .= ucfirst($part);
    }
    return $out . ($float ? 'F32' : '');
}
