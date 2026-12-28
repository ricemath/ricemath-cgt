<?php

declare(strict_types=1);

namespace RiceMath\Cgt;

/** The one exception of this package. It has the fields of the C error detail. */
final class CgtException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly string $field = '',
        public readonly string $reason = '',
        public readonly int $status = 0,
        public readonly int $set = 0,
        public readonly int $expected = 0,
        public readonly int $found = 0,
        public readonly int $index = 0,
        public readonly float $expectedValue = 0.0,
        public readonly float $foundValue = 0.0,
    ) {
        parent::__construct($kind->name . ($field === '' ? '' : ' ' . $field) . ': ' . $reason, $status);
    }
}
