<?php

declare(strict_types=1);

namespace RiceMath\Cgt;

/** A point of a thermograph wall. */
final readonly class Point
{
    public function __construct(
        public Dyadic $temperature,
        public Dyadic $value,
    ) {
    }
}
