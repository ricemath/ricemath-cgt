<?php

declare(strict_types=1);

// Replay the exact stream that the Java replay test uses. Every slot is compared bit for bit.
// Use: php replay.php <stream.tsv>. The C library has no float calls, so there is no float replay.

require __DIR__ . '/support.php';

use RiceMath\Cgt\Cgt;
use RiceMath\Cgt\CgtException;
use RiceMath\Cgt\Dyadic;
use RiceMath\Cgt\U128;

/** Return a slot as a 64-bit int with the bits of the double. */
function numeric(int $value): int
{
    return unpack('J', pack('E', (float) $value))[1];
}

/** Return the int that a double slot holds. */
function number(int $bits): int
{
    return (int) unpack('E', pack('J', $bits))[1];
}

/** @return list<int> */
function parseSlots(string $text): array
{
    if ($text === '-') {
        return [];
    }
    $out = [];
    foreach (explode(',', $text) as $hex) {
        $out[] = unpack('J', hex2bin(str_pad($hex, 16, '0', STR_PAD_LEFT)))[1];
    }
    return $out;
}

function dyadicAt(array $a, int $i): Dyadic
{
    return new Dyadic($a[$i], number($a[$i + 1]));
}

function wideAt(array $a, int $i): U128
{
    return new U128($a[$i], $a[$i + 1]);
}

/** @return list<int> */
function dySlots(Dyadic $d): array
{
    return [$d->num, numeric($d->exp)];
}

/** @return list<int> */
function numbers(array $a, int $from = 0): array
{
    return array_map('number', array_slice($a, $from));
}

function flag(bool $b): int
{
    return numeric($b ? 1 : 0);
}

/** @return list<int> */
function text(array $a): string
{
    return implode('', array_map('chr', numbers($a, 1)));
}

/** @return list<int> */
function call(string $name, array $a): array
{
    switch ($name) {
        case 'nim_product': return [Cgt::nimProduct($a[0], $a[1])];
        case 'nim_square': return [Cgt::nimSquare($a[0])];
        case 'nim_power': return [Cgt::nimPower($a[0], $a[1])];
        case 'nim_inverse': return [Cgt::nimInverse($a[0])];
        case 'nim_sqrt': return [Cgt::nimSqrt($a[0])];
        case 'nim_trace': return [Cgt::nimTrace($a[0])];
        case 'nim_order': return [Cgt::nimOrder($a[0])];
        case 'nim_discrete_log': return [Cgt::nimDiscreteLog($a[0], $a[1])];
        case 'nim_is_primitive': return [flag(Cgt::nimIsPrimitive($a[0]))];
        case 'nim_product_128':
            $r = Cgt::nimProduct128(wideAt($a, 0), wideAt($a, 2));
            return [$r->lo, $r->hi];
        case 'nim_square_128':
            $r = Cgt::nimSquare128(wideAt($a, 0));
            return [$r->lo, $r->hi];
        case 'nim_power_128':
            $r = Cgt::nimPower128(wideAt($a, 0), wideAt($a, 2));
            return [$r->lo, $r->hi];
        case 'nim_inverse_128':
            $r = Cgt::nimInverse128(wideAt($a, 0));
            return [$r->lo, $r->hi];
        case 'nim_winning_move':
        case 'staircase_nim_winning_move':
            $m = $name === 'nim_winning_move' ? Cgt::nimWinningMove($a) : Cgt::staircaseNimWinningMove($a);
            return [flag($m->found), numeric($m->heap), $m->size];
        case 'lasker_nim_grundy': return [Cgt::laskerNimGrundy($a[0])];
        case 'lasker_nim_is_p_position': return [flag(Cgt::laskerNimIsPPosition($a))];
        case 'misere_nim_is_p_position': return [flag(Cgt::misereNimIsPPosition($a))];
        case 'moore_nim_is_p_position':
            return [flag(Cgt::mooreNimIsPPosition(array_slice($a, 1), number($a[0])))];
        case 'green_tree_value': return [Cgt::greenTreeValue(numbers($a))];
        case 'green_graph_value': return [Cgt::greenGraphValue(numbers($a))];
        case 'blue_red_string_value': return dySlots(Cgt::blueRedStringValue(numbers($a)));
        case 'from_sign_expansion': return dySlots(Cgt::fromSignExpansion(numbers($a)));
        case 'birthday': return [Cgt::birthday(dyadicAt($a, 0))];
        case 'simplest_between':
            $lo = number($a[0]) === 0 ? null : dyadicAt($a, 1);
            $hi = number($a[3]) === 0 ? null : dyadicAt($a, 4);
            return dySlots(Cgt::simplestBetween($lo, $hi));
        case 'subtraction_period':
            $p = Cgt::subtractionPeriod(numbers($a));
            return [numeric($p->start), numeric($p->period)];
        case 'subtraction_grundy':
            return array_map('numeric', Cgt::subtractionGrundy(numbers($a, 1), number($a[0])));
        case 'octal_grundy': return array_map('numeric', Cgt::octalGrundy(text($a), number($a[0])));
        case 'hex_grundy': return array_map('numeric', Cgt::hexGrundy(text($a), number($a[0])));
        case 'octal_period':
            $p = Cgt::octalPeriod(text($a), number($a[0]));
            return [flag($p->found), numeric($p->start), numeric($p->period),
                ...array_map('numeric', $p->values)];
        case 'sign_expansion':
            return array_map('numeric', Cgt::signExpansion(dyadicAt($a, 0), number($a[2])));
        case 'canonical_options':
            $o = Cgt::canonicalOptions(dyadicAt($a, 0));
            return [flag($o->hasLeft), flag($o->hasRight), ...dySlots($o->left), ...dySlots($o->right)];
        case 'thermograph_of_number':
            $g = Cgt::thermographOfNumber(dyadicAt($a, 0));
            $r = [...dySlots($g->mast), ...dySlots($g->temperature),
                numeric(count($g->left)), numeric(count($g->right))];
            foreach ([$g->left, $g->right] as $wall) {
                foreach ($wall as $point) {
                    $r = [...$r, ...dySlots($point->temperature), ...dySlots($point->value)];
                }
            }
            return $r;
        case 'wythoff_pair':
            $p = Cgt::wythoffPair($a[0]);
            return [$p->a, $p->b];
        case 'wythoff_winning_move':
            $p = Cgt::wythoffWinningMove($a[0], $a[1]);
            return [flag($p->found), $p->a, $p->b];
        case 'is_wythoff_p_position': return [flag(Cgt::isWythoffPPosition($a[0], $a[1]))];
    }
    throw new LogicException("Unmapped function: $name");
}

