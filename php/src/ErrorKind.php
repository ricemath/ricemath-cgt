<?php

declare(strict_types=1);

namespace RiceMath\Cgt;

/** The kind of an error. The first five are the kinds of the C library. */
enum ErrorKind: int
{
    case INVALID_INPUT = 1;
    case NO_VALUE = 2;
    case NULL_POINTER = 3;
    case PANIC = 4;
    case UNKNOWN_ERROR = 5;
    /** The C library could not be loaded (not from the C library). */
    case LOAD_FAILED = 100;
}
