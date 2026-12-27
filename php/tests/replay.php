<?php

declare(strict_types=1);

// Replay the data of the Java tests: tests/fixtures/values.tsv and the C float text.
// Numbers compare by bit pattern, as in the Java test. Text compares as a string.
require __DIR__ . '/bootstrap.php';

use RiceMath\Rounding\ErrorKind;
use RiceMath\Rounding\Mode;
use RiceMath\Rounding\Reading;
use RiceMath\Rounding\Rounding;
use RiceMath\Rounding\RoundingException;

$started = microtime(true);
$used = [];

function number(string $text): float
{
    return match ($text) {
        'nan' => NAN,
        'inf' => INF,
        '-inf' => -INF,
        default => (float) $text,
    };
}

function modeOf(string $name): Mode
{
    foreach (Mode::cases() as $case) {
        if (strtolower($case->name) === str_replace('_', '', $name)) {
            return $case;
        }
    }
    throw new RuntimeException("unknown mode $name");
}

function readingOf(string $name): Reading
{
    return $name === 'exact' ? Reading::Exact : Reading::Shortest;
}

/** Call the wrapper for one fixture row. Return the result as float, int or string. */
function call(string $function, array $a): float|int|string
{
    global $used;
    if ($function === 'divide_rounded') {
        $used['rm_rounding_divide_rounded'] = true;
        return Rounding::divideRounded((int) $a[0], (int) $a[1], modeOf($a[2]));
    }
    if (str_starts_with($function, 'format_')) {
        $used['rm_rounding_write_' . substr($function, 7)] = true;
        $x = number($a[0]);
        $n = (int) $a[1];
        return $function === 'format_fixed'
            ? Rounding::writeFixed($x, $n, modeOf($a[2]), readingOf($a[3]))
            : Rounding::writeScientific($x, $n, modeOf($a[2]), readingOf($a[3]));
    }
    $single = $a[0] === 'f32';
    $used['rm_rounding_' . $function . ($single ? '_f32' : '')] = true;
    $x = number($a[1]);
    $m = modeOf($a[3]);
    $r = readingOf($a[4]);
    return match ($function) {
        'round_decimals' => $single
            ? Rounding::roundDecimalsF32($x, (int) $a[2], $m, $r)
            : Rounding::roundDecimals($x, (int) $a[2], $m, $r),
        'round_significant' => $single
            ? Rounding::roundSignificantF32($x, (int) $a[2], $m, $r)
            : Rounding::roundSignificant($x, (int) $a[2], $m, $r),
        'round_to_multiple' => $single
            ? Rounding::roundToMultipleF32($x, number($a[2]), $m, $r)
            : Rounding::roundToMultiple($x, number($a[2]), $m, $r),
        default => throw new RuntimeException("unknown function $function"),
    };
}

function bits(float $value, bool $single): string
{
    return pack($single ? 'g' : 'e', $value);
}

$lines = file(root() . '/tests/fixtures/values.tsv', FILE_IGNORE_NEW_LINES);
check($lines !== false && count($lines) > 2, 'no fixture data');
$count = 0;
foreach (array_slice($lines, 2) as $row) {
    if ($row === '') {
        continue;
    }
    $cols = explode("\t", $row);
    $args = explode(';', $cols[1]);
    $single = ($args[0] === 'f32');
    try {
        $actual = call($cols[0], $args);
    } catch (RoundingException $error) {
        check(strtolower($error->kind->name) === $cols[2] && $error->argument !== '' && $error->reason !== '', "$row: $error");
        $count++;
        continue;
    }
    check($cols[2] === '', "missing error: $row");
    if (is_float($actual)) {
        check(bits($actual, $single) === bits(number($cols[3]), $single), "$row: got $actual");
    } else {
        check((string) $actual === $cols[3], "$row: got $actual");
    }
    $count++;
}

// Float text: the rows come from the C reference program that the gate builds and runs.
$reference = $argv[1] ?? root() . '/target/php/c-float-text.tsv';
check(is_file($reference), "no C float text file: $reference");
$text = 0;
foreach (file($reference, FILE_IGNORE_NEW_LINES) ?: [] as $row) {
    $c = explode("\t", $row);
    $x = unpack('g', pack('V', (int) $c[1]))[1];
    $mode = Mode::from((int) $c[3]);
    $reading = Reading::from((int) $c[4]);
    $used[$c[0] === '0' ? 'rm_rounding_write_fixed_f32' : 'rm_rounding_write_scientific_f32'] = true;
    $actual = $c[0] === '0'
        ? Rounding::writeFixedF32($x, (int) $c[2], $mode, $reading)
        : Rounding::writeScientificF32($x, (int) $c[2], $mode, $reading);
    check($actual === $c[5], "C float text: $row");
    $text++;
}
check($text === 588, "C float text rows: $text");

// A function with no replay data is named with its reason. It is not a failure.
$tsv = file_get_contents(root() . '/php/not-in-this-package.tsv') ?: '';
foreach (headerFunctions(file_get_contents(root() . '/capi/include/ricemath_rounding.h') ?: '') as $name) {
    if (!isset($used[$name])) {
        $why = 'no row in the fixtures or the C float text';
        foreach (explode("\n", $tsv) as $line) {
            if (str_starts_with($line, $name . "\t")) {
                $why = substr($line, strlen($name) + 1);
            }
        }
        echo "NO REPLAY DATA: $name: $why\n";
    }
}
check(microtime(true) - $started < 60, 'replay took more than one minute');
echo "PHP replay PASS: $count fixture rows, $text C float text rows\n";
