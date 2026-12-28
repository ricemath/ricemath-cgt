<?php

declare(strict_types=1);

// Load the classes of src/ with no Composer, for the tests and the example.
spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\Cgt\\';
    if (str_starts_with($class, $prefix)) {
        require_once dirname(__DIR__) . '/src/' . substr($class, strlen($prefix)) . '.php';
    }
});
