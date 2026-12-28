<?php

declare(strict_types=1);

require __DIR__ . '/support.php';

use RiceMath\Cgt\Cgt;

/**
 * Return the functions that have no call in the wrapper and no line in the tsv.
 *
 * @param list<string> $names
 * @param list<string> $excluded
 */
function uncovered(array $names, string $source, array $excluded): array
{
    $missing = [];
    foreach ($names as $name) {
        if (!str_contains($source, 'rm_cgt_' . $name . '(') && !in_array($name, $excluded, true)) {
            $missing[] = $name;
        }
    }
    return $missing;
}

$root = dirname(__DIR__, 2);
$header = file_get_contents($root . '/capi/include/ricemath_cgt.h');
$source = file_get_contents($root . '/php/src/Cgt.php');
$tsv = file_get_contents($root . '/php/not-in-this-package.tsv');
check($header !== false && $source !== false && $tsv !== false, 'the files can be read');
$names = headerFunctions((string) $header);
check(count($names) > 0, 'the header has functions');

$excluded = [];
foreach (explode("\n", (string) $tsv) as $line) {
    if ($line === '' || $line[0] === '#') {
        continue;
    }
    $parts = explode("\t", $line);
    check(count($parts) === 2 && trim($parts[1]) !== '', "tsv line has a function and a reason: $line");
    check(in_array($parts[0], $names, true), "tsv names a function that is in the header: {$parts[0]}");
    $excluded[] = $parts[0];
}

$missing = uncovered($names, (string) $source, $excluded);
check($missing === [], 'no wrapper and no tsv line for: ' . implode(', ', $missing));

// The check itself must fail on a function with no wrapper.
$fake = uncovered([...$names, 'function_with_no_wrapper'], (string) $source, $excluded);
check($fake === ['function_with_no_wrapper'], 'a function with no wrapper is named');

// Every wrapped name must exist in the loaded library (a call proves the symbol).
check(Cgt::version() !== '', 'the library answers');
echo 'coverage: ' . count($names) . " header functions read, " . count($excluded) . " in the tsv\n";
finish('coverage');
