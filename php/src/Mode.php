<?php

declare(strict_types=1);

namespace RiceMath\Rounding;

/** The rule that chooses the result. The value is the code of the C library. */
enum Mode: int
{
    /** Nearest; ties go to even. */
    case HalfEven = 0;
    /** Nearest; ties go away from zero. */
    case HalfUp = 1;
    /** Nearest; ties go toward zero. */
    case HalfDown = 2;
    /** Away from zero. */
    case Up = 3;
    /** Toward zero. */
    case Down = 4;
    /** Toward positive infinity. */
    case Ceiling = 5;
    /** Toward negative infinity. */
    case Floor = 6;
}
