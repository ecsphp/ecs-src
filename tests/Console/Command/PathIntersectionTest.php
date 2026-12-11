<?php

declare(strict_types=1);

namespace Symplify\EasyCodingStandard\Tests\Console\Command;

use FilesystemIterator;
use PHPUnit\Framework\TestCase;
use RecursiveDirectoryIterator;
use RecursiveIteratorIterator;

final class PathIntersectionTest extends TestCase
{
    private string $directory;

    protected function setUp(): void
    {
        $this->directory = sys_get_temp_dir() . '/ecs-path-intersection-' . bin2hex(random_bytes(8));
        mkdir($this->directory . '/src/skip', 0777, true);
        mkdir($this->directory . '/outside', 0777, true);
        foreach (['src/a.php', 'src/b.php', 'src/skip/c.php', 'outside/d.php', 'src/other.txt'] as $file) {
            file_put_contents($this->directory . '/' . $file, "<?php\n\$x = array(1);\n");
        }
        file_put_contents($this->directory . '/ecs.php', <<<'PHP_CONFIG'
<?php
use Symplify\EasyCodingStandard\Config\ECSConfig;
use PhpCsFixer\Fixer\ArrayNotation\ArraySyntaxFixer;
return ECSConfig::configure()->withParallel(jobSize: 1)->withPaths([__DIR__ . '/src'])
    ->withRules([ArraySyntaxFixer::class])->withSkip([__DIR__ . '/src/skip']);
PHP_CONFIG);
    }

    protected function tearDown(): void
    {
        $iterator = new RecursiveIteratorIterator(
            new RecursiveDirectoryIterator($this->directory, FilesystemIterator::SKIP_DOTS),
            RecursiveIteratorIterator::CHILD_FIRST
        );
        foreach ($iterator as $item) {
            $item->isDir() ? rmdir($item->getPathname()) : unlink($item->getPathname());
        }
        rmdir($this->directory);
    }

    public function testParallelProcessesOnlyIntersection(): void
    {
        [$status, $output] = $this->runEcs('--no-blink --fix --path-intersection', [
            'src/a.php', 'src/b.php', 'src/skip/c.php', 'outside/d.php',
        ]);
        self::assertSame(0, $status, $output);
        self::assertStringContainsString('[1]', $this->contents('src/a.php'));
        self::assertStringContainsString('[1]', $this->contents('src/b.php'));
        self::assertStringContainsString('array(1)', $this->contents('src/skip/c.php'));
        self::assertStringContainsString('array(1)', $this->contents('outside/d.php'));
    }

    public function testBlinkReceivesFilteredPathsAndIsNotStartedForEmptyIntersection(): void
    {
        $binary = $this->directory . '/blink';
        $capture = $this->directory . '/captured.json';
        file_put_contents($binary, "#!/bin/sh\ncp \"\$2\" " . escapeshellarg($capture) . "\n");
        chmod($binary, 0755);
        [$status, $output] = $this->runEcs('--blink --path-intersection', [
            'src/a.php', 'src/skip/c.php', 'outside/d.php', 'src/a.php',
        ], $binary);
        self::assertSame(0, $status, $output);
        $config = json_decode((string) file_get_contents($capture), true, 512, JSON_THROW_ON_ERROR);
        self::assertSame([realpath($this->directory . '/src/a.php')], $config['paths']);
        unlink($capture);
        [$status, $output] = $this->runEcs('--blink --output-format=json --path-intersection', ['src/skip/c.php'], $binary);
        self::assertSame(0, $status, $output);
        self::assertIsArray(json_decode($output, true, 512, JSON_THROW_ON_ERROR));
        self::assertFileDoesNotExist($capture);
    }

    public function testDirectoriesAndExtensionsAreIntersected(): void
    {
        [$status, $output] = $this->runEcs('--no-blink --fix --path-intersection', ['.']);
        self::assertSame(0, $status, $output);
        self::assertStringContainsString('[1]', $this->contents('src/a.php'));
        self::assertStringContainsString('array(1)', $this->contents('src/other.txt'));
        self::assertStringContainsString('array(1)', $this->contents('outside/d.php'));
        self::assertStringContainsString('array(1)', $this->contents('src/skip/c.php'));
    }

