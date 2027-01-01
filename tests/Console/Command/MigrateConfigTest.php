<?php

declare(strict_types=1);

namespace Symplify\EasyCodingStandard\Tests\Console\Command;

use Nette\Utils\FileSystem;
use PHPUnit\Framework\TestCase;

final class MigrateConfigTest extends TestCase
{
    private const string OLD_CONFIG = <<<'PHP_CONFIG'
<?php

use PhpCsFixer\Fixer\ArrayNotation\ArraySyntaxFixer;
use Symfony\Component\DependencyInjection\Loader\Configurator\ContainerConfigurator;

return static function (ContainerConfigurator $containerConfigurator): void {
    $containerConfigurator->parameters()->set('paths', [__DIR__ . '/src']);
    $containerConfigurator->services()->set(ArraySyntaxFixer::class);
};
PHP_CONFIG;

    private string $directory;

    protected function setUp(): void
    {
        $this->directory = sys_get_temp_dir() . '/ecs-migrate-' . bin2hex(random_bytes(8));

        FileSystem::write($this->directory . '/src/a.php', "<?php\n\n\$x = array(1);\n");
        FileSystem::write($this->directory . '/ecs.php', self::OLD_CONFIG);
    }

    protected function tearDown(): void
    {
        FileSystem::delete($this->directory);
    }

    public function testOldConfigFailsAndOffersMigration(): void
    {
        [$exitCode, $output] = $this->runEcs('check');

        $this->assertSame(1, $exitCode, $output);
        $this->assertStringContainsString('[ERROR]', $output);
        $this->assertStringContainsString('vendor/bin/ecs check --migrate', $output);
        $this->assertStringNotContainsString('TypeError', $output);
        $this->assertStringNotContainsString('#0 ', $output);
    }

    public function testMigratedConfigIsUsed(): void
    {
        [$exitCode, $output] = $this->runEcs('--migrate');
        $this->assertSame(0, $exitCode, $output);

        [$exitCode, $output] = $this->runEcs('check --no-blink --fix');
        $this->assertSame(0, $exitCode, $output);
        $this->assertStringContainsString('[1]', FileSystem::read($this->directory . '/src/a.php'));
    }

    public function testUnknownCodeKeepsConfigUntouched(): void
    {
        $config = str_replace("->set('paths'", "->set('unknown'", self::OLD_CONFIG);
        FileSystem::write($this->directory . '/ecs.php', $config);

        [$exitCode, $output] = $this->runEcs('check --migrate');

        $this->assertSame(1, $exitCode, $output);
        $this->assertStringContainsString('line 7', $output);
        $this->assertSame($config, FileSystem::read($this->directory . '/ecs.php'));
    }

    /**
     * @return array{int, string}
     */
    private function runEcs(string $arguments): array
    {
        $command = sprintf(
            'cd %s && %s %s %s 2>&1',
            escapeshellarg($this->directory),
            escapeshellarg(PHP_BINARY),
            escapeshellarg(__DIR__ . '/../../../bin/ecs'),
            $arguments
        );
        exec($command, $outputLines, $exitCode);

        return [$exitCode, implode("\n", $outputLines)];
    }
}
