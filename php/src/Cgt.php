<?php

declare(strict_types=1);

namespace RiceMath\Cgt;

/**
 * Exact answers for two-player games with no luck.
 *
 * Every method is static. A value of 64 bits that is unsigned is a PHP int with the same bits
 * (use sprintf('%u', $x) for text). A rejected call throws CgtException.
 */
final class Cgt
{
    private static function ffi(): \FFI
    {
        return Loader::ffi();
    }

    /** Make an array of the C type with the given values. */
    private static function arr(string $type, array $values): \FFI\CData
    {
        $a = self::ffi()->new($type . '[' . max(count($values), 1) . ']');
        $i = 0;
        foreach ($values as $v) {
            $a[$i++] = $v;
        }
        return $a;
    }

    private static function out(string $type, int $n = 1): \FFI\CData
    {
        return self::ffi()->new($type . '[' . max($n, 1) . ']');
    }

    private static function dyadic(Dyadic $x): \FFI\CData
    {
        $d = self::out('rm_cgt_dyadic');
        $d[0]->num = $x->num;
        $d[0]->exp = $x->exp;
        return $d;
    }

    private static function fromC(\FFI\CData $d): Dyadic
    {
        return new Dyadic($d->num, $d->exp);
    }

    private static function text(string $code): string
    {
        if (str_contains($code, "\0")) {
            throw new \InvalidArgumentException('the game code has a NUL byte');
        }
        return $code;
    }

    private static function check(int $status, \FFI\CData $d): void
    {
        if ($status === 0) {
            return;
        }
        $e = $d[0];
        $kind = ErrorKind::tryFrom(self::ffi()->rm_cgt_error_kind($status)) ?? ErrorKind::UNKNOWN_ERROR;
        throw new CgtException(
            $kind,
            \FFI::string($e->field),
            \FFI::string($e->reason),
            $e->code,
            $e->set,
            $e->expected,
            $e->found,
            $e->index,
            $e->expected_value,
            $e->found_value,
        );
    }

    /** Return the version text of the C library. */
    public static function version(): string
    {
        return \FFI::string(self::ffi()->rm_cgt_version());
    }

    /** Return the kind of an encoded status code. */
    public static function errorKind(int $code): ErrorKind
    {
        return ErrorKind::tryFrom(self::ffi()->rm_cgt_error_kind($code)) ?? ErrorKind::UNKNOWN_ERROR;
    }

    /** Return the name of the kind of an encoded status code. */
    public static function errorKindName(int $code): string
    {
        return \FFI::string(self::ffi()->rm_cgt_error_kind_name($code));
    }

    /** Call rm_cgt_nim_product. Unsigned 64-bit values are PHP ints with the same bits. */
    public static function nimProduct(int $a, int $b): int
    {
        $o = self::out('uint64_t');
        $d = self::out('rm_cgt_error_detail');
        self::check(self::ffi()->rm_cgt_nim_product($a, $b, $o, $d), $d);
        return $o[0];
    }

    /** Call rm_cgt_nim_square. Unsigned 64-bit values are PHP ints with the same bits. */
    public static function nimSquare(int $a): int
    {
        $o = self::out('uint64_t');
        $d = self::out('rm_cgt_error_detail');
        self::check(self::ffi()->rm_cgt_nim_square($a, $o, $d), $d);
        return $o[0];
    }

    /** Call rm_cgt_nim_power. Unsigned 64-bit values are PHP ints with the same bits. */
    public static function nimPower(int $a, int $e): int
    {
        $o = self::out('uint64_t');
        $d = self::out('rm_cgt_error_detail');
        self::check(self::ffi()->rm_cgt_nim_power($a, $e, $o, $d), $d);
        return $o[0];
    }

    /** Call rm_cgt_nim_inverse. Unsigned 64-bit values are PHP ints with the same bits. */
    public static function nimInverse(int $a): int
    {
        $o = self::out('uint64_t');
        $d = self::out('rm_cgt_error_detail');
        self::check(self::ffi()->rm_cgt_nim_inverse($a, $o, $d), $d);
        return $o[0];
    }

    /** Call rm_cgt_nim_sqrt. Unsigned 64-bit values are PHP ints with the same bits. */
    public static function nimSqrt(int $a): int
    {
        $o = self::out('uint64_t');
        $d = self::out('rm_cgt_error_detail');
        self::check(self::ffi()->rm_cgt_nim_sqrt($a, $o, $d), $d);
        return $o[0];
    }

    /** Call rm_cgt_nim_trace. Unsigned 64-bit values are PHP ints with the same bits. */
    public static function nimTrace(int $a): int
    {
        $o = self::out('uint64_t');
        $d = self::out('rm_cgt_error_detail');
        self::check(self::ffi()->rm_cgt_nim_trace($a, $o, $d), $d);
        return $o[0];
    }

    /** Call rm_cgt_nim_order. Unsigned 64-bit values are PHP ints with the same bits. */
    public static function nimOrder(int $a): int
    {
        $o = self::out('uint64_t');
        $d = self::out('rm_cgt_error_detail');
        self::check(self::ffi()->rm_cgt_nim_order($a, $o, $d), $d);
        return $o[0];
    }

    /** Call rm_cgt_nim_discrete_log. Unsigned 64-bit values are PHP ints with the same bits. */
    public static function nimDiscreteLog(int $base, int $a): int
    {
        $o = self::out('uint64_t');
        $d = self::out('rm_cgt_error_detail');
        self::check(self::ffi()->rm_cgt_nim_discrete_log($base, $a, $o, $d), $d);
        return $o[0];
    }

