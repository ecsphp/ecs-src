<?php

declare(strict_types=1);

namespace Symplify\EasyCodingStandard\Tests\Console\Command;

use Nette\Utils\FileSystem;
use PHPUnit\Framework\Attributes\TestWith;
use PHPUnit\Framework\TestCase;

final class BlinkIgnoredOptionTest extends TestCase
{
    private string $directory;

    protected function setUp(): void
    {
        $this->directory = sys_get_temp_dir() . '/ecs-blink-option-' . bin2hex(random_bytes(8));
        $optionName = 'ArraySyntaxFixer: syntax';

        FileSystem::write($this->directory . '/src/a.php', "<?php\n");
        FileSystem::write($this->directory . '/ecs.php', <<<'PHP_CONFIG'
<?php

use PhpCsFixer\Fixer\ArrayNotation\ArraySyntaxFixer;
use Symplify\EasyCodingStandard\Config\ECSConfig;

return ECSConfig::configure()
    ->withPaths([__DIR__ . '/src'])
    ->withConfiguredRule(ArraySyntaxFixer::class, ['syntax' => 'long']);
PHP_CONFIG);

        FileSystem::write(
            $this->directory . '/blink',
            sprintf("#!/bin/sh\nif [ \"$1\" = list-checkers ]; then echo '%s'; exit; fi\ntouch %s/run\n", $optionName, $this->directory)
        );
        chmod($this->directory . '/blink', 0755);
    }

    protected function tearDown(): void
    {
        FileSystem::delete($this->directory);
    }

    #[TestWith(['--blink'])]
    #[TestWith(['--blink --fix'])]
    #[TestWith(['--blink --commit'])]
    public function testForcedBlinkFails(string $options): void
    {
        $command = sprintf(
            'cd %s && ECS_BLINK_BIN=%s %s %s check %s 2>&1',
            escapeshellarg($this->directory),
            escapeshellarg($this->directory . '/blink'),
            escapeshellarg(PHP_BINARY),
            escapeshellarg(__DIR__ . '/../../../bin/ecs'),
            $options
        );
        exec($command, $outputLines, $exitCode);

        $this->assertNotSame(0, $exitCode);
        $this->assertStringContainsString('ArraySyntaxFixer: syntax', implode(' ', $outputLines));
        $this->assertFileDoesNotExist($this->directory . '/run');
    }
}
