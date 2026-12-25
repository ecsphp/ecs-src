<?php

// Prints "<class> <getPriority()>" for every fixer of blink/ecs-all-fixers.txt.
//
//   php blink/bin/fixer-priorities.php > blink/ecs-fixer-priorities.txt

declare(strict_types=1);

use PhpCsFixer\Fixer\FixerInterface;

require __DIR__ . '/../../vendor/autoload.php';

foreach (file(__DIR__ . '/../ecs-all-fixers.txt', FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES) as $class) {
    if (! is_a($class, FixerInterface::class, true)) {
        continue;
    }

    $reflectionClass = new ReflectionClass($class);
    $hasRequiredParameters = (bool) $reflectionClass->getConstructor()?->getNumberOfRequiredParameters();
    $fixer = $hasRequiredParameters ? $reflectionClass->newInstanceWithoutConstructor() : new $class();

    echo $class . ' ' . $fixer->getPriority() . "\n";
}
