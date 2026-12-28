<?php

declare(strict_types=1);

namespace RiceMath\Cgt;

/** The thermograph of a number. */
final readonly class Thermograph
{
    public function __construct(
        public Dyadic $mast,
        public Dyadic $temperature,
        /** @var list<Point> */
        public array $left,
        /** @var list<Point> */
        public array $right,
    ) {
    }
}
