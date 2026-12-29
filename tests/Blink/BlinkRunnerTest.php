<?php

declare(strict_types=1);

namespace Symplify\EasyCodingStandard\Tests\Blink;

use PHPUnit\Framework\TestCase;
use Symplify\EasyCodingStandard\Blink\BlinkRunner;
use Symplify\EasyCodingStandard\Blink\EcsRustBinaryLocator;

final class BlinkRunnerTest extends TestCase
{
    private BlinkRunner $blinkRunner;

    protected function setUp(): void
    {
        $this->blinkRunner = new BlinkRunner(new EcsRustBinaryLocator());
    }

    public function testCreateArgumentsInCheckModeReportsOnly(): void
    {
        $arguments = $this->blinkRunner->createArguments('ecs-rust', '/tmp/ecs-blink.json', false);

        $this->assertSame(['ecs-rust', '--ecs-config', '/tmp/ecs-blink.json'], $arguments);
    }

    public function testCreateArgumentsInFixModeRewritesInPlace(): void
    {
        $arguments = $this->blinkRunner->createArguments('ecs-rust', '/tmp/ecs-blink.json', true);

        $this->assertSame(['ecs-rust', '--ecs-config', '/tmp/ecs-blink.json', '--fix'], $arguments);
    }

    public function testCreateArgumentsWithoutDiffs(): void
    {
        $arguments = $this->blinkRunner->createArguments('ecs-rust', '/tmp/ecs-blink.json', false, false);

        $this->assertSame(['ecs-rust', '--ecs-config', '/tmp/ecs-blink.json', '--no-diffs'], $arguments);
    }

    public function testCreateArgumentsWithJsonOutputFormat(): void
    {
        $arguments = $this->blinkRunner->createArguments('ecs-rust', '/tmp/ecs-blink.json', false, true, 'json');

        $this->assertSame(
            ['ecs-rust', '--ecs-config', '/tmp/ecs-blink.json', '--output-format', 'json'],
            $arguments
        );
    }

    public function testSupportsOnlyConsoleAndJsonOutputFormats(): void
    {
        $this->assertTrue($this->blinkRunner->supportsOutputFormat('console'));
        $this->assertTrue($this->blinkRunner->supportsOutputFormat('json'));
        $this->assertFalse($this->blinkRunner->supportsOutputFormat('checkstyle'));
    }
}
