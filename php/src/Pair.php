<?php

declare(strict_types=1);

namespace RiceMath\Cgt;

/** A pair of values with a found flag. */
final readonly class Pair
{
    public function __construct(
        public bool $found,
        public int $a,
        public int $b,
    ) {
    }
}
