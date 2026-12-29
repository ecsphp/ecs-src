<?php

declare(strict_types=1);

namespace Symplify\EasyCodingStandard\Tests\Blink;

use PHPUnit\Framework\TestCase;
use Symplify\EasyCodingStandard\Blink\EcsRustBinaryLocator;
use Symplify\EasyCodingStandard\Blink\Exception\EcsRustBinaryNotFoundException;

final class EcsRustBinaryLocatorTest extends TestCase
{
    private EcsRustBinaryLocator $ecsRustBinaryLocator;

    protected function setUp(): void
    {
        $this->ecsRustBinaryLocator = new EcsRustBinaryLocator();
    }

    public function testEnvironmentOverrideWins(): void
    {
        putenv('ECS_BLINK_BIN=' . __FILE__);

        $this->assertSame(__FILE__, $this->ecsRustBinaryLocator->locate());

        putenv('ECS_BLINK_BIN');
    }

    public function testFindsBundledBinary(): void
    {
        putenv('ECS_BLINK_BIN');

        $binDirectory = sys_get_temp_dir() . '/ecs-blink-bin-' . uniqid();
        mkdir($binDirectory);

        $arch = in_array(strtolower(php_uname('m')), ['aarch64', 'arm64'], true) ? 'arm64' : 'amd64';
        $suffix = PHP_OS_FAMILY === 'Windows' ? '.exe' : '';
        $bundledBinary = $binDirectory . '/blink-' . strtolower(PHP_OS_FAMILY) . '-' . $arch . $suffix;
        file_put_contents($bundledBinary, 'binary');

        try {
            $this->assertSame($bundledBinary, new EcsRustBinaryLocator($binDirectory)->locate());
            $this->assertTrue(is_executable($bundledBinary));
        } finally {
            unlink($bundledBinary);
            rmdir($binDirectory);
        }
    }

    public function testFindsBinaryOnPath(): void
    {
        putenv('ECS_BLINK_BIN');
        $originalPath = (string) getenv('PATH');
        putenv('PATH=' . __DIR__ . '/Source/bin');

        $this->assertSame(__DIR__ . '/Source/bin/blink', $this->ecsRustBinaryLocator->locate());

        putenv('PATH=' . $originalPath);
    }

    public function testThrowsWhenNoBinaryFound(): void
    {
        putenv('ECS_BLINK_BIN');
        $originalPath = (string) getenv('PATH');
        putenv('PATH=');

        try {
            $this->expectException(EcsRustBinaryNotFoundException::class);
            $this->ecsRustBinaryLocator->locate();
        } finally {
            putenv('PATH=' . $originalPath);
        }
    }
}
