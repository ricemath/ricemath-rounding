<?php

declare(strict_types=1);

namespace RiceMath\Rounding;

/** How the library reads the input number. The value is the code of the C library. */
enum Reading: int
{
    /** The exact binary value. */
    case Exact = 0;
    /** The shortest decimal text that gives the same number. */
    case Shortest = 1;
}