    /** Call rm_cgt_lasker_nim_grundy. Unsigned 64-bit values are PHP ints with the same bits. */
    public static function laskerNimGrundy(int $n): int
    {
        $o = self::out('uint64_t');
        $d = self::out('rm_cgt_error_detail');
        self::check(self::ffi()->rm_cgt_lasker_nim_grundy($n, $o, $d), $d);
        return $o[0];
    }

    /** Call rm_cgt_nim_is_primitive. */
    public static function nimIsPrimitive(int $a): bool
    {
        $o = self::out('int32_t');
        $d = self::out('rm_cgt_error_detail');
        self::check(self::ffi()->rm_cgt_nim_is_primitive($a, $o, $d), $d);
        return $o[0] !== 0;
    }

    /** Call rm_cgt_nim_product_128. */
    public static function nimProduct128(U128 $a, U128 $b): U128
    {
        $o = self::out('rm_cgt_u128');
        $d = self::out('rm_cgt_error_detail');
        self::check(self::ffi()->rm_cgt_nim_product_128($a->lo, $a->hi, $b->lo, $b->hi, $o, $d), $d);
        return new U128($o[0]->lo, $o[0]->hi);
    }

    /** Call rm_cgt_nim_square_128. */
    public static function nimSquare128(U128 $a): U128
    {
        $o = self::out('rm_cgt_u128');
        $d = self::out('rm_cgt_error_detail');
        self::check(self::ffi()->rm_cgt_nim_square_128($a->lo, $a->hi, $o, $d), $d);
        return new U128($o[0]->lo, $o[0]->hi);
    }

    /** Call rm_cgt_nim_power_128. */
    public static function nimPower128(U128 $a, U128 $e): U128
    {
        $o = self::out('rm_cgt_u128');
        $d = self::out('rm_cgt_error_detail');
        self::check(self::ffi()->rm_cgt_nim_power_128($a->lo, $a->hi, $e->lo, $e->hi, $o, $d), $d);
        return new U128($o[0]->lo, $o[0]->hi);
    }

    /** Call rm_cgt_nim_inverse_128. */
    public static function nimInverse128(U128 $a): U128
    {
        $o = self::out('rm_cgt_u128');
        $d = self::out('rm_cgt_error_detail');
        self::check(self::ffi()->rm_cgt_nim_inverse_128($a->lo, $a->hi, $o, $d), $d);
        return new U128($o[0]->lo, $o[0]->hi);
    }

    /** Call rm_cgt_misere_nim_is_p_position. @param list<int> $heaps */
    public static function misereNimIsPPosition(array $heaps): bool
    {
        $o = self::out('int32_t');
        $d = self::out('rm_cgt_error_detail');
        $a = self::arr('uint64_t', $heaps);
        self::check(self::ffi()->rm_cgt_misere_nim_is_p_position($a, count($heaps), $o, $d), $d);
        return $o[0] !== 0;
    }

    /** Call rm_cgt_lasker_nim_is_p_position. @param list<int> $heaps */
    public static function laskerNimIsPPosition(array $heaps): bool
    {
        $o = self::out('int32_t');
        $d = self::out('rm_cgt_error_detail');
        $a = self::arr('uint64_t', $heaps);
        self::check(self::ffi()->rm_cgt_lasker_nim_is_p_position($a, count($heaps), $o, $d), $d);
        return $o[0] !== 0;
    }

    /** Call rm_cgt_green_tree_value. @param list<int> $parent */
    public static function greenTreeValue(array $parent): int
    {
        $o = self::out('uint64_t');
        $d = self::out('rm_cgt_error_detail');
        $a = self::arr('uint32_t', $parent);
        self::check(self::ffi()->rm_cgt_green_tree_value($a, count($parent), $o, $d), $d);
        return $o[0];
    }

    /** Call rm_cgt_green_graph_value. @param list<int> $edges */
    public static function greenGraphValue(array $edges): int
    {
        $o = self::out('uint64_t');
        $d = self::out('rm_cgt_error_detail');
        $a = self::arr('uint32_t', $edges);
        self::check(self::ffi()->rm_cgt_green_graph_value($a, count($edges), $o, $d), $d);
        return $o[0];
    }

    /** Call rm_cgt_moore_nim_is_p_position. @param list<int> $heaps */
    public static function mooreNimIsPPosition(array $heaps, int $k): bool
    {
        $o = self::out('int32_t');
        $d = self::out('rm_cgt_error_detail');
        $a = self::arr('uint64_t', $heaps);
        self::check(self::ffi()->rm_cgt_moore_nim_is_p_position($a, count($heaps), $k, $o, $d), $d);
        return $o[0] !== 0;
    }

    /** Call rm_cgt_nim_winning_move. @param list<int> $heaps */
    public static function nimWinningMove(array $heaps): NimMove
    {
        $o = self::out('rm_cgt_nim_move');
        $d = self::out('rm_cgt_error_detail');
        $a = self::arr('uint64_t', $heaps);
        self::check(self::ffi()->rm_cgt_nim_winning_move($a, count($heaps), $o, $d), $d);
        return new NimMove($o[0]->found !== 0, $o[0]->heap, $o[0]->size);
    }

    /** Call rm_cgt_staircase_nim_winning_move. @param list<int> $coins */
    public static function staircaseNimWinningMove(array $coins): NimMove
    {
        $o = self::out('rm_cgt_nim_move');
        $d = self::out('rm_cgt_error_detail');
        $a = self::arr('uint64_t', $coins);
        self::check(self::ffi()->rm_cgt_staircase_nim_winning_move($a, count($coins), $o, $d), $d);
        return new NimMove($o[0]->found !== 0, $o[0]->heap, $o[0]->size);
    }

    /**
     * Call rm_cgt_blue_red_string_value.