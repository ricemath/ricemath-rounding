<?php

declare(strict_types=1);

// Each C function of the headers needs a call in the wrapper or a line in not-in-this-package.tsv.
require __DIR__ . '/bootstrap.php';

/** Return the faults of one header text. */
function faults(string $header, string $wrapper, string $tsv, string $page): array
{
    $names = headerFunctions($header);
    if ($names === []) {
        return ['the headers have no function'];
    }
    $skipped = [];
    foreach (explode("\n", $tsv) as $line) {
        $cols = explode("\t", $line);
        if ($line !== '' && count($cols) === 2 && $cols[1] !== '') {
            $skipped[$cols[0]] = true;
        }
    }
    $out = [];
    foreach ($names as $name) {
        if (isset($skipped[$name])) {
            continue;
        }
        if (!str_contains($wrapper, "'" . $name . "'") && !str_contains($wrapper, '->' . $name . '(')) {
            $out[] = "no PHP call and no line in php/not-in-this-package.tsv: $name";
        } elseif (!str_contains($page, '`' . methodName($name) . '(')) {
            $out[] = "the page php/README.md has no line for: $name";
        }
    }
    return $out;
}

$header = file_get_contents(root() . '/capi/include/ricemath_rounding.h');
$wrapper = file_get_contents(root() . '/php/src/Rounding.php');
$tsv = file_get_contents(root() . '/php/not-in-this-package.tsv');
$page = file_get_contents(root() . '/php/README.md');
check($header !== false && $wrapper !== false && $tsv !== false && $page !== false, 'cannot read a file');

$real = faults($header, $wrapper, $tsv, $page);
check($real === [], implode("\n", $real));

// A function with no call and no line must fail and be named.
$extra = $header . "\nint32_t rm_rounding_invented_call(double x);\n";
$fake = faults($extra, $wrapper, $tsv, $page);
check(count($fake) === 1 && str_contains($fake[0], 'rm_rounding_invented_call'), 'a missing function is not named');
check(faults('', $wrapper, $tsv, $page) !== [], 'an empty header must fail');
echo 'PHP coverage PASS: ' . count(headerFunctions($header)) . " header functions checked\n";
