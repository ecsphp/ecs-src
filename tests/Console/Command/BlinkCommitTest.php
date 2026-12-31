<?php

declare(strict_types=1);

namespace Symplify\EasyCodingStandard\Tests\Console\Command;

use Nette\Utils\FileSystem;
use Nette\Utils\Json;
use PHPUnit\Framework\TestCase;

final class BlinkCommitTest extends TestCase
{
    private string $directory;

    protected function setUp(): void
    {
        $this->directory = sys_get_temp_dir() . '/ecs-blink-commit-' . bin2hex(random_bytes(8));

        FileSystem::write($this->directory . '/repository/src/a.php', "<?php\n");
        FileSystem::write($this->directory . '/repository/ecs.php', <<<'PHP_CONFIG'
<?php

use PhpCsFixer\Fixer\ArrayNotation\ArraySyntaxFixer;
use PhpCsFixer\Fixer\Casing\LowercaseKeywordsFixer;
use Symplify\EasyCodingStandard\Config\ECSConfig;

return ECSConfig::configure()
    ->withPaths([__DIR__ . '/src'])
    ->withFileExtensions(['php', 'phtml'])
    ->withSpacing(indentation: 'tab')
    ->withRules([ArraySyntaxFixer::class, LowercaseKeywordsFixer::class]);
PHP_CONFIG);

        $this->git('init');
        $this->git('config user.name test');
        $this->git('config user.email test@example.com');
        $this->git('config commit.gpgsign false');
        $this->git('add .');
        $this->git('commit --message init');
    }

    protected function tearDown(): void
    {
        FileSystem::delete($this->directory);
    }

    public function testEveryRuleGetsWholeConfig(): void
    {
        [$exitCode, $output] = $this->runCommit($this->createBinary());
        $this->assertSame(0, $exitCode, $output);

        $configPaths = (array) glob($this->directory . '/config-*.json');
        $this->assertCount(2, $configPaths);

        foreach ($configPaths as $configPath) {
            $config = Json::decode(FileSystem::read((string) $configPath), forceArrays: true);

            $this->assertContains('phtml', $config['extensions']);
            $this->assertSame("\t", $config['indent']);
            $this->assertCount(1, $config['rules']);
        }
    }

    public function testOnlyRulesWithChangesAreCommitted(): void
    {
        FileSystem::write($this->directory . '/repository/untracked.txt', 'untracked');

        [$exitCode, $output] = $this->runCommit($this->createBinary());

        $this->assertSame(0, $exitCode, $output);
        $this->assertStringContainsString('1 rule(s) committed', $output);
        $this->assertSame(['[ArrayNotation] ArraySyntaxFixer', 'init'], $this->git('log --format=%s'));
    }

    public function testChangedWorkingTreeIsRefused(): void
    {
        FileSystem::write($this->directory . '/repository/src/a.php', "<?php\n\n// work in progress\n");

        [$exitCode, $output] = $this->runCommit($this->createBinary());

        $this->assertNotSame(0, $exitCode);
        $this->assertStringContainsString('clean working tree', $output);
        $this->assertSame(['init'], $this->git('log --format=%s'));
    }

    public function testFailedBlinkIsReported(): void
    {
        [$exitCode, $output] = $this->runCommit($this->createBinary('exit 2'));

        $this->assertNotSame(0, $exitCode);
        $this->assertStringContainsString('with exit code 2', $output);
    }

    public function testFailedCommitIsReported(): void
    {
        $hookPath = $this->directory . '/repository/.git/hooks/pre-commit';
        FileSystem::write($hookPath, "#!/bin/sh\nexit 1\n");
        chmod($hookPath, 0755);

        [$exitCode, $output] = $this->runCommit($this->createBinary());

        $this->assertNotSame(0, $exitCode);
        $this->assertStringContainsString('Unable to commit', $output);
        $this->assertSame(['init'], $this->git('log --format=%s'));
    }

    /**
     * Keeps every config it gets, and changes a file only for ArraySyntaxFixer
     */
    private function createBinary(string $end = 'exit 0'): string
    {
        $binaryPath = $this->directory . '/blink';

        $template = <<<'SHELL'
#!/bin/sh
cp "$2" "%s/config-$$.json"
if grep -q ArraySyntaxFixer "$2"; then echo '// fixed' >> src/a.php; fi
%s
SHELL;

        FileSystem::write($binaryPath, sprintf($template, $this->directory, $end));
        chmod($binaryPath, 0755);

        return $binaryPath;
    }

    /**
     * @return array{int, string}
     */
    private function runCommit(string $binaryPath): array
    {
        exec(sprintf(
            'cd %s && ECS_BLINK_BIN=%s %s %s check --blink --commit 2>&1',
            escapeshellarg($this->directory . '/repository'),
            escapeshellarg($binaryPath),
            escapeshellarg(PHP_BINARY),
            escapeshellarg(dirname(__DIR__, 3) . '/bin/ecs'),
        ), $outputLines, $exitCode);

        return [$exitCode, implode("\n", $outputLines)];
    }

    /**
     * @return string[]
     */
    private function git(string $arguments): array
    {
        exec(sprintf(
            'git -C %s %s 2>&1',
            escapeshellarg($this->directory . '/repository'),
            $arguments
        ), $outputLines, $exitCode);

        $this->assertSame(0, $exitCode, implode("\n", $outputLines));

        return $outputLines;
    }
}
