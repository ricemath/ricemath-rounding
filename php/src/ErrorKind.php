<?php

declare(strict_types=1);

namespace RiceMath\Rounding;

/** The kind of a rejected call. The value is the code of the C error detail. */
enum ErrorKind: int
{
    /** Invalid input. */
    case Input = 1;
    /** Short output buffer. */
    case Length = 2;
    /** Result does not fit. */
    case Overflow = 3;
    /** Required pointer is null. */
    case Null = 4;
    /** Internal library or binding failure. */
    case Internal = 5;
}
