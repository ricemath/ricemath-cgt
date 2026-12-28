<?php

declare(strict_types=1);

namespace RiceMath\Cgt;

/** Finds and loads the C library. Order: RICEMATH_CGT_LIB, php/lib/, the system search. */
final class Loader
{
    private static ?\FFI $ffi = null;

    /** Return the file name of the C library for this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_cgt_capi.dylib',
            'Windows' => 'ricemath_cgt_capi.dll',
            default => 'libricemath_cgt_capi.so',
        };
    }

    /** Return the places that are tried, in order. A null path means the system search. */
    public static function candidates(?string $env = null): array
    {
        $env ??= getenv('RICEMATH_CGT_LIB');
        $list = [];
        if (is_string($env) && $env !== '') {
            $list[] = $env;
        }
        $list[] = dirname(__DIR__) . DIRECTORY_SEPARATOR . 'lib' . DIRECTORY_SEPARATOR . self::fileName();
        $list[] = self::fileName();
        return $list;
    }

    /** Load the library once and return the FFI object. */
    public static function ffi(): \FFI
    {
        return self::$ffi ??= self::load(self::candidates());
    }

    /**
     * Load the first library that works.
     *
     * @param list<string> $candidates
     */
    public static function load(array $candidates): \FFI
    {
        if (!extension_loaded('ffi')) {
            throw new CgtException(ErrorKind::LOAD_FAILED, 'ffi', 'the PHP extension ffi is not loaded');
        }
        $declarations = file_get_contents(__DIR__ . '/declarations.h');
        if ($declarations === false) {
            throw new CgtException(ErrorKind::LOAD_FAILED, 'declarations', 'cannot read declarations.h');
        }
        $tried = [];
        foreach ($candidates as $path) {
            $isFile = str_contains($path, DIRECTORY_SEPARATOR);
            if ($isFile && !is_file($path)) {
                $tried[] = $path . ' (no such file)';
                continue;
            }
            try {
                return \FFI::cdef($declarations, $path);
            } catch (\FFI\Exception $error) {
                $tried[] = $path . ' (' . $error->getMessage() . ')';
            }
        }
        throw new CgtException(
            ErrorKind::LOAD_FAILED,
            'RICEMATH_CGT_LIB',
            'cannot load the C library; tried: ' . implode('; ', $tried)
                . '. Check that ffi.enable is 1 or preload, and set RICEMATH_CGT_LIB to the library.'
        );
    }
}