    public function testOverrideAndNoPaths(): void
    {
        [$status, $output] = $this->runEcs('--no-blink --fix', ['outside/d.php']);
        self::assertSame(0, $status, $output);
        self::assertStringContainsString('[1]', $this->contents('outside/d.php'));
        [$status, $output] = $this->runEcs('--no-blink --fix --path-intersection', []);
        self::assertSame(0, $status, $output);
        self::assertStringContainsString('[1]', $this->contents('src/a.php'));
        self::assertStringContainsString('array(1)', $this->contents('src/skip/c.php'));
    }

    public function testMissingPathAndEmptyConfiguredPaths(): void
    {
        [$status, $output] = $this->runEcs('--no-blink --path-intersection', ['missing.php']);
        self::assertNotSame(0, $status);
        self::assertStringContainsString('does not exist', $output);
        file_put_contents($this->directory . '/ecs.php', <<<'PHP_CONFIG'
<?php
use Symplify\EasyCodingStandard\Config\ECSConfig;
use PhpCsFixer\Fixer\ArrayNotation\ArraySyntaxFixer;
return ECSConfig::configure()->withRules([ArraySyntaxFixer::class]);
PHP_CONFIG);
        [$status, $output] = $this->runEcs('--blink --output-format=json --path-intersection', ['src/a.php']);
        self::assertSame(0, $status, $output);
        self::assertIsArray(json_decode($output, true, 512, JSON_THROW_ON_ERROR));
    }

    public function testGlobalAndRuleSpecificSkips(): void
    {
        mkdir($this->directory . '/src/Excluded', 0777, true);
        mkdir($this->directory . '/src/Feature/Legacy', 0777, true);
        $input = "<?php\n\$value = array(1);   \n";
        $files = ['src/Allowed.php', 'src/Excluded/Skipped.php', 'outside/Outside.php', 'src/Skipped.php', 'src/Feature/Legacy/Skipped.php'];
        foreach ($files as $file) {
            file_put_contents($this->directory . '/' . $file, $input);
        }

        file_put_contents($this->directory . '/ecs.php', <<<'PHP_CONFIG'
<?php
use Symplify\EasyCodingStandard\Config\ECSConfig;
use PhpCsFixer\Fixer\ArrayNotation\ArraySyntaxFixer;
use PhpCsFixer\Fixer\Whitespace\NoTrailingWhitespaceFixer;
return ECSConfig::configure()
    ->withoutParallel()
    ->withPaths([__DIR__ . '/src'])
    ->withRules([ArraySyntaxFixer::class, NoTrailingWhitespaceFixer::class])
    ->withSkip([__DIR__ . '/src/Excluded', __DIR__ . '/src/Skipped.php', __DIR__ . '/src/*/Legacy/*', ArraySyntaxFixer::class => [__DIR__ . '/src/Allowed.php']]);
PHP_CONFIG);

        [$status, $output] = $this->runEcs('--no-blink --fix --path-intersection', $files);
        self::assertSame(0, $status, $output);
        self::assertSame("<?php\n\$value = array(1);\n", $this->contents('src/Allowed.php'));
        foreach (array_slice($files, 1) as $file) {
            self::assertSame($input, $this->contents($file), $file);
        }
    }

    /**
     * @param string[] $paths
     * @return array{int, string}
     */
    private function runEcs(string $options, array $paths, ?string $blink = null): array
    {
        $command = 'cd ' . escapeshellarg($this->directory) . ' && ';
        if ($blink !== null) {
            $command .= 'ECS_BLINK_BIN=' . escapeshellarg($blink) . ' ';
        }
        $command .= escapeshellarg(PHP_BINARY) . ' ' . escapeshellarg(dirname(__DIR__, 3) . '/bin/ecs')
            . ' check --config=' . escapeshellarg($this->directory . '/ecs.php') . ' ' . $options;
        foreach ($paths as $path) {
            $command .= ' ' . escapeshellarg($path);
        }
        exec($command . ' 2>&1', $output, $status);
        return [$status, implode("\n", $output)];
    }

    private function contents(string $path): string
    {
        return (string) file_get_contents($this->directory . '/' . $path);
    }
}
