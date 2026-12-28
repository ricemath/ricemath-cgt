<?php

declare(strict_types=1);

require __DIR__ . '/support.php';

$root = dirname(__DIR__, 2);
$page = (string) file_get_contents($root . '/php/README.md');
check(!str_contains($page, '<!-- package: in preparation -->'), 'the page is no longer in preparation');
check(str_contains($page, '## Release notes'), 'the page has release notes');

// The first php block after "## Example" is the program; the text block after it is the output.
$start = strpos($page, "\n## Example");
check($start !== false, 'the page has an Example section');
$part = substr($page, (int) $start);
$ok = preg_match('~```php\n(.*?)```~s', $part, $code) === 1
    && preg_match('~```text\n(.*?)```~s', $part, $expected) === 1;
check($ok, 'the Example section has a php block and a text block');
if ($ok) {
    $dir = $root . '/target/php';
    if (!is_dir($dir)) {
        mkdir($dir, 0777, true);
    }
    $file = $dir . '/example.php';
    // The page shows the Composer autoloader; the test uses the loader of the tests.
    $program = str_replace("require __DIR__ . '/vendor/autoload.php';", "require '" . __DIR__ . "/autoload.php';", $code[1]);
    check($program !== $code[1], 'the example loads the package with the Composer autoloader');
    file_put_contents($file, $program);
    $cmd = escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 -d error_reporting=32767 -d display_errors=1 ' . escapeshellarg($file) . ' 2>&1';
    $actual = (string) shell_exec($cmd);
    check($actual === $expected[1], "the example output matches the page\n--- got:\n$actual--- page:\n{$expected[1]}");
}

// Every function of the wrapper has a heading on the page.
$source = (string) file_get_contents($root . '/php/src/Cgt.php');
preg_match_all('~public static function (\w+)\(~', $source, $m);
foreach ($m[1] as $name) {
    check(str_contains($page, "### $name\n"), "the page documents $name");
}
finish('page');
