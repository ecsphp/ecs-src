<?php

declare(strict_types=1);

namespace Symplify\EasyCodingStandard\Tests\Console\Command;

use Nette\Utils\FileSystem;
use PHPUnit\Framework\Attributes\DataProvider;
use PHPUnit\Framework\TestCase;

final class BlinkSourcesTest extends TestCase
{
    private const string CONFIG = <<<'PHP_CONFIG'
<?php

use PhpCsFixer\Fixer\ArrayNotation\ArraySyntaxFixer;
use Symplify\EasyCodingStandard\Config\ECSConfig;

return ECSConfig::configure()
    ->withPaths([%s])
    ->withRules([ArraySyntaxFixer::class]);
PHP_CONFIG;

    private string $directory;

    protected function setUp(): void
    {
        $directory = sys_get_temp_dir() . '/ecs-blink-sources-' . bin2hex(random_bytes(8));
        FileSystem::createDir($directory);
        $this->directory = (string) realpath($directory);

        FileSystem::write($this->directory . '/src/a.php', "<?php\n");
        FileSystem::write($this->directory . '/src/b.php', "<?php\n");
        FileSystem::write($this->directory . '/ecs.php', sprintf(self::CONFIG, "__DIR__ . '/src'"));

        // lists its rules for the automatic run, else keeps the config it gets
        FileSystem::write($this->directory . '/blink', <<<'SHELL'
#!/bin/sh
if [ "$1" = list-checkers ]; then
    echo '  - PhpCsFixer\Fixer\ArrayNotation\ArraySyntaxFixer'
else
    cp "$2" captured.json
fi
SHELL);
        chmod($this->directory . '/blink', 0755);

        $this->execute('git init');
        $this->execute('git add .');
        $this->commit();
    }

    protected function tearDown(): void
    {
        FileSystem::delete($this->directory);
    }

    public function testDirtyUsesPhpEngine(): void
    {
        FileSystem::write($this->directory . '/src/b.php', "<?php\n\n\$b = array(1);\n");
        $this->execute('git add .');
        $this->commit();
        FileSystem::write($this->directory . '/src/a.php', "<?php\n\n\$a = array(1);\n");

        $this->runEcs('--dirty --fix');

        $this->assertFileDoesNotExist($this->directory . '/captured.json');
        $this->assertStringContainsString('[1]', FileSystem::read($this->directory . '/src/a.php'));
        $this->assertStringContainsString('array(1)', FileSystem::read($this->directory . '/src/b.php'));
    }

    public function testDirtyWithBlinkIsRefused(): void
    {
        $output = $this->runEcs('--dirty --blink', 2);

        $this->assertStringContainsString('--dirty option is not supported with --blink', $output);
        $this->assertFileDoesNotExist($this->directory . '/captured.json');
    }

    #[DataProvider('provideBlinkOptions')]
    public function testBlinkIsNotStartedWithoutPaths(string $options): void
    {
        FileSystem::write($this->directory . '/ecs.php', sprintf(self::CONFIG, ''));

        $this->runEcs($options);

        $this->assertFileDoesNotExist($this->directory . '/captured.json');
    }

    /**
     * @return iterable<string, array{string}>
     */
    public static function provideBlinkOptions(): iterable
    {
        yield 'automatic' => [''];
        yield 'explicit' => ['--blink'];
    }

    private function commit(): void
    {
        $this->execute(
            'git -c user.name=test -c user.email=test@example.com -c commit.gpgsign=false commit --message test'
        );
    }

    private function runEcs(string $options, int $expectedExitCode = 0): string
    {
        return $this->execute(sprintf(
            'ECS_BLINK_BIN=%s %s %s check %s',
            escapeshellarg($this->directory . '/blink'),
            escapeshellarg(PHP_BINARY),
            escapeshellarg(dirname(__DIR__, 3) . '/bin/ecs'),
            $options
        ), $expectedExitCode);
    }

    private function execute(string $command, int $expectedExitCode = 0): string
    {
        exec(sprintf('cd %s && %s 2>&1', escapeshellarg($this->directory), $command), $outputLines, $exitCode);

        $output = implode("\n", $outputLines);
        $this->assertSame($expectedExitCode, $exitCode, $output);

        return $output;
    }
}
