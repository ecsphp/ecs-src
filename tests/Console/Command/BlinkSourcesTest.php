<?php

declare(strict_types=1);

namespace Symplify\EasyCodingStandard\Tests\Console\Command;

use Nette\Utils\FileSystem;
use Nette\Utils\Json;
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
        $this->execute(
            'git -c user.name=test -c user.email=test@example.com -c commit.gpgsign=false commit --message init'
        );
    }

    protected function tearDown(): void
    {
        FileSystem::delete($this->directory);
    }

    #[DataProvider('provideBlinkOptions')]
    public function testDirtyPassesOnlyChangedFiles(string $options): void
    {
        FileSystem::write($this->directory . '/src/a.php', "<?php\n\n\$a = 1;\n");

        $this->runEcs('--dirty ' . $options);

        $config = Json::decode(FileSystem::read($this->directory . '/captured.json'), forceArrays: true);
        $this->assertSame([$this->directory . '/src/a.php'], $config['paths']);
    }

    #[DataProvider('provideBlinkOptions')]
    public function testDirtyDoesNotStartBlinkWithoutChanges(string $options): void
    {
        $this->runEcs('--dirty ' . $options);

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

    private function runEcs(string $options): void
    {
        $this->execute(sprintf(
            'ECS_BLINK_BIN=%s %s %s check %s',
            escapeshellarg($this->directory . '/blink'),
            escapeshellarg(PHP_BINARY),
            escapeshellarg(dirname(__DIR__, 3) . '/bin/ecs'),
            $options
        ));
    }

    private function execute(string $command): void
    {
        exec(sprintf('cd %s && %s 2>&1', escapeshellarg($this->directory), $command), $outputLines, $exitCode);

        $this->assertSame(0, $exitCode, implode("\n", $outputLines));
    }
}
