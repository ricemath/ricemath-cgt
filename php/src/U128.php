<?php

declare(strict_types=1);

namespace RiceMath\Cgt;

/** A 128-bit unsigned value as two 64-bit halves (bit patterns). */
final readonly class U128
{
    public function __construct(
        public int $lo,
        public int $hi,
    ) {
    }
}
