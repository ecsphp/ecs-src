<?php

declare(strict_types=1);

namespace Symplify\EasyCodingStandard\Tests\Configuration\Migration;

use Iterator;
use Nette\Utils\FileSystem;
use PHPUnit\Framework\Attributes\DataProvider;
use PHPUnit\Framework\Attributes\TestWith;
use Symplify\EasyCodingStandard\Configuration\Migration\ConfigMigrator;
use Symplify\EasyCodingStandard\Exception\Configuration\ConfigMigrationException;
use Symplify\EasyCodingStandard\Testing\PHPUnit\AbstractTestCase;

final class ConfigMigratorTest extends AbstractTestCase
{
    private ConfigMigrator $configMigrator;

    protected function setUp(): void
    {
        parent::setUp();

        $this->configMigrator = $this->make(ConfigMigrator::class);
    }

    #[DataProvider('provideFixtures')]
    public function test(string $fixtureFile): void
    {
        [$oldConfig, $expectedConfig] = explode("-----\n", FileSystem::read($fixtureFile));

        $migratedConfig = $this->configMigrator->migrate($oldConfig);
        $this->assertSame($expectedConfig, $migratedConfig->getContents());

        $this->assertFalse($this->configMigrator->isFluent($oldConfig));
        $this->assertTrue($this->configMigrator->isFluent($expectedConfig));
    }

    /**
     * @return Iterator<string, array{string}>
     */
    public static function provideFixtures(): Iterator
    {
        yield 'symfony parameters' => [__DIR__ . '/Fixture/symfony_parameters.php.inc'];
        yield 'symfony services' => [__DIR__ . '/Fixture/symfony_services.php.inc'];
        yield 'ECSConfig closure' => [__DIR__ . '/Fixture/ecs_config_closure.php.inc'];
    }

    public function testRemovedSets(): void
    {
        $migratedConfig = $this->configMigrator->migrate($this->createConfig('$ecsConfig->sets([SetList::SYMPLIFY, SetList::PSR_12]);'));

        $this->assertSame(['SetList::SYMPLIFY'], $migratedConfig->getRemovedSets());
        $this->assertStringContainsString('->withPreparedSets(psr12: true);', $migratedConfig->getContents());
    }

    public function testWindowsLineEndingsAreKept(): void
    {
        $oldConfig = str_replace("\n", "\r\n", $this->createConfig('$ecsConfig->paths([]);'));

        $contents = $this->configMigrator->migrate($oldConfig)
            ->getContents();
        $this->assertSame(substr_count($contents, "\n"), substr_count($contents, "\r\n"));
    }

    #[TestWith(['if (true) { $ecsConfig->paths([]); }'])]
    #[TestWith(['$paths = []; $ecsConfig->paths($paths);'])]
    #[TestWith(['$ecsConfig->rules([...$rules]);'])]
    #[TestWith(['$ecsConfig->rules($rules);'])]
    #[TestWith(['$ecsConfig->unknown(1);'])]
    #[TestWith(['$ecsConfig->skip([1]); $ecsConfig->skip([2]);'])]
    #[TestWith(['$ecsConfig->paths([];'])]
    public function testUnknownCodeIsReported(string $code): void
    {
        $this->expectException(ConfigMigrationException::class);

        $this->configMigrator->migrate($this->createConfig($code));
    }

    private function createConfig(string $code): string
    {
        return "<?php\n\nuse Symplify\\EasyCodingStandard\\Config\\ECSConfig;\n\nreturn function (ECSConfig \$ecsConfig): void {\n    " . $code . "\n};\n";
    }
}
