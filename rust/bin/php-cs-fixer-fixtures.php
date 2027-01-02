<?php

// Writes the cases of the PHP-CS-Fixer tests of a rule, with the output PHP-CS-Fixer gives for each:
//
//   php rust/bin/php-cs-fixer-fixtures.php <PHP-CS-Fixer checkout> ArrayNotation/FullyMultilineArray ...

declare(strict_types=1);

use PhpCsFixer\Fixer\ConfigurableFixerInterface;
use PhpCsFixer\Fixer\WhitespacesAwareFixerInterface;
use PhpCsFixer\Tokenizer\Tokens;
use PhpCsFixer\WhitespacesFixerConfig;
use PHPUnit\Framework\Attributes\DataProvider;

$classLoader = require __DIR__ . '/../../vendor/autoload.php';
$checkout = $argv[1];
$classLoader->addPsr4('PhpCsFixer\Tests\\', $checkout . '/tests');

foreach (array_slice($argv, 2) as $rule) {
    $fixerClass = 'PhpCsFixer\Fixer\\' . str_replace('/', '\\', $rule) . 'Fixer';
    $testClass = 'PhpCsFixer\Tests\Fixer\\' . str_replace('/', '\\', $rule) . 'FixerTest';

    $cases = [];
    foreach ((new ReflectionClass($testClass))->getMethods(ReflectionMethod::IS_STATIC) as $method) {
        if (! $method->isPublic() || $method->class !== $testClass || preg_match('#^provide(?!Invalid)\w+Cases$#', $method->name) !== 1) {
            continue;
        }

        // the test names its arguments, e.g. "configuration"
        $names = [];
        foreach ((new ReflectionClass($testClass))->getMethods() as $testMethod) {
            $dataProvider = $testMethod->getAttributes(DataProvider::class)[0] ?? null;
            if ($dataProvider?->getArguments()[0] === $method->name || preg_match('#@dataProvider ' . $method->name . '\b#', (string) $testMethod->getDocComment()) === 1) {
                $names = array_map(
                    static fn (ReflectionParameter $parameter): string => $parameter->name,
                    $testMethod->getParameters()
                );
            }
        }

        foreach ($method->invoke(null) as $arguments) {
            foreach ($arguments as $key => $argument) {
                $arguments[is_int($key) ? $names[$key] : $key] = $argument;
            }

            $whitespaces = $arguments['whitespacesConfig'] ?? $arguments['whitespacesFixerConfig'] ?? new WhitespacesFixerConfig();
            if ($whitespaces->getLineEnding() !== "\n") {
                continue;
            }

            $options = $arguments['configuration'] ?? $arguments['config'] ?? [];

            foreach (array_filter([$arguments['input'] ?? null, $arguments['expected']], is_string(...)) as $input) {
                $fixer = new $fixerClass();
                if ($fixer instanceof WhitespacesAwareFixerInterface) {
                    $fixer->setWhitespacesConfig($whitespaces);
                }
                if ($fixer instanceof ConfigurableFixerInterface) {
                    $fixer->configure($options);
                }

                Tokens::clearCache();
                try {
                    $tokens = Tokens::fromCode($input);
                } catch (ParseError) {
                    continue;
                }
                if ($fixer->isCandidate($tokens)) {
                    $fixer->fix(new SplFileInfo('test.php'), $tokens);
                }

                $cases[] = [
                    'options' => (object) $options,
                    'indent' => $whitespaces->getIndent(),
                    'input' => $input,
                    'expected' => $tokens->generateCode(),
                ];
            }
        }
    }

    $cases = array_values(array_unique($cases, SORT_REGULAR));
    $path = __DIR__ . '/../tests/fixtures/php-cs-fixer/' . str_replace('/', '.', $rule) . '.json';
    file_put_contents(
        $path,
        json_encode($cases, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR) . "\n"
    );
    echo $rule . ': ' . count($cases) . " cases\n";
}
