<?php

declare(strict_types=1);

use PHP_CodeSniffer\Standards\PSR1\Sniffs\Methods\CamelCapsMethodNameSniff;
use PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\SuperfluousWhitespaceSniff;
use Symplify\EasyCodingStandard\Config\ECSConfig;

return ECSConfig::configure()
    ->withRules([CamelCapsMethodNameSniff::class, SuperfluousWhitespaceSniff::class])
    ->withSkip([
        CamelCapsMethodNameSniff::class . '.NotCamelCaps' => [__DIR__ . '/legacy'],
        SuperfluousWhitespaceSniff::class . '.EmptyLines',
        // a path with one dot and a sniff that is not configured are no codes
        __DIR__ . '/code-skip-ecs.php',
        'App\NotConfiguredSniff.SomeCode',
    ]);
