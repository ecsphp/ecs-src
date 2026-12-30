<?php

declare(strict_types=1);

namespace Symplify\EasyCodingStandard\Tests\Blink;

use PHPUnit\Framework\TestCase;
use Symplify\EasyCodingStandard\Blink\EcsRustBinaryLocator;
use Symplify\EasyCodingStandard\Blink\Exception\EcsRustBinaryNotFoundException;
use Symplify\EasyCodingStandard\DependencyInjection\SimpleParameterProvider;
use Symplify\EasyCodingStandard\ValueObject\Option;

final class EcsRustBinaryLocatorTest extends TestCase
{
    private EcsRustBinaryLocator $ecsRustBinaryLocator;

    private string $binDirectory;

    protected function setUp(): void
    {
        putenv('ECS_BLINK_BIN');
        SimpleParameterProvider::reset();

        $this->ecsRustBinaryLocator = new EcsRustBinaryLocator();
    }

    protected function tearDown(): void
    {
        putenv('ECS_BLINK_BIN');
        SimpleParameterProvider::reset();

        if (isset($this->binDirectory)) {
            array_map(unlink(...), glob($this->binDirectory . '/*') ?: []);
            rmdir($this->binDirectory);
        }
    }

    public function testEnvironmentOverrideWins(): void
    {
        putenv('ECS_BLINK_BIN=' . __FILE__);

        $this->assertSame(__FILE__, $this->ecsRustBinaryLocator->locate());
    }

    public function testEnvironmentOverrideWinsOverConfiguredBinary(): void
    {
        SimpleParameterProvider::setParameter(Option::BLINK_BINARY, __DIR__ . '/Source/bin/blink');
        putenv('ECS_BLINK_BIN=' . __FILE__);

        $this->assertSame(__FILE__, $this->ecsRustBinaryLocator->locate());
    }

    public function testConfiguredBinaryWinsOverBundledBinary(): void
    {
        $binDirectory = $this->createBundledBinaryDirectory();
        SimpleParameterProvider::setParameter(Option::BLINK_BINARY, __DIR__ . '/Source/bin/blink');

        $this->assertSame(__DIR__ . '/Source/bin/blink', new EcsRustBinaryLocator($binDirectory)->locate());
    }

    public function testThrowsWhenConfiguredBinaryIsMissing(): void
    {
        $binDirectory = $this->createBundledBinaryDirectory();
        SimpleParameterProvider::setParameter(Option::BLINK_BINARY, __DIR__ . '/Source/bin/missing');

        $this->expectException(EcsRustBinaryNotFoundException::class);
        $this->expectExceptionMessage('set by withBlinkBinary() in ecs.php was not found. Build it first, or run with "--no-blink"');

        new EcsRustBinaryLocator($binDirectory)->locate();
    }

    public function testFindsBundledBinary(): void
    {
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
        $originalPath = (string) getenv('PATH');
        putenv('PATH=' . __DIR__ . '/Source/bin');

        $this->assertSame(__DIR__ . '/Source/bin/blink', $this->ecsRustBinaryLocator->locate());

        putenv('PATH=' . $originalPath);
    }

    public function testThrowsWhenNoBinaryFound(): void
    {
        $originalPath = (string) getenv('PATH');
        putenv('PATH=');

        try {
            $this->expectException(EcsRustBinaryNotFoundException::class);
            $this->ecsRustBinaryLocator->locate();
        } finally {
            putenv('PATH=' . $originalPath);
        }
    }

    private function createBundledBinaryDirectory(): string
    {
        $this->binDirectory = sys_get_temp_dir() . '/ecs-blink-bin-' . uniqid();
        mkdir($this->binDirectory);

        $arch = in_array(strtolower(php_uname('m')), ['aarch64', 'arm64'], true) ? 'arm64' : 'amd64';
        $suffix = PHP_OS_FAMILY === 'Windows' ? '.exe' : '';
        file_put_contents($this->binDirectory . '/blink-' . strtolower(PHP_OS_FAMILY) . '-' . $arch . $suffix, 'binary');

        return $this->binDirectory;
    }
}
