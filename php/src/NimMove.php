<?php

declare(strict_types=1);

namespace RiceMath\Cgt;

/** A move in a heap game: heap index and the new size (or coins moved). */
final readonly class NimMove
{
    public function __construct(
        public bool $found,
        public int $heap,
        public int $size,
    ) {
    }
}
