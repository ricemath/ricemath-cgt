<?php

declare(strict_types=1);

namespace RiceMath\Cgt;

/** The exact fraction num / 2^exp. */
final readonly class Dyadic
{
    public function __construct(
        public int $num,
        public int $exp = 0,
    ) {
    }
}
