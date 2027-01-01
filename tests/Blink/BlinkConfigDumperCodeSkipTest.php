<?php

declare(strict_types=1);

namespace Symplify\EasyCodingStandard\Tests\Blink;

use PHP_CodeSniffer\Standards\PSR1\Sniffs\Methods\CamelCapsMethodNameSniff;
use PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\SuperfluousWhitespaceSniff;
use Symplify\EasyCodingStandard\Blink\BlinkConfigDumper;
use Symplify\EasyCodingStandard\Testing\PHPUnit\AbstractTestCase;

final class BlinkConfigDumperCodeSkipTest extends AbstractTestCase
{
    public function testDumpNamesSkippedCodesOfConfiguredSniffs(): void
    {
        $this->createContainerWithConfigs([__DIR__ . '/Source/code-skip-ecs.php']);

        $skips = $this->make(BlinkConfigDumper::class)->dump([])['skips'];

        $this->assertSame([
            [
                'path' => __DIR__ . '/Source/code-skip-ecs.php',
            ],
            [
                'class' => CamelCapsMethodNameSniff::class . '.NotCamelCaps',
                'paths' => [__DIR__ . '/Source/legacy'],
            ],
            [
                'class' => SuperfluousWhitespaceSniff::class . '.EmptyLines',
            ],
        ], $skips);
    }
}
