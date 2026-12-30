<?php

declare(strict_types=1);

namespace Symplify\EasyCodingStandard\Tests\Blink;

use Override;
use Symplify\EasyCodingStandard\Blink\EcsRustBinaryLocator;
use Symplify\EasyCodingStandard\DependencyInjection\SimpleParameterProvider;
use Symplify\EasyCodingStandard\Testing\PHPUnit\AbstractTestCase;
use Symplify\EasyCodingStandard\ValueObject\Option;

final class BlinkBinaryConfigTest extends AbstractTestCase
{
    #[Override]
    protected function setUp(): void
    {
        parent::setUp();

        putenv('ECS_BLINK_BIN');
    }

    public function testBinaryFromConfig(): void
    {
        $this->createContainerWithConfigs([__DIR__ . '/Source/blink-binary-ecs.php']);

        $this->assertSame(__DIR__ . '/Source/bin/blink', $this->make(EcsRustBinaryLocator::class)->locate());
    }

    public function testNullKeepsTheDefaultLookup(): void
    {
        $this->createContainerWithConfigs([__DIR__ . '/Source/blink-binary-null-ecs.php']);

        $this->assertFalse(SimpleParameterProvider::hasParameter(Option::BLINK_BINARY));
    }
}
