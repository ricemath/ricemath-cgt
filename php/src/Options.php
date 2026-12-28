<?php

declare(strict_types=1);

namespace RiceMath\Cgt;

/** The canonical options of a number. Ignore left or right when its flag is false. */
final readonly class Options
{
    public function __construct(
        public bool $hasLeft,
        public bool $hasRight,
        public Dyadic $left,
        public Dyadic $right,
    ) {
    }
}
