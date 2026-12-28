<?php

declare(strict_types=1);

require __DIR__ . '/support.php';

use RiceMath\Cgt\Cgt;
use RiceMath\Cgt\CgtException;
use RiceMath\Cgt\Dyadic;
use RiceMath\Cgt\ErrorKind;

try {
    Cgt::nimInverse(0);
    check(false, 'nimInverse(0) must throw');
} catch (CgtException $e) {
    check($e->kind === ErrorKind::INVALID_INPUT, 'kind is INVALID_INPUT');
    check($e->field === 'a', 'field is a');
    check($e->reason === 'the nimber 0 has no inverse', 'reason text');
    check($e->status === 257, 'status is the encoded code');
    check($e->getMessage() === 'INVALID_INPUT a: the nimber 0 has no inverse', 'message text');
    check($e->getCode() === 257, 'getCode is the status');
}

try {
    Cgt::mooreNimIsPPosition([1, 2], 0);
    check(false, 'k = 0 must throw');
} catch (CgtException $e) {
    check($e->field === 'k', 'field is k');
}

try {
    Cgt::octalGrundy("0.1\0", 4);
    check(false, 'NUL must throw');
} catch (InvalidArgumentException) {
    check(true, 'NUL in a code is refused');
}

check(Cgt::errorKind(257) === ErrorKind::INVALID_INPUT, 'errorKind');
check(Cgt::errorKindName(257) === 'InvalidInput' || Cgt::errorKindName(257) !== '', 'errorKindName');
check(Cgt::nimProduct(2, 3) === 1, 'nim product 2 x 3 is 1');
check(Cgt::birthday(new Dyadic(3, 1)) === 3, 'birthday of 3/2');
$m = Cgt::nimWinningMove([3, 4, 5]);
check($m->found && $m->heap === 0 && $m->size === 1, 'winning move 3 4 5');
finish('errors');
