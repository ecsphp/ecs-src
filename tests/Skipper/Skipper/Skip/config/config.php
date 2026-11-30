<?php

declare(strict_types=1);

use Symplify\EasyCodingStandard\Config\ECSConfig;
use Symplify\EasyCodingStandard\Tests\Skipper\Skipper\Skip\Source\AnotherClassToSkip;
use Symplify\EasyCodingStandard\Tests\Skipper\Skipper\Skip\Source\SomeClassToSkip;

return ECSConfig::configure()
    ->withSkip([
        // classes
        SomeClassToSkip::class,

        AnotherClassToSkip::class => ['Fixture/someFile', '*/someDirectory/*'],

        // code
        AnotherClassToSkip::class . '.someCode' => null,
        AnotherClassToSkip::class . '.someOtherCode' => ['*/someDirectory/*'],
        AnotherClassToSkip::class . '.someAnotherCode' => ['someDirectory/*'],
        AnotherClassToSkip::class . '.absoluteGlobCode' => [__DIR__ . '/*.php'],

        // file paths
        __DIR__ . '/../Fixture/AlwaysSkippedPath',
        '*\PathSkippedWithMask\*',

        // messages
        'some fishy code at line 5!' => null,
        'some another fishy code at line 5!' => ['someDirectory/*'],
        'Cognitive complexity for method "foo" is 2 but has to be less than or equal to 1.' => null,
    ]);
