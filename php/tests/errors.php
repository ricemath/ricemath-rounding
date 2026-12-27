<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

use RiceMath\Rounding\ErrorKind;
use RiceMath\Rounding\Mode;
use RiceMath\Rounding\Reading;
use RiceMath\Rounding\Rounding;
use RiceMath\Rounding\RoundingException;

function expectError(callable $call, ErrorKind $kind, ?string $argument = null): RoundingException
{
    try {
        $call();
    } catch (RoundingException $error) {
        check($error->kind === $kind, 'kind ' . $error->kind->name . ' not ' . $kind->name);
        check($argument === null || $error->argument === $argument, 'argument ' . $error->argument);
        check($error->reason !== '' && $error->argument !== '', 'empty detail');
        check(str_contains($error->getMessage(), $kind->name), 'message');
        return $error;
    }
    throw new RuntimeException('missing error');
}

expectError(static fn () => Rounding::divideRounded(1, 0, Mode::HalfEven), ErrorKind::Input, 'b');
expectError(static fn () => Rounding::divideRounded(PHP_INT_MIN, -1, Mode::HalfEven), ErrorKind::Overflow);
check(Rounding::divideRounded(5, 2, Mode::HalfEven) === 2, 'recovery after an error');
check(Rounding::roundSignificant(1.25, 0xffffffff, Mode::HalfEven, Reading::Exact) === 1.25, 'uint32 maximum');
foreach ([-1, 0x100000000] as $bad) {
    expectError(static fn () => Rounding::roundSignificant(1.25, $bad, Mode::HalfEven, Reading::Exact), ErrorKind::Input, 'figures');
    expectError(static fn () => Rounding::writeFixed(1.25, $bad, Mode::HalfEven, Reading::Exact), ErrorKind::Input, 'decimals');
}
expectError(static fn () => Rounding::roundDecimals(1.25, 2147483648, Mode::HalfEven, Reading::Exact), ErrorKind::Input, 'decimals');
expectError(static fn () => Rounding::roundToMultiple(1.25, 0.0, Mode::HalfEven, Reading::Exact), ErrorKind::Input);
expectError(static fn () => Rounding::roundDecimals(NAN, 2, Mode::HalfEven, Reading::Exact), ErrorKind::Input);
check(Rounding::writeFixedF32(2.675, 2, Mode::HalfUp, Reading::Shortest) === '2.68', 'f32 text');
check(Rounding::writeScientificF32(1.25, 1, Mode::HalfEven, Reading::Exact) === '1.2e0', 'f32 scientific');
check(Rounding::writeFixed(2.675, 2, Mode::HalfUp, Reading::Shortest) === '2.68', 'f64 text');
echo "PHP errors PASS\n";
