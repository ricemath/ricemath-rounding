<?php

declare(strict_types=1);

// Load the classes of this package without Composer.
spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\Rounding\\';
    if (str_starts_with($class, $prefix)) {
        $file = __DIR__ . '/' . str_replace('\\', '/', substr($class, strlen($prefix))) . '.php';
        if (is_file($file)) {
            require $file;
        }
    }
});
