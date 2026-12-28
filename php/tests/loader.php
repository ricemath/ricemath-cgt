<?php

declare(strict_types=1);

require __DIR__ . '/support.php';

use RiceMath\Cgt\CgtException;
use RiceMath\Cgt\ErrorKind;
use RiceMath\Cgt\Loader;

$list = Loader::candidates('/some/env/path.so');
check($list[0] === '/some/env/path.so', 'the environment comes first');
check(str_ends_with(str_replace('\\', '/', $list[1]), '/php/lib/' . Loader::fileName())
    || str_contains(str_replace('\\', '/', $list[1]), '/lib/' . Loader::fileName()), 'php/lib comes second');
check($list[2] === Loader::fileName(), 'the system search comes last');
check(count(Loader::candidates('')) === 2, 'an empty environment value is ignored');

try {
    Loader::load(['/no/such/dir/' . Loader::fileName(), 'libricemath_no_such_library.so']);
    check(false, 'a missing library must throw');
} catch (CgtException $e) {
    check($e->kind === ErrorKind::LOAD_FAILED, 'kind is LOAD_FAILED');
    check(str_contains($e->reason, '/no/such/dir/'), 'the exception names the first place');
    check(str_contains($e->reason, 'libricemath_no_such_library.so'), 'the exception names the second place');
    check(str_contains($e->reason, 'RICEMATH_CGT_LIB'), 'the exception names the variable');
}

// A bad first place falls through to a good one.
$real = getenv('RICEMATH_CGT_LIB');
check(is_string($real) && $real !== '', 'the gate sets RICEMATH_CGT_LIB');
$ffi = Loader::load(['/no/such/dir/x.so', (string) $real]);
check($ffi->rm_cgt_version() !== '', 'a later place loads');
finish('loader');
