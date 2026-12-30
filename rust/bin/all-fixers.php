<?php

// Prints every rule ecs-rust is measured against: the PHP-CS-Fixer and Symplify
// fixers, except the deprecated ones, and the PHP_CodeSniffer sniffs.
//
//   php rust/bin/all-fixers.php > rust/ecs-all-fixers.txt

declare(strict_types=1);

use PhpCsFixer\Fixer\DeprecatedFixerInterface;
use PhpCsFixer\FixerFactory;

$root = dirname(__DIR__, 2);
require $root . '/vendor/autoload.php';

$classes = [];

$fixerFactory = new FixerFactory();
$fixerFactory->registerBuiltInFixers();
foreach ($fixerFactory->getFixers() as $fixer) {
    if (! $fixer instanceof DeprecatedFixerInterface) {
        $classes[] = $fixer::class;
    }
}

$directories = [
    'Symplify\CodingStandard\Fixer\\' => [$root . '/packages/coding-standard/src/Fixer', '#^(?!.*Abstract).*\\\\\w+Fixer$#'],
    'PHP_CodeSniffer\Standards\\' => [$root . '/vendor/squizlabs/php_codesniffer/src/Standards', '#^\w+\\\\Sniffs\\\\\w+\\\\(?!Abstract)\w+Sniff$#'],
];
foreach ($directories as $namespace => [$directory, $pattern]) {
    $files = new RecursiveIteratorIterator(new RecursiveDirectoryIterator($directory, FilesystemIterator::SKIP_DOTS));
    foreach ($files as $file) {
        $class = str_replace('/', '\\', substr($file->getPathname(), strlen($directory) + 1, -strlen('.php')));
        if (preg_match($pattern, $class) === 1) {
            $classes[] = $namespace . $class;
        }
    }
}

sort($classes, SORT_STRING);
echo implode("\n", $classes) . "\n";
