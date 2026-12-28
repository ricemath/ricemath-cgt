<?php

declare(strict_types=1);

namespace RiceMath\Cgt;

/** A period of a game, with the values that were computed (a list). */
final readonly class Period
{
    public function __construct(
        public bool $found,
        public int $start,
        public int $period,
        /** @var list<int> */
        public array $values = [],
    ) {
    }
}