/** Replay one row; return the problem text, or an empty string when all agree. */
function replayRow(array $f): string
{
    $actual = [];
    $status = 0;
    $field = '-';
    try {
        $actual = call($f[2], parseSlots($f[4]));
    } catch (CgtException $e) {
        $status = $e->status;
        $field = $e->field === '' ? '-' : $e->field;
    }
    $ok = $status === (int) $f[6] && $field === $f[7] && $actual === parseSlots($f[5]);
    return $ok ? '' : "{$f[2]} {$f[3]}: status=$status, field=$field, result=" . json_encode($actual);
}

$path = $argv[1] ?? '';
$lines = $path !== '' && is_file($path) ? file($path, FILE_IGNORE_NEW_LINES) : false;
check($lines !== false && count($lines) > 1, 'the stream can be read: ' . $path);
$lines = $lines === false ? [''] : $lines;
$last = array_pop($lines);
$count = 0;
$replayed = [];
$skipped = 0;
$good = null;
foreach ($lines as $line) {
    $f = explode("\t", $line);
    check(count($f) === 8 && $f[0] === 'R', 'a row has 8 fields');
    if (count($f) !== 8) {
        continue;
    }
    $count++;
    if ($f[2] === 'thermograph') {
        $skipped++; // rows of the Java test that need the Thermograph layout of the wasm example
        continue;
    }
    $replayed[$f[2]] = true;
    $problem = replayRow($f);
    check($problem === '', $problem);
    if ($f[6] === '0' && $f[5] !== '-') {
        $good = $f;
    }
}
check($last === "END $count", 'the stream row count');

// The comparator must catch a wrong result.
check($good !== null, 'the stream has a successful row');
if ($good !== null) {
    $bad = parseSlots($good[5]);
    $bad[0] ^= 1;
    $good[5] = implode(',', array_map(static fn (int $x): string => bin2hex(pack('J', $x)), $bad));
    $rejected = replayRow($good) !== '';
    check($rejected, 'the comparator accepts a wrong result');
}

// Name the functions that have no replay data.
$header = (string) file_get_contents(dirname(__DIR__, 2) . '/capi/include/ricemath_cgt.h');
foreach (headerFunctions($header) as $name) {
    if (!isset($replayed[$name])) {
        echo "no replay data: $name (the stream has no row for it; not a failure)\n";
    }
}
echo "float replay: none (the C library has no float calls)\n";
echo "replayed $count rows, " . count($replayed) . " functions, $skipped rows not replayed\n";
finish('replay');
