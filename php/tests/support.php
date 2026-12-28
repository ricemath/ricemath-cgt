<?php

declare(strict_types=1);

error_reporting(E_ALL);
set_error_handler(static function (int $no, string $text, string $file, int $line): bool {
    // Any notice, warning or deprecation is a failure of the test.
    throw new ErrorException($text, 0, $no, $file, $line);
});

require_once __DIR__ . '/autoload.php';

/** Count of failed checks. */
final class Tally
{
    public static int $failed = 0;
    public static int $passed = 0;
}

/** Record one check. */
function check(bool $ok, string $what): void
{
    if ($ok) {
        Tally::$passed++;
        return;
    }
    Tally::$failed++;
    fwrite(STDERR, "FAIL: $what\n");
}

/** Return the names of the functions in the C header, without the rm_cgt_ prefix. */
function headerFunctions(string $text): array
{
    $text = preg_replace('~/\*.*?\*/~s', '', $text) ?? '';
    preg_match_all('~^[A-Za-z_][\w \*]*?\b(rm_cgt_\w+)\s*\(~m', $text, $found);
    return array_values(array_unique(array_map(static fn (string $n): string => substr($n, 7), $found[1])));
}

/** Print the result and end the program: exit code 1 on a failure. */
function finish(string $name): never
{
    if (Tally::$failed > 0) {
        fwrite(STDERR, "$name: " . Tally::$failed . " failed\n");
        exit(1);
    }
    echo "$name: PASS (" . Tally::$passed . " checks)\n";
    exit(0);
}
