<?php

declare(strict_types=1);

namespace RiceMath\Rounding;

/** A call that the library rejected, or a library that did not load. */
final class RoundingException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly string $argument,
        public readonly string $reason,
    ) {
        parent::__construct($kind->name . ': ' . $argument . ': ' . $reason);
    }
}
